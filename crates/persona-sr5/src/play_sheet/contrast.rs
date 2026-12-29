//! Checks that the texts of a PDF can be read: whether they stand out from what is really
//! behind them, in the 16 greys and the 160 dpi an A4 page has on an e-reader, and whether they run
//! into each other.

use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::vello_cpu::Pixmap;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{PixmapSettings, RenderCache, RenderSettings};
use lopdf::content::Content;
use lopdf::{Dictionary, Document, Object, ObjectId};
use std::collections::BTreeMap;

const SCALE: f32 = 160.0 / 72.0;
/// Figures from this size on need less.
const LARGE: f32 = 14.0;

type Matrix = [f32; 6];

struct Text {
    /// Moves it to where it shows, in points from the bottom left of the page.
    matrix: Matrix,
    at: (f32, f32),
    wide: f32,
    size: f32,
    color: [f32; 3],
    alpha: f32,
    shown: String,
}

impl Text {
    fn is_visible(&self) -> bool {
        !self.shown.trim().is_empty()
    }
}

/// The texts of each page, and the PDF without them.
pub struct Print {
    pages: Vec<Vec<Text>>,
    bare: Vec<u8>,
}

fn put_at([a, b, c, d, e, f]: Matrix, (x, y): (f32, f32)) -> (f32, f32) {
    (a * x + c * y + e, b * x + d * y + f)
}

fn chained(first: Matrix, then: Matrix) -> Matrix {
    let [a, b, c, d, _, _] = then;
    let turned = |x, y| (a * x + c * y, b * x + d * y);
    let ((p, q), (r, s)) = (turned(first[0], first[1]), turned(first[2], first[3]));
    let (e, f) = put_at(then, (first[4], first[5]));
    [p, q, r, s, e, f]
}

fn numbers<const N: usize>(values: &[Object]) -> [f32; N] {
    std::array::from_fn(|i| values[i].as_float().unwrap())
}

fn part<'a>(doc: &'a Document, of: &'a Dictionary, name: &[u8]) -> &'a Dictionary {
    let object = of.get(name).unwrap();
    doc.dereference(object).unwrap().1.as_dict().unwrap()
}

type Glyphs = BTreeMap<u16, (f32, String)>;

/// How wide each glyph of a font is, and the text it stands for.
fn glyphs(doc: &Document, font: &Dictionary) -> Glyphs {
    let map = doc.dereference(font.get(b"ToUnicode").unwrap()).unwrap().1;
    let map = map.as_stream().unwrap().decompressed_content().unwrap();
    let map = String::from_utf8(map).unwrap();
    let texts = map.lines().filter_map(|line| {
        let pair = line.strip_prefix("1 beginbfchar <")?;
        let (code, text) = pair.strip_suffix("> endbfchar")?.split_once("> <")?;
        let units = text.as_bytes().chunks(4);
        let hex = |digits| u16::from_str_radix(str::from_utf8(digits).unwrap(), 16).unwrap();
        let text = String::from_utf16_lossy(&units.map(hex).collect::<Vec<_>>());
        Some((hex(code.as_bytes()), text))
    });
    let texts: BTreeMap<u16, String> = texts.collect();
    let descendant = &font.get(b"DescendantFonts").unwrap().as_array().unwrap()[0];
    let descendant = doc.dereference(descendant).unwrap().1.as_dict().unwrap();
    let widths = descendant.get(b"W").unwrap().as_array().unwrap().chunks(2);
    let widths = widths.map(|pair| {
        let code = pair[0].as_i64().unwrap() as u16;
        let width = pair[1].as_array().unwrap()[0].as_float().unwrap();
        (code, (width, texts[&code].clone()))
    });
    widths.collect()
}

