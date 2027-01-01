//! The size of the paper in a printer, as GTK and the apps have it.

/// A sheet, by its name and its size in millimetres.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Paper {
    /// What printers call it, such as `A4`.
    name: String,
    width: f64,
    height: f64,
}

impl Paper {
    /// The sheet that a printer's `PageSize` is set to, if its size is known.
    pub(super) fn named(value: &str) -> Option<Self> {
        // `A4.Borderless` is the same sheet.
        let name = value.split('.').next().unwrap_or(value);
        let (width, height) = Self::size(name).or_else(|| Self::measured(name))?;
        let name = name.to_owned();
        Some(Self {
            name,
            width,
            height,
        })
    }

    pub(super) const fn name(&self) -> &str {
        self.name.as_str()
    }

    /// What a print setting calls it: the standard's name (PWG 5101.1), which
    /// says the size. GTK takes any other for an A4.
    pub(super) fn format(&self) -> String {
        let name = self.name.to_lowercase().replace('_', "-");
        format!("custom_{name}_{}x{}mm", self.width, self.height)
    }

    pub(super) const fn width(&self) -> f64 {
        self.width
    }

    pub(super) const fn height(&self) -> f64 {
        self.height
    }

    fn size(name: &str) -> Option<(f64, f64)> {
        Some(match name {
            "A2" => (420.0, 594.0),
            "A3" => (297.0, 420.0),
            "A4" => (210.0, 297.0),
            "A5" => (148.0, 210.0),
            "A6" => (105.0, 148.0),
            "B4" => (257.0, 364.0),
            "B5" => (182.0, 257.0),
            "B6" => (128.0, 182.0),
            "ISOB5" | "EnvISOB5" => (176.0, 250.0),
            "Letter" => (215.9, 279.4),
            "Legal" => (215.9, 355.6),
            "Tabloid" => (279.4, 431.8),
            "Executive" => (184.15, 266.7),
            "Statement" => (139.7, 215.9),
            "Oficio" => (215.9, 340.0),
            "Postcard" => (100.0, 148.0),
            "Env10" => (104.775, 241.3),
            "EnvC5" => (162.0, 229.0),
            "EnvC6" => (114.0, 162.0),
            "EnvDL" => (110.0, 220.0),
            "EnvMonarch" => (98.425, 190.5),
            _ => return None,
        })
    }

    /// A size that is its own name: `100x150mm`, `4x6in` or `4x6`, or
    /// `w288h432` in points.
    fn measured(name: &str) -> Option<(f64, f64)> {
        let inch = 25.4;
        if let Some((width, height)) = name.strip_prefix('w').and_then(|size| size.split_once('h'))
        {
            return Self::sides(width, height, inch / 72.0);
        }
        let (sides, unit) = match name.strip_suffix("mm") {
            Some(sides) => (sides, 1.0),
            None => (name.strip_suffix("in").unwrap_or(name), inch),
        };
        let (width, height) = sides.split_once('x')?;
        Self::sides(width, height, unit)
    }

    fn sides(width: &str, height: &str, unit: f64) -> Option<(f64, f64)> {
        let side = |text: &str| {
            let side: f64 = text.parse().ok()?;
            (side.is_finite() && side > 0.0).then_some(side * unit)
        };
        Some((side(width)?, side(height)?))
    }
}

#[cfg(test)]
mod tests;
