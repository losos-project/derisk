//! The words the answers turn into: the first prompt, and the instructions
//! every later chat gets.

use super::{AppSetup, PWA_MANIFEST};

impl AppSetup {
    /// The prompt the answers add up to: everything the agent needs to start,
    /// in the order it will do it.
    #[must_use]
    pub fn prompt(&self) -> String {
        let metadata = &self.metadata;
        let name = metadata.name.trim();
        let version = metadata.version.trim();
        let mut prompt = format!(
            "Build a new app, {}, in {}.\n\n",
            self.display_name(),
            self.folder().display()
        );
        prompt.push_str("## What it should do\n\n");
        prompt.push_str(self.description.trim());
        prompt.push_str("\n\n## Language\n\n");
        prompt.push_str(&format!(
            "Write it in {}. {}\n\n",
            self.language.name(),
            self.language.toolkit()
        ));

        prompt.push_str("## Package metadata\n\n");
        prompt.push_str(&format!("- Package name: `{name}`\n"));
        prompt.push_str(&format!("- Display name: {}\n", self.display_name()));
        if !metadata.summary.trim().is_empty() {
            prompt.push_str(&format!("- Summary: {}\n", metadata.summary.trim()));
        }
        prompt.push_str(&format!("- Version: {version}\n"));
        if !metadata.license.trim().is_empty() {
            prompt.push_str(&format!("- Licence: {}\n", metadata.license.trim()));
        }
        if !metadata.homepage.trim().is_empty() {
            prompt.push_str(&format!("- Homepage: {}\n", metadata.homepage.trim()));
        }
        prompt.push('\n');

        prompt.push_str("## Packaging\n\n");
        if self.flatpak {
            let runtime = metadata.flatpak_runtime;
            let id = metadata.flatpak_id.trim();
            let mut finish_args = vec!["--socket=wayland", "--socket=fallback-x11", "--share=ipc"];
            if metadata.flatpak_gpu {
                finish_args.push("--device=dri");
            }
            if metadata.flatpak_network {
                finish_args.push("--share=network");
            }
            if metadata.flatpak_home {
                finish_args.push("--filesystem=home");
            }
            if metadata.flatpak_audio {
                finish_args.push("--socket=pulseaudio");
            }
            prompt.push_str(&format!(
                "- **Flatpak.** Write a flatpak-builder manifest, `{id}.yml`, with app ID `{id}`, \
                 runtime `{}` version `{}`, SDK `{}` and whatever SDK extension {} needs, and \
                 exactly these finish-args: {}. Ask before adding any other permission. Add \
                 `{id}.desktop` and `{id}.metainfo.xml` (summary, licence, version {version}) \
                 so Bazaar and Flathub can list it.\n",
                runtime.id(),
                metadata.flatpak_runtime_version.trim(),
                runtime.sdk(),
                self.language.name(),
                finish_args
                    .iter()
                    .map(|arg| format!("`{arg}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ));
        }
        if self.wasm {
            prompt.push_str(&format!(
                "- **WASM app.** Build `{name}` for `wasm32-wasip2` as a `wasi:cli` command \
                 any WASI runtime can run, with `cargo build --target wasm32-wasip2`. It runs \
                 sandboxed with no file or network access, so keep everything it needs in \
                 memory.\n"
            ));
            if let Some(manifest) = self.pwa_manifest() {
                let manifest = serde_json::to_string_pretty(&manifest).unwrap_or_default();
                prompt.push_str(&format!(
                    "- **PWA.** The WASM app also runs in a browser as an installable web app. \
                     The Agent wrote `{PWA_MANIFEST}` in the app's folder; keep it as it is unless \
                     I ask, and if it is missing, write it with exactly this:\n\n```json\n\
                     {manifest}\n```\n\n  Build a browser version of the same UI with \
                     GPUI's web platform (`gpui_web`, for `wasm32-unknown-unknown`, with trunk), with an `index.html` that \
                     links the manifest, a service worker that caches the app so it works \
                     offline, and the three icons the manifest names.\n"
                ));
            }
        }
        for plugin in self.plugins() {
            let crate_name = format!("{name}-{}", plugin.folder());
            let module = crate_name.replace('-', "_");
            let folder = plugin.folder();
            prompt.push_str(&format!(
                "- **{}.** The Agent wrote a starter crate, `{crate_name}`, in `{folder}/`. It \
                 depends on derisk's SDK by git, so it builds against the interface derisk \
                 ships: read `{}` and the bundled plugins under `{}` in \
                 https://github.com/losos-project/derisk before changing it. Keep the plugin's \
                 manifest name `{name}`, and list only the inputs and action kinds it uses: \
                 derisk shows a plugin only what its manifest asks for and drops anything \
                 outside it. Test its logic with `cargo test` in `{folder}/`. Build it with \
                 `cargo build --release --target wasm32-unknown-unknown`, then make it a \
                 component with `wasm-tools component new \
                 target/wasm32-unknown-unknown/release/{module}.wasm -o {name}.wasm` \
                 (`cargo install wasm-tools` if it is missing). Never build it for \
                 `wasm32-wasip2`: derisk gives plugins no WASI and refuses one that imports \
                 it. To install it, copy `{name}.wasm` to `~/.local/share/{}/`, sign it there \
                 with `derisk-sign {name}.wasm`, which trusts the key the first time; derisk loads it the next time the \
                 session starts.\n",
                capitalized(plugin.name()),
                plugin.wit(),
                plugin.examples(),
                plugin.install_dir(),
            ));
        }
        prompt.push_str(
            "\nWhen it works, tell me what you built, how to run it, and how to install each \
             package.",
        );
        prompt
    }

    /// What every later chat in the project is told about the app.
    #[must_use]
    pub fn instructions(&self) -> String {
        let mut kinds = Vec::new();
        if self.flatpak {
            kinds.push(format!("a Flatpak ({})", self.metadata.flatpak_id.trim()));
        }
        if self.wasm {
            kinds.push("a WASM app (wasm32-wasip2)".to_owned());
        }
        for plugin in self.plugins() {
            kinds.push(format!("a {} in {}/", plugin.name(), plugin.folder()));
        }
        format!(
            "This project builds {} (package `{}`), in {}, written in {}. It ships as {}.",
            self.display_name(),
            self.metadata.name.trim(),
            self.folder().display(),
            self.language.name(),
            join_list(&kinds),
        )
    }
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

fn join_list(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [first @ .., last] => format!("{} and {last}", first.join(", ")),
    }
}
