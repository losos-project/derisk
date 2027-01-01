//! The phones that the network has, as it announces them.

use std::net::SocketAddr;

use super::{
    super::found::{Instance, Service},
    Book,
};

/// A phone that the network has.
#[derive(Default)]
pub(super) struct Near {
    name: String,
    places: Vec<(Instance, Vec<SocketAddr>)>,
}

impl Near {
    /// What it calls itself.
    pub(super) const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Where it may be.
    pub(super) fn addresses(&self) -> Vec<SocketAddr> {
        let places = self.places.iter();
        places.flat_map(|(_, at)| at).copied().collect()
    }

    fn came(&mut self, instance: Instance, service: &Service) {
        if let Some(name) = service.word("name") {
            name.clone_into(&mut self.name);
        }
        self.went(&instance);
        self.places.push((instance, service.addresses().to_vec()));
    }

    fn went(&mut self, instance: &Instance) {
        self.places.retain(|(known, _)| known != instance);
    }
}

impl Book {
    /// Notes that a phone is at `service`, and gives its ID.
    pub fn came(&mut self, instance: Instance, service: &Service) -> Option<String> {
        let wanted = |id: &&str| self.on() && Self::valid(id);
        let id = service.word("id").filter(wanted)?.to_owned();
        let near = self.near.entry(id.clone()).or_default();
        near.came(instance, service);
        Some(id)
    }

    /// Notes that an announcement is gone.
    pub fn went(&mut self, instance: &Instance) {
        for near in self.near.values_mut() {
            near.went(instance);
        }
        self.near.retain(|_, near| !near.places.is_empty());
    }

    /// Forgets what is near, for when nobody tells any more.
    pub fn nobody_near(&mut self) {
        self.near.clear();
    }

    /// The IDs KDE Connect allows.
    fn valid(id: &str) -> bool {
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_';
        (32..=38).contains(&id.len()) && id.bytes().all(allowed)
    }
}
