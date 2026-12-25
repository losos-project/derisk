//! The words the answers turn into: the first prompt, and the instructions
//! every later chat gets.

use super::{AppSetup, PWA_MANIFEST, PluginTemplate};

impl AppSetup {
    /// The prompt the answers add up to: everything the agent needs to start,
    /// in the order it will do it.
    #[must_use]
    pub fn prompt(&self) -> String {
        let mut sections = vec![
            self.goal_section(),
            self.metadata_section(),
            "## Packaging\n\n".to_owned(),
        ];
        if self.flatpak {
            sections.push(self.flatpak_section());
        }
        if self.wasm {
            sections.push(self.wasm_section());
            sections.extend(self.pwa_section());
        }
        sections.extend(self.plugins().map(|plugin| self.plugin_section(plugin)));
        sections.push(
            "\nWhen it works, tell me what you built, how to run it, and how to install each \
             package."
                .to_owned(),
        );
        sections.concat()
    }

    fn goal_section(&self) -> String {
        format!(
            "Build a new app, {}, in {}.\n\n\
             ## What it should do\n\n{}\n\n\
             ## Language\n\nWrite it in {}. {}\n\n",
            self.display_name(),
            self.folder().display(),
            self.description.trim(),
            self.language.name(),
            self.language.toolkit()
        )
    }

    fn metadata_section(&self) -> String {
        let metadata = &self.metadata;
        let rows = [
            ("Package name", format!("`{}`", metadata.name.trim())),
            ("Display name", self.display_name()),
            ("Summary", metadata.summary.trim().to_owned()),
            ("Version", metadata.version.trim().to_owned()),
            ("Licence", metadata.license.trim().to_owned()),
            ("Homepage", metadata.homepage.trim().to_owned()),
        ];
        let optional = ["Summary", "Licence", "Homepage"];
        let lines: Vec<String> = rows
            .into_iter()
            .filter(|(label, value)| !(value.is_empty() && optional.contains(label)))
            .map(|(label, value)| format!("- {label}: {value}\n"))
            .collect();
        format!("## Package metadata\n\n{}\n", lines.concat())
    }

    fn flatpak_section(&self) -> String {
        let metadata = &self.metadata;
        let (reach, devices) = (metadata.flatpak_reach, metadata.flatpak_devices);
        let mut finish_args = vec!["--socket=wayland", "--socket=fallback-x11", "--share=ipc"];
        let picked = [
            (devices.gpu, "--device=dri"),
            (reach.network, "--share=network"),
            (reach.home, "--filesystem=home"),
            (devices.audio, "--socket=pulseaudio"),
        ];
        finish_args.extend(picked.iter().filter(|(on, _)| *on).map(|(_, arg)| arg));
        let finish_args: Vec<String> = finish_args.iter().map(|arg| format!("`{arg}`")).collect();
        format!(
            "- **Flatpak.** Write a flatpak-builder manifest, `{id}.yml`, with app ID `{id}`, \
             runtime `{}` version `{}`, SDK `{}` and whatever SDK extension {} needs, and \
             exactly these finish-args: {}. Ask before adding any other permission. Add \
             `{id}.desktop` and `{id}.metainfo.xml` (summary, licence, version {}) \
             so Bazaar and Flathub can list it.\n",
            metadata.flatpak_runtime.id(),
            metadata.flatpak_runtime_version.trim(),
            metadata.flatpak_runtime.sdk(),
            self.language.name(),
            finish_args.join(", "),
            metadata.version.trim(),
            id = metadata.flatpak_id.trim(),
        )
    }

    fn wasm_section(&self) -> String {
        format!(
            "- **WASM app.** Build `{}` for `wasm32-wasip2` as a `wasi:cli` command \
             any WASI runtime can run, with `cargo build --target wasm32-wasip2`. It runs \
             sandboxed with no file or network access, so keep everything it needs in \
             memory.\n",
            self.metadata.name.trim()
        )
    }

    /// What to do for the browser, when the WASM app also runs there.
    fn pwa_section(&self) -> Option<String> {
        let manifest = serde_json::to_string_pretty(&self.pwa_manifest()?).unwrap_or_default();
        Some(format!(
            "- **PWA.** The WASM app also runs in a browser as an installable web app. \
             The Agent wrote `{PWA_MANIFEST}` in the app's folder; keep it as it is unless \
             I ask, and if it is missing, write it with exactly this:\n\n```json\n\
             {manifest}\n```\n\n  Build a browser version of the same UI with \
             GPUI's web platform (`gpui_web`, for `wasm32-unknown-unknown`, with trunk), with an `index.html` that \
             links the manifest, a service worker that caches the app so it works \
             offline, and the three icons the manifest names.\n"
        ))
    }

    fn plugin_section(&self, plugin: PluginTemplate) -> String {
        let name = self.metadata.name.trim();
        let folder = plugin.folder();
        let crate_name = format!("{name}-{folder}");
        let module = crate_name.replace('-', "_");
        format!(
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
        )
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
