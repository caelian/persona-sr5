//! Drawing on PDF pages. Points, y downwards from the top left.
//!
//! What reaches the canvas is checked before, in `values` and `script`: numbers are finite, and
//! there is a page.

use crate::Read;
use crate::font::{Font, Glyph};
use crate::picture::Picture;
use std::collections::BTreeSet;
use std::io::Write;
use std::rc::Rc;

pub type Rgb = [f32; 3];
pub type Point = (f32, f32);

pub fn rgb(hex: u32) -> Rgb {
    [16, 8, 0].map(|shift| ((hex >> shift) & 255) as f32 / 255.0)
}

/// The next piece of an outline: straight to a point, or a curve by its two handles to one.
#[derive(Clone, Copy)]
pub enum Step {
    To(Point),
    Curve(Point, Point, Point),
}

/// As in PDF: where a point goes is (ax + cy + e, bx + dy + f).
pub type Matrix = [f32; 6];
pub const STILL: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn put_at([a, b, c, d, e, f]: Matrix, (x, y): Point) -> Point {
    (a * x + c * y + e, b * x + d * y + f)
}

/// First the one, then the other.
fn chained([a, b, c, d, e, f]: Matrix, then: Matrix) -> Matrix {
    let origin = put_at(then, (0.0, 0.0));
    let along = |p: Point| {
        let (x, y) = put_at(then, p);
        (x - origin.0, y - origin.1)
    };
    let ((a, b), (c, d), (e, f)) = (along((a, b)), along((c, d)), put_at(then, (e, f)));
    [a, b, c, d, e, f]
}

#[derive(Clone, Copy)]
pub struct Style {
    /// Its place among the fonts.
    pub font: usize,
    pub size: f32,
    pub color: Rgb,
    pub tracking: f32,
    /// How far the letters lean, as a part of their height.
    pub slant: f32,
}

#[derive(Clone, Copy)]
pub struct Paint {
    pub fill: Option<Rgb>,
    pub stroke: Option<(Rgb, f32)>,
    pub dash: Option<(f32, f32)>,
}

/// A box to tick on a screen, drawn by its two appearances.
pub struct Tick {
    pub name: String,
    pub corners: [Point; 4],
    pub line: Rgb,
    pub mark: Rgb,
    /// What still shows on the mark.
    pub over: Vec<u8>,
}

/// A box to type in on a screen, of which nothing shows but what is typed.
pub struct Input {
    pub name: String,
    pub corners: [Point; 4],
    pub font: usize,
    pub color: Rgb,
    pub centered: bool,
}

/// Where less of a drawing shows: down to a rest, step by step in each list of nested shapes.
#[derive(Default)]
pub struct Veil {
    pub shapes: Vec<Vec<Vec<Point>>>,
    pub rest: f32,
}

/// How much of a drawing shows where: in full up to a radius, and gone at another.
pub struct Mask {
    pub center: Point,
    pub radii: (f32, f32),
    pub veil: Veil,
    /// Of its page.
    pub size: (f32, f32),
}

/// Colors that change from one point to another, each with its part of the way.
pub struct Sheen {
    pub from: Point,
    pub to: Point,
    pub colors: Vec<(f32, Rgb)>,
}

/// A color that turns into another away from the center.
pub struct Glow {
    pub center: Point,
    pub radius: f32,
    pub inner: Rgb,
    pub outer: Rgb,
}

pub struct Page {
    pub size: (f32, f32),
    pub content: Vec<u8>,
    pub ticks: Vec<Tick>,
    pub inputs: Vec<Input>,
}

pub struct Canvas {
    pub(crate) fonts: Vec<Font>,
    pub(crate) pages: Vec<Page>,
    /// In percent: all there are, and the one in force.
    pub(crate) alphas: BTreeSet<u8>,
    alpha: u8,
    /// Where the drawing is moved to now, for boxes to tick or type in, which are no drawing.
    matrix: Matrix,
    pub(crate) masks: Vec<Mask>,
    pub(crate) sheens: Vec<Sheen>,
    pub(crate) glows: Vec<Glow>,
    pub(crate) pictures: Vec<Picture>,
    pub(crate) bookmarks: Vec<(String, usize)>,
    /// Without any color, for e-readers.
    grey: bool,
    /// Bytes of all that was drawn, about.
    weight: usize,
}

impl Canvas {
    pub fn new(grey: bool) -> Self {
        Canvas {
            fonts: Vec::new(),
            pages: Vec::new(),
            alphas: BTreeSet::new(),
            alpha: 100,
            matrix: STILL,
            masks: Vec::new(),
            sheens: Vec::new(),
            glows: Vec::new(),
            pictures: Vec::new(),
            bookmarks: Vec::new(),
            grey,
            weight: 0,
        }
    }

