//! Asking Wallhaven, and keeping a picture.

use std::{
    fs,
    io::BufWriter,
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

use derisk_decode::Decoder;
use image::{RgbImage, codecs::jpeg::JpegEncoder};
use ureq::tls::{RootCerts, TlsConfig};

use crate::{Answer, Fault, Kind, Picture, Search};

/// The way to Wallhaven. Its calls wait for the network, so make them off
/// the UI thread.
#[derive(Clone, Debug)]
pub struct Client {
    agent: ureq::Agent,
}

impl Default for Client {
    fn default() -> Self {
        let tls = TlsConfig::builder().root_certs(RootCerts::PlatformVerifier);
        let config = ureq::Agent::config_builder()
            .https_only(true)
            .tls_config(tls.build())
            .timeout_connect(Some(Duration::from_secs(20)))
            .timeout_global(Some(Duration::from_mins(3)));
        Self {
            agent: config.build().into(),
        }
    }
}

impl Client {
    /// The most bytes read of an answer or a preview.
    const fn small() -> u64 {
        4 << 20
    }

    /// The most bytes read of a picture.
    const fn large() -> u64 {
        128 << 20
    }

    /// One page of `search`.
    ///
    /// # Errors
    /// When Wallhaven cannot be reached or refuses.
    pub fn search(&self, search: &Search) -> Result<Answer, Fault> {
        let address = "https://wallhaven.cc/api/v1/search";
        let request = self.agent.get(address).query_pairs(search.query());
        let body = request.call()?.into_body().into_with_config();
        Answer::read(&body.limit(Self::small()).read_to_vec()?)
    }

    /// Fetches the previews of `pictures` and hands each to `show` as it
    /// comes, until `show` says to stop.
    pub fn previews(
        &self,
        pictures: &[Picture],
        show: impl Fn(&Picture, Result<RgbImage, Fault>) -> bool + Sync,
    ) {
        let left = Mutex::new(pictures.iter());
        let work = || {
            loop {
                let next = left.lock().ok().and_then(|mut left| left.next());
                let Some(picture) = next else { return };
                if !show(picture, self.fetch(picture.preview(), Self::small())) {
                    return;
                }
            }
        };
        // As many at a time.
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(work);
            }
        });
    }

    /// Puts `picture` in `folder`, unless it is there, and says where. It is
    /// written anew from its pixels, so nothing opens a stranger's file later.
    ///
    /// # Errors
    /// When the picture cannot be fetched, decoded or written.
    pub fn keep(&self, picture: &Picture, folder: &Path) -> Result<PathBuf, Fault> {
        let path = folder.join(picture.file_name());
        if !path.exists() {
            let pixels = self.fetch(picture.file(), Self::large())?;
            Self::write(&pixels, picture.kind(), &path).map_err(Fault::Save)?;
        }
        Ok(path)
    }

    fn fetch(&self, address: &str, most: u64) -> Result<RgbImage, Fault> {
        let body = self.agent.get(address).call()?.into_body();
        let bytes = body.into_with_config().limit(most).read_to_vec()?;
        Ok(Decoder::decode(&bytes)?.into_rgb8())
    }

    /// Writes beside `path` first, so that half a picture never has its name.
    fn write(pixels: &RgbImage, kind: Kind, path: &Path) -> Result<(), String> {
        let folder = path.parent().ok_or("it has no folder")?;
        fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let part = path.with_extension("part");
        let written = (|| {
            let file = fs::File::create(&part).map_err(|e| e.to_string())?;
            let mut out = BufWriter::new(file);
            match kind {
                // No loss can be seen at this quality.
                Kind::Jpeg => JpegEncoder::new_with_quality(&mut out, 95).encode_image(pixels),
                Kind::Png => pixels.write_to(&mut out, kind.format()),
            }
            .map_err(|e| e.to_string())?;
            let file = out.into_inner().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())?;
            fs::rename(&part, path).map_err(|e| e.to_string())
        })();
        if written.is_err() {
            // Nothing is left behind; the first error is the one to tell.
            let _ = fs::remove_file(&part);
        }
        written
    }
}