/// Takes the texts off a page.
fn take_texts(
    doc: &mut Document,
    page: ObjectId,
    resources: &Dictionary,
    fonts: &BTreeMap<Vec<u8>, Glyphs>,
) -> Vec<Text> {
    let content = Content::decode(&doc.get_page_content(page)).unwrap();
    let (mut texts, mut left, mut before) = (Vec::new(), Vec::new(), Vec::new());
    let mut now = ([1.0, 0.0, 0.0, 1.0, 0.0, 0.0], 1.0);
    let mut text: Option<(Text, &Glyphs)> = None;
    let none = BTreeMap::new();
    for operation in content.operations {
        let values = &operation.operands;
        match (operation.operator.as_str(), &mut text) {
            ("BT", _) => {
                let new = Text {
                    matrix: now.0,
                    at: (0.0, 0.0),
                    wide: 0.0,
                    size: 0.0,
                    color: [0.0; 3],
                    alpha: now.1,
                    shown: String::new(),
                };
                text = Some((new, &none));
                continue;
            }
            ("ET", _) => {
                texts.extend(text.take().map(|(text, _)| text));
                continue;
            }
            (operator, Some((text, font))) => {
                match operator {
                    "rg" => text.color = numbers(values),
                    "Tf" => {
                        *font = &fonts[values[0].as_name().unwrap()];
                        text.size = values[1].as_float().unwrap();
                    }
                    "Tm" => {
                        let [.., x, y] = numbers::<6>(values);
                        text.at = (x, y);
                    }
                    "TJ" => {
                        for value in values[0].as_array().unwrap() {
                            let Ok(codes) = value.as_str() else {
                                text.wide -= value.as_float().unwrap() / 1000.0 * text.size;
                                continue;
                            };
                            let (width, shown) = &font[&u16::from_be_bytes([codes[0], codes[1]])];
                            text.wide += width / 1000.0 * text.size;
                            text.shown += shown;
                        }
                    }
                    other => panic!("{other} within a text"),
                }
                continue;
            }
            ("q", _) => before.push(now),
            ("Q", _) => now = before.pop().unwrap(),
            ("cm", _) => now.0 = chained(numbers(values), now.0),
            ("gs", _) => {
                let states = part(doc, resources, b"ExtGState");
                if let Ok(alpha) = part(doc, states, values[0].as_name().unwrap()).get(b"ca") {
                    now.1 = alpha.as_float().unwrap();
                }
            }
            _ => {}
        }
        left.push(operation);
    }
    let left = Content { operations: left }.encode().unwrap();
    doc.change_page_content(page, left).unwrap();
    texts
}

/// How light one of the 16 greys is.
fn light(color: [f32; 3]) -> f32 {
    let grey = 0.299 * color[0] + 0.587 * color[1] + 0.114 * color[2];
    let grey = (grey * 15.0).round() / 15.0;
    if grey <= 0.04045 {
        grey / 12.92
    } else {
        ((grey + 0.055) / 1.055).powf(2.4)
    }
}

/// The contrast of a text with the worst of what is behind it.
fn contrast(text: &Text, behind: &Pixmap) -> f32 {
    let [a, b, ..] = text.matrix;
    let step = 1.0 / SCALE / a.hypot(b);
    let steps = |length: f32| (0..=(length / step) as usize).map(move |n| n as f32 * step);
    let mut found = Vec::new();
    for up in steps(text.size * 0.7) {
        for along in steps(text.wide) {
            let (x, y) = put_at(text.matrix, (text.at.0 + along, text.at.1 - up));
            let (x, y) = (x * SCALE, f32::from(behind.height()) - y * SCALE);
            if x < 0.0 || y < 0.0 || x >= behind.width().into() || y >= behind.height().into() {
                continue;
            }
            let pixel = behind.sample(x as u16, y as u16);
            let pixel = [pixel.r, pixel.g, pixel.b].map(|v| f32::from(v) / 255.0);
            let alpha = text.alpha;
            let ink = std::array::from_fn(|i| text.color[i] * alpha + pixel[i] * (1.0 - alpha));
            let (ink, ground) = (light(ink) + 0.05, light(pixel) + 0.05);
            found.push(ink.max(ground) / ink.min(ground));
        }
    }
    assert!(!found.is_empty(), "{:?} is off the page", text.shown);
    found.sort_by(f32::total_cmp);
    // A hairline behind it does no harm.
    found[found.len() / 50]
}

