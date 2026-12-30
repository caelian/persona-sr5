//! The file, once all is drawn.

use crate::Read;
use crate::canvas::{Canvas, Glow, Input, Mask, Point, Rgb, Sheen, Tick};
use lopdf::{Bookmark, Dictionary, Document, Object, ObjectId, Stream, dictionary};
use std::collections::BTreeSet;

fn numbers<const N: usize>(values: [f32; N]) -> Vec<Object> {
    values.map(Object::from).to_vec()
}

fn unit() -> Vec<Object> {
    vec![0.into(), 1.into()]
}

/// From one color or lightness to another.
fn blend(from: Vec<Object>, to: Vec<Object>) -> Dictionary {
    dictionary! {
        "FunctionType" => 2, "N" => 1, "Domain" => unit(), "C0" => from, "C1" => to,
    }
}

/// How light the form is, is how much of the drawing shows.
fn mask(doc: &mut Document, mask: &Mask) -> Dictionary {
    let ((x, y), (from, to), (wide, tall)) = (mask.center, mask.radii, mask.size);
    let shading = dictionary! {
        "ShadingType" => 3, "ColorSpace" => "DeviceGray",
        "Coords" => numbers([x, y, from, x, y, to]),
        "Function" => blend(vec![1.into()], vec![0.into()]),
        "Extend" => vec![true.into(), true.into()],
    };
    let (mut content, mut states) = (String::from("/S sh 0 g\n"), Dictionary::new());
    for (v, veil) in mask.veil.shapes.iter().enumerate() {
        let left = |step: usize| 1.0 - (1.0 - mask.veil.rest) * step as f32 / veil.len() as f32;
        for (k, shape) in veil.iter().enumerate() {
            // Shapes lie over each other, so each takes only its own part away.
            let part = 1.0 - left(k + 1) / left(k);
            states.set(format!("V{v}-{k}"), dictionary! { "ca" => part });
            content += &format!("/V{v}-{k} gs\n");
            for (n, (x, y)) in shape.iter().enumerate() {
                let operator = if n == 0 { "m" } else { "l" };
                content += &format!("{x:.2} {y:.2} {operator} ");
            }
            content += "f\n";
        }
    }
    let about = dictionary! {
        "Type" => "XObject", "Subtype" => "Form",
        "BBox" => numbers([0.0, 0.0, wide, tall]),
        "Group" => dictionary! { "S" => "Transparency", "CS" => "DeviceGray" },
        "Resources" => dictionary! {
            "Shading" => dictionary! { "S" => shading }, "ExtGState" => states,
        },
    };
    let form = doc.add_object(Stream::new(about, content.into_bytes()));
    dictionary! {
        "SMask" => dictionary! { "Type" => "Mask", "S" => "Luminosity", "G" => form },
    }
}

fn glow(glow: &Glow) -> Dictionary {
    let (x, y) = glow.center;
    dictionary! {
        "ShadingType" => 3, "ColorSpace" => "DeviceRGB",
        "Coords" => numbers([x, y, 0.0, x, y, glow.radius]),
        "Function" => blend(numbers(glow.inner), numbers(glow.outer)),
        "Extend" => vec![false.into(), true.into()],
    }
}

fn sheen(sheen: &Sheen) -> Dictionary {
    let colors = &sheen.colors;
    let pairs = colors.windows(2);
    let parts = pairs.map(|pair| blend(numbers(pair[0].1), numbers(pair[1].1)).into());
    let bounds = colors[1..colors.len() - 1]
        .iter()
        .map(|(at, _)| (*at).into());
    dictionary! {
        "ShadingType" => 2, "ColorSpace" => "DeviceRGB",
        "Coords" => numbers([sheen.from.0, sheen.from.1, sheen.to.0, sheen.to.1]),
        "Function" => dictionary! {
            "FunctionType" => 3, "Domain" => unit(),
            "Functions" => parts.collect::<Vec<_>>(), "Bounds" => bounds.collect::<Vec<_>>(),
            "Encode" => (1..colors.len()).flat_map(|_| unit()).collect::<Vec<_>>(),
        },
        "Extend" => vec![true.into(), true.into()],
    }
}

fn script(code: &str) -> Dictionary {
    dictionary! { "S" => "JavaScript", "JS" => Object::string_literal(code) }
}

