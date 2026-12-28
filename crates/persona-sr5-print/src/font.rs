//! The fonts of a layout, of which the PDF gets the letters in use.

use crate::Read;
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};
use rustybuzz::{Face, UnicodeBuffer, ttf_parser::GlyphId};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use subsetter::GlyphRemapper;

pub struct Font {
    /// What the script calls it.
    pub alias: String,
    data: Vec<u8>,
    units: f32,
    glyphs: GlyphRemapper,
    /// By the glyph in the subset: its width in thousandths and its text.
    used: BTreeMap<u16, (f32, String)>,
    /// The same words are measured again and again, and shaping them takes the most time of all.
    shaped: HashMap<String, Rc<[Glyph]>>,
    /// Bytes of the font and of these words, about.
    pub weight: usize,
}

pub struct Glyph {
    id: u16,
    /// In units of the font.
    pub advance: f32,
    text: String,
}

impl Font {
    pub fn new(alias: &str, data: Vec<u8>) -> Read<Self> {
        let units = Face::from_slice(&data, 0)
            .filter(|face| face.tables().glyf.is_some())
            .map(|face| face.units_per_em() as f32)
            .ok_or_else(|| format!("{alias:?} is no TrueType font"))?;
        Ok(Font {
            alias: alias.into(),
            weight: data.len(),
            data,
            units,
            glyphs: GlyphRemapper::new(),
            used: BTreeMap::new(),
            shaped: HashMap::new(),
        })
    }

    fn face(&self) -> Face<'_> {
        Face::from_slice(&self.data, 0).expect("read before")
    }

    /// What a unit of the font is at a size.
    pub fn scale(&self, size: f32) -> f32 {
        size / self.units
    }

    pub fn has(&self, text: &str) -> bool {
        let face = self.face();
        text.chars()
            .all(|letter| face.glyph_index(letter).is_some())
    }

    pub fn shape(&mut self, text: &str) -> Rc<[Glyph]> {
        if let Some(known) = self.shaped.get(text) {
            return known.clone();
        }
        let mut buffer = UnicodeBuffer::new();
        buffer.push_str(text);
        let shaped = rustybuzz::shape(&self.face(), &[], buffer);
        let (infos, positions) = (shaped.glyph_infos(), shaped.glyph_positions());
        let glyphs = infos.iter().zip(positions).enumerate();
        let glyphs = glyphs.map(|(i, (info, position))| {
            let start = info.cluster as usize;
            let next = infos.get(i + 1);
            let end = next.map_or(text.len(), |next| next.cluster as usize);
            Glyph {
                id: info.glyph_id as u16,
                advance: position.x_advance as f32,
                text: text.get(start..end).unwrap_or_default().into(),
            }
        });
        let glyphs: Rc<[Glyph]> = glyphs.collect();
        self.weight += (glyphs.len() + 1) * 100;
        self.shaped.insert(text.into(), glyphs.clone());
        glyphs
    }

    /// The code of a glyph in the embedded subset, and its width there.
    pub fn code(&mut self, glyph: &Glyph) -> (u16, f32) {
        let code = self.glyphs.remap(glyph.id);
        if let Some((width, _)) = self.used.get(&code) {
            return (code, *width);
        }
        let width = self.face().glyph_hor_advance(GlyphId(glyph.id));
        let width = f32::from(width.unwrap_or(0)) * 1000.0 / self.units;
        self.used.insert(code, (width, glyph.text.clone()));
        (code, width)
    }

    pub fn is_used(&self) -> bool {
        !self.used.is_empty()
    }

    pub fn embed(&self, doc: &mut Document, number: usize) -> Read<ObjectId> {
        let subset = subsetter::subset(&self.data, 0, &self.glyphs)
            .map_err(|error| format!("font {:?}: {error}", self.alias))?;
        let length = subset.len() as i64;
        let file = doc.add_object(Stream::new(dictionary! { "Length1" => length }, subset));
        let name = format!("PERSNA+Font{number}");
        let face = self.face();
        let per_mille = |v: i16| (f32::from(v) * 1000.0 / self.units) as i64;
        let bounds = face.global_bounding_box();
        let bounds = [bounds.x_min, bounds.y_min, bounds.x_max, bounds.y_max];
        let descriptor = doc.add_object(dictionary! {
            "Type" => "FontDescriptor", "FontName" => name.as_str(), "Flags" => 4,
            "FontBBox" => bounds.map(|v| Object::Integer(per_mille(v))).to_vec(),
            "ItalicAngle" => 0,
            "Ascent" => per_mille(face.ascender()),
            "Descent" => per_mille(face.descender()),
            "CapHeight" => face.capital_height().map_or(700, per_mille),
            "StemV" => 90, "FontFile2" => file,
        });
        let unicode = doc.add_object(Stream::new(Dictionary::new(), self.texts().into_bytes()));
        let widths = self.used.iter();
        let widths = widths.flat_map(|(code, (width, _))| {
            [Object::from(i64::from(*code)), vec![(*width).into()].into()]
        });
        let descendant = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "CIDFontType2", "BaseFont" => name.as_str(),
            "CIDSystemInfo" => dictionary! {
                "Registry" => Object::string_literal("Adobe"),
                "Ordering" => Object::string_literal("Identity"), "Supplement" => 0,
            },
            "FontDescriptor" => descriptor, "W" => widths.collect::<Vec<_>>(),
            "CIDToGIDMap" => "Identity",
        });
        Ok(doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type0", "BaseFont" => name.as_str(),
            "Encoding" => "Identity-H", "DescendantFonts" => vec![descendant.into()],
            "ToUnicode" => unicode,
        }))
    }

    /// Which text each glyph stands for, to search and copy it.
    fn texts(&self) -> String {
        let mut map = String::from(
            "/CIDInit /ProcSet findresource begin 12 dict begin begincmap /CMapName /U def /CMapType 2 def\n\
             1 begincodespacerange <0000> <ffff> endcodespacerange\n",
        );
        for (code, (_, text)) in &self.used {
            let units = text.encode_utf16().map(|unit| format!("{unit:04x}"));
            let text: String = units.collect();
            map += &format!("1 beginbfchar <{code:04x}> <{text}> endbfchar\n");
        }
        map + "endcmap end end"
    }
}
