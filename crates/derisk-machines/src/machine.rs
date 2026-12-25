use crate::{Agent, Error, Label, METADATA_NAMESPACE, Phase, Result, State};

/// The template a machine was made from: a disk image pm turned into a
/// read-only base volume, which the machine's own disk is layered on.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct TemplateRef {
    /// The template's name, from its image's file name or the package.
    pub name: String,
    /// The SHA-256 of the image, in hex. Two templates with one name but
    /// different digests are two versions of it.
    pub digest: String,
}

/// One libvirt domain, as derisk shows it.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Machine {
    /// The domain's name, which is what pm and virsh call it.
    pub name: String,
    /// The domain's UUID, which stays the same for the machine's life.
    pub uuid: String,
    /// The colour its windows are drawn in.
    pub label: Label,
    /// The template it was made from, when pm made it from one.
    pub template: Option<TemplateRef>,
    /// The system it installed from CDs, when pm made it to install one
    /// (`pm machine create --installer`): `linux` or `windows`.
    pub system: Option<String>,
    /// Whether it has a screen of its own (a `<graphics>` device a viewer can
    /// attach to, not egl-headless), which
    /// a machine installing from a CD has for its installer, and a Windows
    /// machine for its whole desktop.
    pub screen: bool,
    /// Memory it is given, in MiB.
    pub memory_mib: u64,
    /// Virtual processors it is given.
    pub cpus: u32,
    /// Whether it runs.
    pub state: State,
    /// Its vsock address while it runs. libvirt picks it when the machine
    /// starts, and the guest cannot change it, so it is how the desktop
    /// knows which machine a connection came from.
    pub cid: Option<u32>,
    /// Whether the OS runs a part of itself in it, such as LosOS's Tor
    /// gateway, rather than it being a person's: `<pm:service>true` in its
    /// metadata, which LosOS's service machines carry. Such a machine is
    /// not listed for people to start, stop or open apps in, but its
    /// windows are still framed in its label.
    pub service: bool,
    /// Whether its guest agent has answered, which is how a machine that
    /// has booted is told from one still starting.
    pub agent: Agent,
}

impl Machine {
    /// Reads a machine from its domain XML (`virsh dumpxml`), in the state
    /// libvirt reports separately.
    ///
    /// The live XML of a running machine carries its vsock address; the
    /// inactive XML does not, and an address is only kept while the machine
    /// is [`State::is_active`].
    pub fn from_xml(xml: &str, state: State) -> Result<Machine> {
        let document = roxmltree::Document::parse(xml).map_err(|e| Error::Definition {
            name: "a machine".into(),
            reason: e.to_string(),
        })?;
        let domain = document.root_element();
        let child = |name: &str| domain.children().find(|n| n.has_tag_name(name));
        let text = |name: &str| child(name).and_then(|n| n.text()).map(str::trim);

        let name = text("name").unwrap_or_default().to_owned();
        let broken = |reason: &str| Error::Definition {
            name: name.clone(),
            reason: reason.into(),
        };
        if name.is_empty() {
            return Err(broken("it has no <name>"));
        }
        let uuid = text("uuid").ok_or_else(|| broken("it has no <uuid>"))?;

        let ours = child("metadata").and_then(|metadata| {
            metadata
                .children()
                .find(|n| n.has_tag_name((METADATA_NAMESPACE, "machine")))
        });
        let ours_child = |name: &str| {
            ours.and_then(|machine| {
                machine
                    .children()
                    .find(|n| n.has_tag_name((METADATA_NAMESPACE, name)))
            })
        };
        // A label this version does not know (a newer pm's) is red, as the
        // network has it, rather than refusing the whole machine.
        let label = ours_child("label").map_or(Label::default(), |n| {
            let name = n.text().unwrap_or_default().trim();
            name.parse().unwrap_or(Label::Red)
        });
        let template = ours_child("template").and_then(|n| {
            Some(TemplateRef {
                name: n.attribute("name")?.to_owned(),
                digest: n.attribute("digest")?.to_owned(),
            })
        });

        let system = ours_child("system")
            .and_then(|n| n.text())
            .map(|t| t.trim().to_owned())
            .filter(|t| !t.is_empty());
        let service = ours_child("service")
            .and_then(|n| n.text())
            .is_some_and(|t| t.trim() == "true");
        // egl-headless is only the GPU's render node for the guest's windows,
        // which nothing can connect to, so virt-viewer would fail on it.
        let screen = child("devices").is_some_and(|devices| {
            devices
                .children()
                .any(|n| n.has_tag_name("graphics") && n.attribute("type") != Some("egl-headless"))
        });

        let memory = child("memory").ok_or_else(|| broken("it has no <memory>"))?;
        let amount: u64 = memory
            .text()
            .and_then(|t| t.trim().parse().ok())
            .ok_or_else(|| broken("its <memory> is not a number"))?;
        let memory_mib = to_mib(amount, memory.attribute("unit").unwrap_or("KiB"))
            .ok_or_else(|| broken("its <memory> has a unit libvirt does not use"))?;
        let cpus = text("vcpu").and_then(|t| t.parse().ok()).unwrap_or(1);

        let cid = state
            .is_active()
            .then(|| {
                child("devices")?
                    .children()
                    .find(|n| n.has_tag_name("vsock"))?
                    .children()
                    .find(|n| n.has_tag_name("cid"))?
                    .attribute("address")?
                    .parse()
                    .ok()
            })
            .flatten();

        let agent = child("devices").map_or(Agent::None, Agent::from_devices);

        Ok(Machine {
            uuid: uuid.to_owned(),
            name,
            label,
            template,
            system,
            screen,
            memory_mib,
            cpus,
            state,
            cid,
            service,
            agent,
        })
    }

    /// How far along it is, for a person to read.
    #[must_use]
    pub fn phase(&self) -> Phase {
        // A system installed from a CD has no guest agent until its owner
        // adds one, so its silence says nothing.
        let silent = self.agent == Agent::Silent && self.system.is_none();
        Phase::new(self.state, silent)
    }

    /// Whether pm made it: only those carry a template or a system.
    #[must_use]
    pub fn from_pm(&self) -> bool {
        self.template.is_some() || self.system.is_some()
    }

    /// Whether it runs Windows, which has no `losos-guest-run` and no
    /// waypipe: its windows are its screen, or WinApps'.
    #[must_use]
    pub fn is_windows(&self) -> bool {
        self.system.as_deref() == Some("windows")
    }
}

/// libvirt's memory units (`formatdomain.html#memory-allocation`), in MiB.
fn to_mib(amount: u64, unit: &str) -> Option<u64> {
    let bytes: u128 = match unit {
        "b" | "bytes" => 1,
        "KB" => 1_000,
        "k" | "KiB" => 1 << 10,
        "MB" => 1_000_000,
        "M" | "MiB" => 1 << 20,
        "GB" => 1_000_000_000,
        "G" | "GiB" => 1 << 30,
        "TB" => 1_000_000_000_000,
        "T" | "TiB" => 1 << 40,
        _ => return None,
    };
    u64::try_from(u128::from(amount) * bytes / (1 << 20)).ok()
}

#[cfg(test)]
mod tests;
