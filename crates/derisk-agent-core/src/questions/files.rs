//! The files the setup leaves in the app's folder before the agent starts.

use super::{AppSetup, PWA_MANIFEST};

impl AppSetup {
    /// The web app manifest for the PWA build, when there is one.
    #[must_use]
    pub fn pwa_manifest(&self) -> Option<serde_json::Value> {
        let metadata = &self.metadata;
        if !self.wasm || !metadata.pwa {
            return None;
        }
        let short_name = match metadata.pwa_short_name.trim() {
            "" => self.display_name(),
            short => short.to_owned(),
        };
        let start_url = metadata.pwa_start_url.trim();
        let mut manifest = serde_json::json!({
            "name": self.display_name(),
            "short_name": short_name,
            "start_url": start_url,
            "scope": start_url,
            "display": metadata.pwa_display.value(),
            "theme_color": metadata.pwa_theme_color.trim(),
            "background_color": metadata.pwa_background_color.trim(),
            "icons": [
                {"src": "icons/icon-192.png", "sizes": "192x192", "type": "image/png"},
                {"src": "icons/icon-512.png", "sizes": "512x512", "type": "image/png"},
                {"src": "icons/icon-512-maskable.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"}
            ],
        });
        if !metadata.summary.trim().is_empty() {
            manifest["description"] = metadata.summary.trim().into();
        }
        Some(manifest)
    }

    /// Writes the PWA's manifest and each plugin's starter crate into the
    /// app's folder, leaving any file that is there already.
    ///
    /// # Errors
    /// When the folder or a file in it cannot be written.
    pub fn write_files(&self) -> std::io::Result<()> {
        let folder = self.folder();
        std::fs::create_dir_all(&folder)?;
        for plugin in self.plugins() {
            for (path, text) in self.plugin_files(plugin) {
                let path = folder.join(path);
                // The agent may have edited it since, and the prompt tells it
                // what to keep.
                if path.exists() {
                    continue;
                }
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(path, text)?;
            }
        }
        let Some(manifest) = self.pwa_manifest() else {
            return Ok(());
        };
        let path = folder.join(PWA_MANIFEST);
        if path.exists() {
            return Ok(());
        }
        let text = serde_json::to_string_pretty(&manifest).map_err(std::io::Error::other)?;
        std::fs::write(path, text + "\n")
    }
}