    fn page(&mut self) -> &mut Page {
        self.pages.last_mut().expect("checked before")
    }

    fn put(&mut self, command: std::fmt::Arguments) {
        let content = &mut self.page().content;
        let before = content.len();
        content.write_fmt(command).expect("in memory");
        content.push(b'\n');
        self.weight += self.page().content.len() - before;
    }

    /// Bytes of all that was drawn and read, about: a layout is stopped at too many.
    pub fn weight(&self) -> usize {
        self.weight + self.fonts.iter().map(|font| font.weight).sum::<usize>()
    }

    pub fn add_page(&mut self, size: (f32, f32)) {
        self.weight += size_of::<Page>();
        self.pages.push(Page {
            size,
            content: Vec::new(),
            ticks: Vec::new(),
            inputs: Vec::new(),
        });
        self.put(format_args!("1 0 0 -1 0 {} cm", size.1));
    }

    pub fn add_font(&mut self, alias: &str, data: Vec<u8>) -> Read<()> {
        if self.font(alias).is_some() {
            return Err(format!("there already is a font {alias:?}"));
        }
        self.fonts.push(Font::new(alias, data)?);
        Ok(())
    }

    /// The place of a font.
    pub fn font(&self, alias: &str) -> Option<usize> {
        self.fonts.iter().position(|font| font.alias == alias)
    }

    /// Whether a font has all the letters of a text.
    pub fn has(&self, font: usize, text: &str) -> bool {
        self.fonts[font].has(text)
    }

    /// Moves, turns, scales or mirrors what follows, until `unplace` gets what this returns.
    pub fn place(&mut self, matrix: Matrix) -> Matrix {
        let [a, b, c, d, e, f] = matrix;
        self.put(format_args!(
            "q {a:.5} {b:.5} {c:.5} {d:.5} {e:.3} {f:.3} cm"
        ));
        let now = chained(matrix, self.matrix);
        std::mem::replace(&mut self.matrix, now)
    }

    pub fn unplace(&mut self, before: Matrix) {
        self.end();
        self.matrix = before;
    }

    pub fn bookmark(&mut self, title: &str) {
        self.weight += title.len() + 100;
        self.bookmarks.push((title.into(), self.pages.len() - 1));
    }

    /// Begins what is on the layer that a viewer can hide.
    pub fn begin_art(&mut self) {
        self.put(format_args!("/OC /Art BDC q"));
    }

    pub fn end_art(&mut self) {
        self.put(format_args!("Q EMC"));
    }

    /// Weaker than what surrounds it, until `unfade` gets what this returns.
    pub fn fade(&mut self, percent: f32) -> u8 {
        let now = (f32::from(self.alpha) * percent.clamp(0.0, 100.0) / 100.0).round() as u8;
        let before = std::mem::replace(&mut self.alpha, now);
        self.alphas.insert(now);
        self.put(format_args!("q /A{now} gs"));
        before
    }

    pub fn unfade(&mut self, before: u8) {
        self.end();
        self.alpha = before;
    }

    /// Where the drawing of the page is now, for `lift`.
    pub fn mark(&self) -> usize {
        self.pages.last().map_or(0, |page| page.content.len())
    }

    /// Takes off what came after the mark, for `lower` to put it back above what is drawn next.
    pub fn lift(&mut self, mark: usize) -> Vec<u8> {
        let content = &mut self.page().content;
        // Never within a command: what was put below in the meantime has moved the marks.
        let rest = content.get(mark.saturating_sub(1)..).unwrap_or_default();
        let line = rest.iter().position(|byte| *byte == b'\n');
        let at = line.map_or(content.len(), |line| mark.max(1) + line);
        content.split_off(at)
    }

    pub fn lower(&mut self, above: Vec<u8>) {
        self.page().content.extend(above);
    }

    /// Begins what fades, until `end`.
    pub fn mask(&mut self, mask: Mask) {
        let shapes = mask.veil.shapes.iter().flatten();
        let points: usize = shapes.map(|shape| shape.len() + 3).sum();
        self.weight += size_of::<Mask>() + points * size_of::<Point>();
        self.masks.push(mask);
        self.put(format_args!("q /M{} gs", self.masks.len() - 1));
    }

    /// Begins what only makes lighter what is there, until `end`.
    pub fn light(&mut self) {
        self.put(format_args!("q /L gs"));
    }

    /// Begins what is cut off, until `end`.
    pub fn clip(&mut self, outline: &[Step]) {
        self.put(format_args!("q"));
        self.trace(outline);
        self.put(format_args!("h W n"));
    }