/// A name for a field of the form; two of the same name would be filled in together.
fn field_name(wanted: &str, taken: &mut BTreeSet<String>) -> String {
    // A period would make it part of another field.
    let wanted = wanted.replace('.', " ");
    let numbered = (2..).map(|n| format!("{wanted} {n}"));
    let mut names = std::iter::once(wanted.clone()).chain(numbered);
    let name = names.find(|name| !taken.contains(name)).expect("endless");
    taken.insert(name.clone());
    name
}

/// What a field is on: its page, how high that is, and what its drawings use.
struct Ground {
    page: ObjectId,
    height: f32,
    resources: ObjectId,
}

impl Ground {
    /// Left, bottom, right and top of what is around the corners, measured from the foot.
    fn around(&self, corners: [Point; 4]) -> [f32; 4] {
        let (xs, ys) = (corners.map(|c| c.0), corners.map(|c| self.height - c.1));
        let least = |v: [f32; 4]| v.into_iter().fold(f32::MAX, f32::min);
        let most = |v: [f32; 4]| v.into_iter().fold(f32::MIN, f32::max);
        [least(xs), least(ys), most(xs), most(ys)]
    }
}

fn text_field(doc: &mut Document, ground: &Ground, name: &str, input: &Input) -> ObjectId {
    let [r, g, b] = input.color;
    // A size of 0 is one that fits.
    let look = format!("/T{} 0 Tf {r:.3} {g:.3} {b:.3} rg", input.font);
    doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "F" => 4, "P" => ground.page,
        "T" => lopdf::text_string(name), "Rect" => numbers(ground.around(input.corners)),
        "Q" => i64::from(input.centered), "DA" => Object::string_literal(look),
    })
}

fn tick_field(doc: &mut Document, ground: &Ground, name: &str, tick: Tick) -> ObjectId {
    let xs = tick.corners.map(|c| c.0);
    let ys = tick.corners.map(|c| ground.height - c.1);
    let [left, bottom, right, top] = ground.around(tick.corners);
    // With room for the line.
    let (left, bottom, right, top) = (left - 1.0, bottom - 1.0, right + 1.0, top + 1.0);
    let mut appearance = |marked: bool| {
        let ([r, g, b], [lr, lg, lb]): (Rgb, Rgb) = (tick.mark, tick.line);
        let mut shape = format!("{r:.3} {g:.3} {b:.3} rg {lr:.3} {lg:.3} {lb:.3} RG 0.9 w ");
        for (i, (x, y)) in xs.into_iter().zip(ys).enumerate() {
            let operator = if i == 0 { "m" } else { "l" };
            shape += &format!("{:.2} {:.2} {operator} ", x - left, y - bottom);
        }
        shape += if marked { "b" } else { "s" };
        let mut shape = shape.into_bytes();
        // Acrobat reads the resources again for each box, which takes it seconds for a page.
        let mut resources = Object::from(Dictionary::new());
        if marked && !tick.over.is_empty() {
            resources = ground.resources.into();
            // From the page, which is measured from its top, to the box.
            let (x, y) = (-left, ground.height - bottom);
            shape.extend(format!(" q 1 0 0 -1 {x:.2} {y:.2} cm ").into_bytes());
            shape.extend(&tick.over);
            shape.extend(b" Q");
        }
        let about = dictionary! {
            "Type" => "XObject", "Subtype" => "Form", "Resources" => resources,
            "BBox" => numbers([0.0, 0.0, right - left, top - bottom]),
        };
        doc.add_object(Stream::new(about, shape))
    };
    let (on, off) = (appearance(true), appearance(false));
    // Where `highlight.js` doesn't run, Acrobat may draw the box itself, with a check mark if not
    // told otherwise: "n" is a filled square.
    let [r, g, b] = tick.mark;
    doc.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Btn", "F" => 4, "P" => ground.page,
        "T" => lopdf::text_string(name), "Rect" => numbers([left, bottom, right, top]),
        "V" => "Off", "AS" => "Off",
        "DA" => Object::string_literal(format!("/ZaDb 0 Tf {r:.3} {g:.3} {b:.3} rg")),
        "MK" => dictionary! { "CA" => Object::string_literal("n") },
        "AP" => dictionary! { "N" => dictionary! { "On" => on, "Off" => off } },
    })
}

