//! One call to a phone: from finding it to hanging up.

use std::{
    sync::{
        Arc,
        mpsc::{self, Sender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use derisk_machines::Manager;
use derisk_words::t;
use serde_json::json;

use super::{
    Error,
    book::Errand,
    code::Code,
    desk::Desk,
    file::Offer,
    link::{Link, Reader},
    packet::{Kind, Packet},
    teller::{Teller, Wanted},
};

/// A call to one phone.
pub struct Call {
    desk: Arc<Desk>,
    phone: String,
}

impl Call {
    /// A call to `phone`.
    #[must_use]
    pub fn new(desk: Arc<Desk>, phone: &str) -> Self {
        let phone = phone.to_owned();
        Self { desk, phone }
    }

    /// Calls it, pairs it if it is not paired, and stays on until either end
    /// hangs up.
    ///
    /// # Errors
    /// When the phone does not answer, or the connection breaks.
    pub fn make(&self, errand: &Errand) -> Result<(), Error> {
        let (link, mut reader, identity) = self.reach(errand)?;
        let name = identity.text("deviceName").unwrap_or_default();
        if errand.expected().is_none() && !self.pair(&link, &mut reader, name)? {
            return Ok(());
        }
        link.wait_forever()?;
        if !self.desk.book().connected(&self.phone, link.clone()) {
            return Ok(());
        }
        let (wanted, receiver) = mpsc::channel();
        let teller = Teller::new(link.clone(), self.desk.bus().clone(), &identity);
        thread::spawn(move || teller.run(&receiver));
        while let Some(packet) = reader.packet()? {
            if !self.take(&packet, &link, name, &wanted)? {
                break;
            }
        }
        link.close();
        Ok(())
    }

    /// Tries each place where the phone may be.
    fn reach(&self, errand: &Errand) -> Result<(Arc<Link>, Reader, Packet), Error> {
        let mut last = Error::Identity;
        for address in errand.addresses() {
            let expected = errand.expected().cloned();
            match Link::open(*address, self.desk.identity(), &self.phone, expected) {
                Ok(reached) => return Ok(reached),
                Err(error) => last = error,
            }
        }
        Err(last)
    }

    /// Asks the phone to pair, and whether it did.
    fn pair(&self, link: &Arc<Link>, reader: &mut Reader, name: &str) -> Result<bool, Error> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        let now = now.map_or(0, |now| now.as_secs());
        let timestamp = i64::try_from(now).unwrap_or_default();
        let mine = self.desk.identity().certificate();
        let code = Code::of(&mine, link.certificate(), timestamp)?;
        if !self.desk.book().asking(&self.phone, code, link.clone()) {
            return Ok(false);
        }
        let body = json!({ "pair": true, "timestamp": timestamp });
        link.send(&Packet::new(Kind::Pair, body))?;

        // KDE Connect gives a person as long.
        let until = Instant::now() + Duration::from_secs(30);
        loop {
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                link.send(&Packet::new(Kind::Pair, json!({ "pair": false })))?;
                return Ok(false);
            }
            link.wait(left)?;
            match reader.packet() {
                Ok(Some(packet)) if packet.kind() == Some(Kind::Pair) => {
                    let agreed = packet.says("pair");
                    let mut book = self.desk.book();
                    return Ok(agreed && book.agreed(&self.phone, name, link)?);
                }
                Ok(Some(_)) => {}
                Ok(None) => return Ok(false),
                Err(error) if Link::waited(&error) => {}
                Err(error) => return Err(error.into()),
            }
        }
    }

    /// Takes in a packet of a paired phone, and whether it still is one.
    fn take(
        &self,
        packet: &Packet,
        link: &Arc<Link>,
        name: &str,
        wanted: &Sender<Wanted>,
    ) -> Result<bool, Error> {
        match packet.kind() {
            Some(Kind::Pair) if packet.says("pair") => {
                link.send(&Packet::new(Kind::Pair, json!({ "pair": true })))?;
            }
            Some(Kind::Pair) => {
                self.desk.book().forget(&self.phone)?;
                return Ok(false);
            }
            Some(Kind::Share) => self.fetch(packet, link, name)?,
            Some(Kind::LockRequest) => {
                // A phone locks the screen and never unlocks it.
                if packet.says("setLocked")
                    && let Err(error) = self.desk.bus().lock()
                {
                    tracing::warn!(%error, "cannot lock the screen");
                }
                let _ = wanted.send(Wanted::Lock);
            }
            Some(Kind::StatusRequest) => Self::turn(packet, wanted),
            _ => {}
        }
        Ok(true)
    }

    /// Fetches a file beside everything else, and says when it is there.
    fn fetch(&self, packet: &Packet, link: &Link, name: &str) -> Result<(), Error> {
        let Some(offer) = Offer::of(packet) else {
            return Ok(());
        };
        let (desk, name) = (self.desk.clone(), name.to_owned());
        let (phone, certificate) = (link.address()?, link.certificate().clone());
        thread::spawn(move || {
            let fetched = offer.fetch(desk.identity(), phone, certificate, desk.downloads());
            let (title, text) = match fetched {
                Ok(file) => (file, t!("From %{phone}", phone = name)),
                Err(error) => (
                    t!("A file from %{phone} did not arrive", phone = name),
                    error.to_string(),
                ),
            };
            if let Err(error) = desk.bus().notify(t!("Phones"), &title, &text) {
                tracing::debug!(%error, "cannot say that a file came");
            }
        });
        Ok(())
    }

    /// Starts or stops a system if the phone asks for that, where nobody at
    /// the computer has to be asked for it, and has the phone told.
    fn turn(packet: &Packet, wanted: &Sender<Wanted>) {
        let request = packet.text("request").unwrap_or_default().to_owned();
        let machine = packet.text("machine").unwrap_or_default().to_owned();
        let wanted = wanted.clone();
        thread::spawn(move || {
            if matches!(request.as_str(), "start" | "stop") {
                let mut manager = Manager::default();
                let done = manager.for_desktop().map(|machines| {
                    let own = machines.machine(&machine)?.service;
                    match request.as_str() {
                        _ if own => Ok(()),
                        "start" => machines.start(&machine),
                        _ => machines.shut_down(&machine),
                    }
                });
                if let Some(Err(error)) = done {
                    tracing::warn!(%error, "cannot do that to a system");
                }
            }
            let _ = wanted.send(Wanted::Status);
        });
    }
}