    /// Ends a `mask`, a `light` or a `clip`.
    pub fn end(&mut self) {
        self.put(format_args!("Q"));
    }

    /// A color as this PDF has it: as light as it is, but grey, if that is all there is.
    fn toned(&self, color: Rgb) -> Rgb {
        match self.grey {
            true => [0.299 * color[0] + 0.587 * color[1] + 0.114 * color[2]; 3],
            false => color,
        }
    }

    pub fn glow(&mut self, glow: Glow) {
        let (inner, outer) = (self.toned(glow.inner), self.toned(glow.outer));
        self.glows.push(Glow {
            inner,
            outer,
            ..glow
        });
        self.put(format_args!("/G{} sh", self.glows.len() - 1));
    }

    pub fn sheen(&mut self, outline: &[Step], mut sheen: Sheen) {
        for (_, color) in &mut sheen.colors {
            *color = self.toned(*color);
        }
        self.weight += sheen.colors.len() * size_of::<(f32, Rgb)>();
        self.sheens.push(sheen);
        self.put(format_args!("q"));
        self.trace(outline);
        self.put(format_args!("h W n /H{} sh Q", self.sheens.len() - 1));
    }

    /// The place of a picture, which `read` gets, with its mask, if it is new.
    pub fn find_picture(
        &mut self,
        file: &str,
        read: impl FnOnce() -> Read<(Vec<u8>, Option<Vec<u8>>)>,
    ) -> Read<usize> {
        if let Some(known) = self.pictures.iter().position(|p| p.file == file) {
            return Ok(known);
        }
        let (data, mask) = read()?;
        let picture = Picture::new(file, data, mask, self.grey)?;
        self.weight += picture.weight();
        self.pictures.push(picture);
        Ok(self.pictures.len() - 1)
    }

    pub fn picture(&mut self, picture: usize, (x, y): Point, (wide, tall): (f32, f32)) {
        let foot = y + tall;
        self.put(format_args!(
            "q {wide:.2} 0 0 {:.2} {x:.2} {foot:.2} cm /P{picture} Do Q",
            -tall
        ));
    }

    fn trace(&mut self, outline: &[Step]) {
        for (i, step) in outline.iter().enumerate() {
            match *step {
                Step::To((x, y)) => {
                    let operator = if i == 0 { "m" } else { "l" };
                    self.put(format_args!("{x:.2} {y:.2} {operator}"));
                }
                Step::Curve(a, b, to) => self.put(format_args!(
                    "{:.2} {:.2} {:.2} {:.2} {:.2} {:.2} c",
                    a.0, a.1, b.0, b.1, to.0, to.1
                )),
            }
        }
    }

    /// An outline, painted as a line or as a closed shape.
    pub fn shape(&mut self, outline: &[Step], paint: Paint, close: bool) {
        self.put(format_args!("q"));
        if let Some([r, g, b]) = paint.fill.map(|color| self.toned(color)) {
            self.put(format_args!("{r:.3} {g:.3} {b:.3} rg"));
        }
        if let Some((color, width)) = paint.stroke {
            let [r, g, b] = self.toned(color);
            self.put(format_args!("{r:.3} {g:.3} {b:.3} RG {width} w"));
        }
        if let Some((on, off)) = paint.dash {
            self.put(format_args!("[{on} {off}] 0 d"));
        }
        self.trace(outline);
        let operator = match (paint.fill.is_some(), paint.stroke.is_some(), close) {
            (true, true, _) => "b",
            (true, false, _) => "f",
            (_, _, true) => "s",
            _ => "S",
        };
        self.put(format_args!("{operator} Q"));
    }

    /// The glyphs of a text and how wide each is.
    fn glyphs(
        &mut self,
        text: &str,
        style: Style,
    ) -> (Rc<[Glyph]>, impl Fn(&Glyph) -> f32 + use<>) {
        let font = &mut self.fonts[style.font];
        let scale = font.scale(style.size);
        let advance = move |glyph: &Glyph| glyph.advance * scale + style.tracking;
        (font.shape(text), advance)
    }

    pub fn measure(&mut self, text: &str, style: Style) -> f32 {
        let (glyphs, advance) = self.glyphs(text, style);
        let last = if glyphs.is_empty() {
            0.0
        } else {
            style.tracking
        };
        glyphs.iter().map(advance).sum::<f32>() - last
    }

    /// The size at which a text fits a width, at most the one it has.
    pub fn fit(&mut self, text: &str, style: Style, width: f32) -> f32 {
        let part = width / self.measure(text, style).max(0.01);
        // A size of nothing would be none.
        style.size * part.clamp(0.01, 1.0)
    }