impl Canvas {
    pub fn finish(self, title: &str) -> Read<Vec<u8>> {
        if self.pages.is_empty() {
            return Err("the layout has no page".into());
        }
        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        let mut fonts = Dictionary::new();
        let used = self.fonts.iter().enumerate();
        for (i, font) in used.filter(|(_, font)| font.is_used()) {
            fonts.set(format!("F{i}"), font.embed(&mut doc, i)?);
        }
        let mut states = dictionary! { "L" => dictionary! { "BM" => "Screen" } };
        for alpha in &self.alphas {
            let value = f32::from(*alpha) / 100.0;
            let state = dictionary! { "ca" => value, "CA" => value };
            states.set(format!("A{alpha}"), state);
        }
        for (i, one) in self.masks.iter().enumerate() {
            let state = mask(&mut doc, one);
            states.set(format!("M{i}"), state);
        }
        let mut shadings = Dictionary::new();
        for (i, one) in self.glows.iter().enumerate() {
            shadings.set(format!("G{i}"), glow(one));
        }
        for (i, one) in self.sheens.iter().enumerate() {
            shadings.set(format!("H{i}"), sheen(one));
        }
        let mut pictures = Dictionary::new();
        for (i, picture) in self.pictures.into_iter().enumerate() {
            pictures.set(format!("P{i}"), picture.embed(&mut doc));
        }
        let art = doc.add_object(dictionary! {
            "Type" => "OCG", "Name" => Object::string_literal("Artwork"),
        });
        let resources = doc.add_object(dictionary! {
            "Font" => fonts, "ExtGState" => states, "Shading" => shadings, "XObject" => pictures,
            "Properties" => dictionary! { "Art" => art },
        });
        let (mut kids, mut fields) = (Vec::<ObjectId>::new(), Vec::<Object>::new());
        let mut names = BTreeSet::new();
        let dingbats = doc.add_object(dictionary! {
            "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "ZapfDingbats",
        });
        let mut field_fonts = dictionary! { "ZaDb" => dingbats };
        let inputs = self.pages.iter().flat_map(|page| &page.inputs);
        for font in inputs.map(|input| input.font).collect::<BTreeSet<_>>() {
            let whole = self.fonts[font].embed_whole(&mut doc, font);
            field_fonts.set(format!("T{font}"), whole);
        }
        for page in self.pages {
            let id = doc.new_object_id();
            let (wide, tall) = page.size;
            let ground = Ground {
                page: id,
                height: tall,
                resources,
            };
            let first = fields.len();
            for tick in page.ticks {
                let name = field_name(&tick.name, &mut names);
                fields.push(tick_field(&mut doc, &ground, &name, tick).into());
            }
            for input in &page.inputs {
                let name = field_name(&input.name, &mut names);
                fields.push(text_field(&mut doc, &ground, &name, input).into());
            }
            let content = doc.add_object(Stream::new(Dictionary::new(), page.content));
            let about = dictionary! {
                "Type" => "Page", "Parent" => pages_id, "Contents" => content,
                "Annots" => fields[first..].to_vec(),
                "MediaBox" => numbers([0.0, 0.0, wide, tall]),
            };
            doc.set_object(id, about);
            kids.push(id);
        }
        for (title, page) in self.bookmarks {
            doc.add_bookmark(Bookmark::new(title, [0.0; 3], 0, kids[page]), None);
        }
        let about = dictionary! {
            "Type" => "Pages", "Count" => kids.len() as i64, "Resources" => resources,
            "Kids" => kids.into_iter().map(Object::from).collect::<Vec<_>>(),
        };
        doc.set_object(pages_id, about);
        let mut catalog = dictionary! {
            "Type" => "Catalog", "Pages" => pages_id,
            "OCProperties" => dictionary! {
                "OCGs" => vec![art.into()],
                "D" => dictionary! { "ON" => vec![art.into()], "Order" => vec![art.into()] },
            },
            "AcroForm" => dictionary! {
                "Fields" => fields,
                "DR" => dictionary! { "Font" => field_fonts },
            },
            "OpenAction" => script(include_str!("highlight.js")),
            "AA" => dictionary! { "WC" => script("restoreHighlight();") },
            "ViewerPreferences" => dictionary! { "DisplayDocTitle" => true },
        };
        if let Some(outline) = doc.build_outline() {
            catalog.set("Outlines", outline);
        }
        let catalog = doc.add_object(catalog);
        let info = doc.add_object(dictionary! { "Title" => lopdf::text_string(title) });
        doc.trailer.set("Root", catalog);
        doc.trailer.set("Info", info);
        doc.compress();
        let mut bytes = Vec::new();
        doc.save_modern(&mut bytes).map_err(|e| e.to_string())?;
        Ok(bytes)
    }
}
