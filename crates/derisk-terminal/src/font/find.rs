//! Finding the theme's family and its fallbacks among the installed fonts,
//! and loading their faces.

use std::{collections::HashMap, sync::Arc};

use swash::scale::ScaleContext;

use super::{
    Cell, Error, Fonts, Style,
    face::{Face, FaceIndex},
};

/// Families every terminal can fall back to, after the theme's own: the
/// icons alone, then the monospace fonts most systems carry.
const FALLBACKS: [&str; 6] = [
    "Symbols Nerd Font Mono",
    "Symbols Nerd Font",
    "DejaVu Sans Mono",
    "Noto Sans Mono",
    "Liberation Mono",
    "Noto Sans Symbols 2",
];

impl Fonts {
    /// The system's fonts, the monospace `family` first, `size` pixels large.
    ///
    /// # Errors
    ///
    /// When no monospace font is installed.
    pub fn new(family: &str, size: f32) -> Result<Self, Error> {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        Self::with_database(db, family, size)
    }

    /// Like [`Fonts::new`], from fonts already loaded into `db`.
    ///
    /// # Errors
    ///
    /// When `db` has no monospace font.
    pub fn with_database(db: fontdb::Database, family: &str, size: f32) -> Result<Self, Error> {
        let mut fonts = Self {
            db,
            faces: Vec::new(),
            primary: [0; 4],
            fallbacks: Vec::new(),
            loaded: HashMap::new(),
            found: HashMap::new(),
            scale: ScaleContext::new(),
            size,
            cell: Cell {
                width: 1,
                height: 1,
                baseline: 1,
                underline: 0,
                stroke: 1,
            },
        };
        let names = [
            format!("{family} Nerd Font"),
            format!("{family} Nerd Font Mono"),
            family.to_owned(),
        ];
        let regular = names
            .iter()
            .find_map(|name| fonts.query(name, Style::Regular))
            .or_else(|| {
                FALLBACKS[2..]
                    .iter()
                    .find_map(|name| fonts.query(name, Style::Regular))
            })
            .or_else(|| {
                let id = fonts.db.faces().find(|face| face.monospaced)?.id;
                Some((id, fonts.db.face(id)?.families.first()?.0.clone()))
            })
            .ok_or(Error::NoFont)?;
        let (regular_id, name) = regular;
        let regular = fonts.face(regular_id).ok_or(Error::NoFont)?;
        fonts.primary = [regular; 4];
        for (slot, style) in [(1, Style::Bold), (2, Style::Italic), (3, Style::BoldItalic)] {
            fonts.primary[slot] = match fonts.query(&name, style) {
                Some((id, _)) if id != regular_id => fonts.face(id).unwrap_or(regular),
                _ => fonts.synthetic(regular, style),
            };
        }
        for name in FALLBACKS {
            if let Some((id, _)) = fonts.query(name, Style::Regular)
                && let Some(face) = fonts.face(id)
                && face != regular
                && !fonts.fallbacks.contains(&face)
            {
                fonts.fallbacks.push(face);
            }
        }
        fonts.cell = fonts.measure();
        Ok(fonts)
    }

    /// The best face of `name` for `style`, if the family is installed, with
    /// the family's name as the database spells it.
    fn query(&self, name: &str, style: Style) -> Option<(fontdb::ID, String)> {
        let query = fontdb::Query {
            families: &[fontdb::Family::Name(name)],
            weight: if style.bold() {
                fontdb::Weight::BOLD
            } else {
                fontdb::Weight::NORMAL
            },
            stretch: fontdb::Stretch::Normal,
            style: if style.italic() {
                fontdb::Style::Italic
            } else {
                fontdb::Style::Normal
            },
        };
        let id = self.db.query(&query)?;
        let face = self.db.face(id)?;
        // fontdb answers with the nearest weight and style it has; a regular
        // face standing in for bold is better synthesised.
        let matches = (face.weight.0 >= 600) == style.bold()
            && (face.style != fontdb::Style::Normal) == style.italic();
        matches.then(|| {
            (
                id,
                face.families
                    .first()
                    .map_or(name.to_owned(), |f| f.0.clone()),
            )
        })
    }

    /// Loads face `id`, or returns it if it already is.
    pub(super) fn face(&mut self, id: fontdb::ID) -> Option<FaceIndex> {
        if let Some(&index) = self.loaded.get(&id) {
            return Some(index);
        }
        let (source, index) = self.db.face_source(id)?;
        let data = match source {
            fontdb::Source::Binary(data) | fontdb::Source::SharedFile(_, data) => {
                (*data).as_ref().to_vec()
            }
            fontdb::Source::File(path) => std::fs::read(path).ok()?,
        };
        let face = Face::load(Arc::new(data), index)?;
        self.faces.push(face);
        let at = self.faces.len() - 1;
        self.loaded.insert(id, at);
        Some(at)
    }

    /// A copy of face `regular` drawn thicker or slanted for `style`.
    fn synthetic(&mut self, regular: FaceIndex, style: Style) -> FaceIndex {
        let base = &self.faces[regular];
        self.faces.push(Face {
            data: base.data.clone(),
            offset: base.offset,
            key: base.key,
            synthetic: Some(style),
        });
        self.faces.len() - 1
    }
}