    /// Text from a point of its base line on.
    pub fn text(&mut self, (x, y): Point, text: &str, style: Style) {
        let (glyphs, advance) = self.glyphs(text, style);
        let font = &mut self.fonts[style.font];
        let mut shown = String::new();
        for glyph in glyphs.iter() {
            let (code, width) = font.code(glyph);
            // Kerning and tracking are what differs from the width in the font.
            let kern = width - advance(glyph) / style.size * 1000.0;
            shown += &format!("<{code:04x}>");
            if kern.abs() > 0.5 {
                shown += &format!("{kern:.0}");
            }
        }
        let [r, g, b] = self.toned(style.color);
        self.put(format_args!(
            "BT {r:.3} {g:.3} {b:.3} rg /F{} {:.2} Tf 1 0 {:.4} -1 {x:.2} {y:.2} Tm [{shown}] TJ ET",
            style.font, style.size, style.slant
        ));
    }

    pub fn wrap(&mut self, text: &str, style: Style, width: f32) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        let (space, mut used) = (self.measure(" ", style), 0.0);
        for word in text.split_whitespace() {
            let needed = self.measure(word, style);
            match lines.last_mut() {
                Some(line) if used + space + needed <= width => {
                    *line += " ";
                    *line += word;
                    used += space + needed;
                }
                _ => {
                    lines.push(word.into());
                    used = needed;
                }
            }
        }
        lines
    }

    /// A box the reader can tick, with its corners clockwise from the top left. What was drawn
    /// since the mark comes off the page and shows on the box once it is ticked.
    pub fn tick(
        &mut self,
        name: &str,
        corners: [Point; 4],
        (line, mark): (Rgb, Rgb),
        since: usize,
    ) {
        let mut over = self.lift(since);
        let frame = Paint {
            fill: None,
            stroke: Some((line, 0.9)),
            dash: None,
        };
        self.shape(&corners.map(Step::To), frame, true);
        // The page knows a box by where it is on it.
        if self.matrix != STILL && !over.is_empty() {
            let matrix = self.matrix.map(|v| format!("{v:.4}")).join(" ");
            over = [format!("{matrix} cm\n").into_bytes(), over].concat();
        }
        let tick = Tick {
            name: name.into(),
            corners: corners.map(|corner| put_at(self.matrix, corner)),
            line: self.toned(line),
            mark: self.toned(mark),
            over,
        };
        self.page().ticks.push(tick);
    }

    /// A box the reader can type in, from its top left. Its text is as large as fits, so of the
    /// style only the font and the color count.
    pub fn input(
        &mut self,
        name: &str,
        (x, y): Point,
        (wide, tall): (f32, f32),
        style: Style,
        centered: bool,
    ) {
        let corners = [(x, y), (x + wide, y), (x + wide, y + tall), (x, y + tall)];
        let input = Input {
            name: name.into(),
            corners: corners.map(|corner| put_at(self.matrix, corner)),
            font: style.font,
            color: self.toned(style.color),
            centered,
        };
        self.weight += size_of::<Input>() + name.len();
        self.page().inputs.push(input);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_moved_box_is_ticked_where_it_shows() {
        let mut c = Canvas::new(false);
        c.add_page((200.0, 100.0));
        // Turned by a quarter around a point, then twice as large.
        let far = c.place([1.0, 0.0, 0.0, 1.0, 50.0, 20.0]);
        let turned = c.place([0.0, 2.0, -2.0, 0.0, 0.0, 0.0]);
        let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 5.0), (0.0, 5.0)];
        c.tick("a", corners, (rgb(0), rgb(0)), c.mark());
        c.unplace(turned);
        c.unplace(far);
        let shown = [(50.0, 20.0), (50.0, 40.0), (40.0, 40.0), (40.0, 20.0)];
        assert_eq!(c.pages[0].ticks[0].corners, shown);
        assert_eq!(c.matrix, STILL);
    }

    #[test]
    fn nothing_is_put_within_a_command() {
        let mut c = Canvas::new(false);
        c.add_page((200.0, 100.0));
        let line = |c: &mut Canvas| {
            let paint = Paint {
                fill: Some(rgb(0)),
                stroke: None,
                dash: None,
            };
            c.shape(&[Step::To((1.0, 1.0)), Step::To((9.0, 9.0))], paint, false);
        };
        let first = c.mark();
        line(&mut c);
        for mark in [first, first + 3, c.mark(), 0] {
            let all = c.pages[0].content.clone();
            let above = c.lift(mark);
            assert!(c.pages[0].content.ends_with(b"\n"), "{mark}");
            c.lower(above);
            assert_eq!(c.pages[0].content, all, "{mark}");
        }
        assert!(c.lift(c.mark()).is_empty());
        let above = c.lift(first);
        assert!(above.starts_with(b"q\n"));
    }
}
