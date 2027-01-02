//! What udev knows of one device.

use std::{collections::HashMap, path::Path};

use derisk_sys::fs;

/// The properties of a device in udev's database.
pub(super) struct Device {
    properties: HashMap<String, String>,
}

impl Device {
    /// The device udev calls `id`. One it does not know has no properties.
    pub(super) fn named(root: &Path, id: &str) -> Self {
        let file = root.join("run/udev/data").join(id);
        let text = fs::read_to_string(file).unwrap_or_default();
        let properties = text.lines().filter_map(|line| {
            let (key, value) = line.strip_prefix("E:")?.split_once('=')?;
            Some((key.to_owned(), value.trim().to_owned()))
        });
        Self {
            properties: properties.filter(|(_, value)| !value.is_empty()).collect(),
        }
    }

    fn first(&self, keys: [&str; 2]) -> Option<&str> {
        let found = keys.into_iter().find_map(|key| self.properties.get(key));
        found.map(String::as_str)
    }

    /// Who made it.
    pub(super) fn maker(&self) -> Option<&str> {
        self.first(["ID_VENDOR_FROM_DATABASE", "ID_VENDOR"])
    }

    /// What its maker calls it.
    pub(super) fn model(&self) -> Option<&str> {
        self.first(["ID_MODEL_FROM_DATABASE", "ID_MODEL"])
    }

    /// The bytes in all the memory modules it lists.
    pub(super) fn memory(&self) -> Option<u64> {
        let modules = self.properties.iter().filter_map(|(key, value)| {
            let module = key.strip_prefix("MEMORY_DEVICE_")?.strip_suffix("_SIZE")?;
            let listed = module.bytes().all(|digit| digit.is_ascii_digit());
            value.parse::<u64>().ok().filter(|_| listed)
        });
        Some(modules.sum()).filter(|&bytes| bytes > 0)
    }

    /// Maker and model as they are on the box. The database has the name of
    /// the chip first and that one after it, in brackets.
    pub(super) fn product(&self) -> Option<String> {
        let sold = |name: &str| {
            let inside = name.rsplit_once('[').and_then(|(_, rest)| {
                let (inside, _) = rest.split_once(']')?;
                Some(inside.to_owned())
            });
            inside.unwrap_or_else(|| name.to_owned())
        };
        let maker = self.maker().map(|maker| {
            let maker = sold(maker);
            let short = [" Corporation", ", Inc.", " Inc."]
                .iter()
                .find_map(|kind| maker.strip_suffix(kind));
            short.unwrap_or(&maker).to_owned()
        });
        Self::together(maker, Some(self.model().map(sold)?))
    }

    /// `model` after its `maker`, unless it names them itself.
    pub(super) fn together(maker: Option<String>, model: Option<String>) -> Option<String> {
        let (Some(maker), Some(model)) = (&maker, &model) else {
            return model.or(maker);
        };
        let lower = |name: &String| name.to_lowercase();
        if lower(model).starts_with(&lower(maker)) {
            return Some(model.clone());
        }
        Some(format!("{maker} {model}"))
    }
}
