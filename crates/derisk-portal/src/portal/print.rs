//! Documents that apps print.

use std::{collections::HashMap, fs::File, io, os::fd::OwnedFd};

use ashpd::zbus::{
    Connection, fdo, interface,
    message::Header,
    wire::{OwnedFd as SentFd, OwnedObjectPath, Type},
};
use derisk_dialogs::{Printing, Printout};
use derisk_file_choice::{Answer, Filter, Request as Wanted, Rule, What};
use derisk_words::t;
use serde::Deserialize;

use crate::{
    dialogs::Dialogs,
    files::path_from_uri,
    options::Options,
    print::{Job, Jobs, Place, Told},
    request::{End, Reply, Request},
};

/// What an app says of a document that it will lay out.
#[derive(Deserialize, Type)]
#[zbus(crate = "ashpd::zbus::wire")]
struct Prepare {
    handle: OwnedObjectPath,
    app_id: String,
    parent_window: String,
    title: String,
    settings: Options,
    page_setup: Options,
    options: Options,
}

impl Prepare {
    fn printing(&mut self) -> Printing {
        let copies = self.settings.peek("n-copies").parse().unwrap_or(1);
        let turned = self.page_setup.peek("Orientation").ends_with("landscape");
        let mut has = |name| self.options.take(name) == Some(true);
        let (current, selected) = (has("has_current_page"), has("has_selected_pages"));
        Printing::new(&*self.title, &*self.parent_window)
            .as_before(self.settings.peek("printer"), copies)
            .parts(current, selected)
            .turned(turned)
    }
}

/// A document that an app sends.
#[derive(Deserialize, Type)]
#[zbus(crate = "ashpd::zbus::wire")]
struct Call {
    handle: OwnedObjectPath,
    app_id: String,
    parent_window: String,
    title: String,
    file: SentFd,
    options: Options,
}

/// `org.freedesktop.impl.portal.Print`.
pub struct Print {
    /// The version of the interface that this is.
    version: u32,
    jobs: Jobs,
    dialogs: Dialogs,
}

#[interface(name = "org.freedesktop.impl.portal.Print", crate = "ashpd::zbus")]
impl Print {
    #[zbus(property(emits_changed_signal = "const"), name = "version")]
    fn version(&self) -> u32 {
        self.version
    }

    /// Asks the person before the app lays the pages out.
    #[zbus(out_args("response", "results"))]
    async fn prepare_print(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        mut call: Prepare,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        let printing = call.printing();
        let asked = Self::ask(&request, &call.handle, &printing).await?;
        let Some((place, printout)) = asked else {
            return Ok(End::Declined.reply());
        };
        let told = Told::of(&printout, call.settings, call.page_setup);
        let (settings, setup) = told.into_parts();
        let token = self.jobs.keep(&call.app_id, Job::new(place, printout));
        let results = HashMap::from([
            ("settings", settings),
            ("page-setup", setup),
            ("token", token.into()),
        ]);
        Ok((End::Done as u32, results))
    }

    /// Prints what the app sends, and asks the person unless they were.
    #[zbus(out_args("response", "results"))]
    async fn print(
        &self,
        #[zbus(header)] header: Header<'_>,
        #[zbus(connection)] connection: &Connection,
        mut call: Call,
    ) -> fdo::Result<Reply> {
        let request = Request::from(&header, connection, &self.dialogs).await?;
        let token = call.options.take("token").unwrap_or_default();
        let job = if let Some(job) = self.jobs.take(&call.app_id, token) {
            job
        } else {
            let printing = Printing::new(&*call.title, &*call.parent_window);
            let asked = Self::ask(&request, &call.handle, &printing).await?;
            let Some((place, printout)) = asked else {
                return Ok(End::Declined.reply());
            };
            Job::new(place, printout).whole()
        };
        let file = File::from(OwnedFd::from(call.file));
        let sent = self.dialogs.on_runtime(async move {
            let sent = job.send(call.title, file).await;
            sent.inspect_err(|error| tracing::warn!("not printed: {error}"))
                .is_ok()
        });
        let end = if sent.await { End::Done } else { End::Closed };
        Ok(end.reply())
    }
}

impl Print {
    /// The portal, which asks in `dialogs`.
    #[must_use]
    pub fn new(dialogs: Dialogs) -> Self {
        Self {
            version: 3,
            jobs: Jobs::default(),
            dialogs,
        }
    }

    /// Where the person wants the document, and how.
    async fn ask(
        request: &Request<'_>,
        handle: &OwnedObjectPath,
        printing: &Printing,
    ) -> fdo::Result<Option<(Place, Printout)>> {
        let printout = request.show(handle, async |window| {
            window.ask::<_, Printout>("print", printing, &[]).await
        });
        let Some(printout) = printout.await? else {
            return Ok(None);
        };
        let place = match printout.queue() {
            Some(queue) => Some(Place::Printer(queue.to_owned())),
            None => Self::file(request, handle, printing.title()).await?,
        };
        Ok(place.map(|place| (place, printout)))
    }

    /// The PDF file that the person picks for the document `title`.
    async fn file(
        request: &Request<'_>,
        handle: &OwnedObjectPath,
        title: &str,
    ) -> fdo::Result<Option<Place>> {
        let name = title.trim().replace('/', " ");
        let name = match name.trim_end_matches(".pdf").trim_start_matches('.') {
            "" => t!("Document"),
            name => name,
        };
        let pdf = Rule::Type("application/pdf".into());
        let wanted = Wanted {
            title: t!("PDF file").to_owned(),
            what: What::Save,
            filters: vec![Filter::new("PDF", [pdf])],
            name: format!("{name}.pdf"),
            ..Wanted::default()
        };
        let line = wanted.line();
        let line = line.map_err(|error| fdo::Error::Failed(error.to_string()))?;
        let picked = request.show(handle, async |window| {
            let Some(line) = window.run(["choose"], line.into_bytes()).await? else {
                return Ok(None);
            };
            let picked = Answer::read(&line)?.uris;
            let path = picked.first().and_then(|uri| path_from_uri(uri));
            path.map(Some).ok_or(io::ErrorKind::InvalidData.into())
        });
        Ok(picked.await?.map(Place::File))
    }
}