/// The texts of a page that run into each other, but for those that are turned.
fn colliding(texts: &[Text], page: usize) -> Vec<String> {
    let boxes = texts
        .iter()
        .filter(|text| text.is_visible() && text.matrix[1] == 0.0);
    let boxes = boxes.map(|text| {
        let (x, y) = text.at;
        let (left, foot) = put_at(text.matrix, (x, y));
        let (right, top) = put_at(text.matrix, (x + text.wide, y - text.size * 0.7));
        (left, right, foot, top, &text.shown)
    });
    let boxes: Vec<_> = boxes.collect();
    let mut found = Vec::new();
    for (i, a) in boxes.iter().enumerate() {
        for b in &boxes[i + 1..] {
            let (wide, tall) = (a.1.min(b.1) - a.0.max(b.0), a.3.min(b.3) - a.2.max(b.2));
            if wide > 0.5 && tall > 0.5 {
                found.push(format!("page {page}: {:?} and {:?}", a.4, b.4));
            }
        }
    }
    found
}

/// What is wrong with the contrast on a page, or that it has colors.
fn weak(texts: &[Text], page: usize, behind: &Pixmap) -> Vec<String> {
    let mut found = Vec::new();
    let mut ground = behind.data().iter();
    let mut colors = texts.iter().map(|text| text.color);
    if ground.any(|p| p.r != p.g || p.g != p.b) || colors.any(|[r, g, b]| r != g || g != b) {
        found.push(format!("page {page} has colors"));
    }
    for text in texts.iter().filter(|text| text.is_visible()) {
        let [a, b, ..] = text.matrix;
        let size = text.size * a.hypot(b);
        let contrast = contrast(text, behind);
        if contrast < if size >= LARGE { 4.5 } else { 7.0 } {
            let shown = &text.shown;
            found.push(format!(
                "page {page}: {shown:?} has {contrast:.1}:1 at {size:.1} pt"
            ));
        }
    }
    found
}

impl Print {
    pub fn read(pdf: &[u8]) -> Self {
        let mut doc = Document::load_mem(pdf).unwrap();
        let all = doc.catalog().unwrap().get(b"Pages").unwrap();
        let all = doc.dereference(all).unwrap().1.as_dict().unwrap();
        let resources = part(&doc, all, b"Resources").clone();
        let fonts = part(&doc, &resources, b"Font").iter();
        let fonts = fonts.map(|(name, font)| {
            let font = doc.dereference(font).unwrap().1.as_dict().unwrap();
            (name.clone(), glyphs(&doc, font))
        });
        let fonts = fonts.collect();
        let ids = doc.get_pages().into_values();
        let pages = ids
            .map(|id| take_texts(&mut doc, id, &resources, &fonts))
            .collect();
        let mut bare = Vec::new();
        doc.save_to(&mut bare).unwrap();
        Print { pages, bare }
    }

    pub fn colliding(&self) -> Vec<String> {
        let pages = self.pages.iter().zip(1..);
        pages
            .flat_map(|(texts, page)| colliding(texts, page))
            .collect()
    }

    /// For a print in grey: all texts need 7:1, large ones 4.5:1.
    pub fn weak(&self) -> Vec<String> {
        let bare = Pdf::new(self.bare.clone()).unwrap();
        let settings = PixmapSettings {
            x_scale: SCALE,
            y_scale: SCALE,
            bg_color: WHITE,
        };
        std::thread::scope(|scope| {
            let pages = bare.pages().iter().zip(&self.pages).zip(1..);
            let pages = pages.map(|((ground, texts), page)| {
                scope.spawn(move || {
                    let (cache, drawing) = (RenderCache::new(), RenderSettings::default());
                    let reading = InterpreterSettings::default();
                    let behind = hayro::render(ground, &cache, &reading, &drawing, &settings);
                    weak(texts, page, &behind)
                })
            });
            let pages: Vec<_> = pages.collect();
            let pages = pages.into_iter();
            pages.flat_map(|page| page.join().unwrap()).collect()
        })
    }
}
