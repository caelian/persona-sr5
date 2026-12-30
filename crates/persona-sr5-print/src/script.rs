//! The canvas for Rune: all that a layout is given, and how far it may go.

use crate::Read;
use crate::canvas::{Canvas, Glow, Mask, Matrix, Sheen, Veil, rgb};
use crate::values::*;
use base64::prelude::{BASE64_STANDARD, Engine};
use rune::runtime::{Function, VmError, budget};
use rune::sync::Arc;
use rune::termcolor::Buffer;
use rune::{Any, Context, ContextError, Diagnostics, Module, Source, Sources, Value, Vm};
use serde::Serialize;
use std::cell::{Cell, RefCell, RefMut};
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// The script of a layout, in its folder.
const MAIN: &str = "layout.rn";

/// What a layout may use at most, so that one that never ends does not take the app with it.
#[derive(Clone, Copy)]
struct Limits {
    /// For drawing. A script that does not draw is stopped by its steps.
    time: Duration,
    steps: usize,
    /// Bytes of the script's own.
    memory: usize,
    /// Bytes of all that is drawn, with fonts and pictures.
    drawn: usize,
}

const LIMITS: Limits = Limits {
    time: Duration::from_secs(30),
    steps: 1_000_000_000,
    memory: 256 << 20,
    drawn: 128 << 20,
};

/// What a picture in the data begins with, before its bytes in Base64.
const GIVEN_JPEG: &str = "data:image/jpeg;base64,";
const GIVEN_MASK: &str = " data:image/png;base64,";

/// The smallest and largest page that every viewer shows, in points.
const PAGE: std::ops::RangeInclusive<f32> = 3.0..=14_400.0;

/// The words of a layout in the language of the sheet; the same ones, if it has none for them.
pub type Translate = fn(&str) -> String;

#[derive(Any)]
#[rune(item = ::draw)]
struct Pen {
    #[rune(skip)]
    canvas: Rc<RefCell<Canvas>>,
    #[rune(skip)]
    folder: PathBuf,
    #[rune(skip)]
    limits: Limits,
    #[rune(skip)]
    translate: Translate,
    #[rune(skip)]
    until: Instant,
    /// Whether a function of the script draws within another drawing. Rune itself limits how many
    /// are within each other, before the stack of the app is full.
    #[rune(skip)]
    within: Cell<bool>,
}

impl Pen {
    fn canvas(&self) -> Read<RefMut<'_, Canvas>> {
        if Instant::now() > self.until {
            let limit = self.limits.time.as_secs_f32();
            return Err(format!("the layout takes longer than {limit} seconds"));
        }
        let canvas = self.canvas.borrow_mut();
        match canvas.weight() > self.limits.drawn {
            true => Err("the layout draws too much".into()),
            false => Ok(canvas),
        }
    }

    /// The canvas with a page to draw on.
    fn on(&self) -> Read<RefMut<'_, Canvas>> {
        let canvas = self.canvas()?;
        match canvas.pages.is_empty() {
            true => Err("there is no page yet".into()),
            false => Ok(canvas),
        }
    }

    fn page(&self, width: &Value, height: &Value) -> Read<()> {
        let size = (number(width)?, number(height)?);
        if !PAGE.contains(&size.0) || !PAGE.contains(&size.1) {
            return Err(format!("a page of {} x {} points", size.0, size.1));
        }
        if self.within.get() {
            return Err("a page can't begin within another drawing".into());
        }
        self.canvas()?.add_page(size);
        Ok(())
    }

    /// Between two halves of a drawing command, what the function of a script draws.
    fn within<T>(
        &self,
        begin: impl FnOnce(&mut Canvas) -> Read<T>,
        draw: Function,
        end: impl FnOnce(&mut Canvas, T),
    ) -> Result<(), VmError> {
        let begun = self.on().and_then(|mut c| begin(&mut c));
        let kept = begun.map_err(VmError::panic)?;
        let outer = self.within.replace(true);
        let result = draw.call::<Value>(());
        self.within.set(outer);
        end(&mut self.canvas.borrow_mut(), kept);
        result.map(drop)
    }

    fn placed(&self, matrix: Read<Matrix>, draw: Function) -> Result<(), VmError> {
        self.within(|c| Ok(c.place(matrix?)), draw, Canvas::unplace)
    }

    /// A picture of the layout, or one of the data: a JPEG as a data URL, and after a space perhaps
    /// a PNG with what shows of it.
    fn read_picture(&self, file: &str) -> Read<(Vec<u8>, Option<Vec<u8>>)> {
        let Some(given) = file.strip_prefix(GIVEN_JPEG) else {
            return Ok((self.read(file)?, None));
        };
        let decode = |data| BASE64_STANDARD.decode(data).map_err(|e| e.to_string());
        match given.split_once(GIVEN_MASK) {
            Some((jpeg, mask)) => Ok((decode(jpeg)?, Some(decode(mask)?))),
            None => Ok((decode(given)?, None)),
        }
    }

    /// A file of the layout: no script reads anything else.
    fn read(&self, file: &str) -> Read<Vec<u8>> {
        let mut parts = Path::new(file).components();
        if !parts.all(|part| matches!(part, Component::Normal(_))) {
            return Err(format!("{file:?} is not in the folder of the layout"));
        }
        let path = self.folder.join(file);
        let read = || {
            // Not read at all, instead of too late.
            if std::fs::metadata(&path)?.len() > self.limits.drawn as u64 {
                return Err(std::io::ErrorKind::FileTooLarge.into());
            }
            std::fs::read(&path)
        };
        read().map_err(|error| format!("{file}: {error}"))
    }
}

/// Always the same numbers for the same name, for drawings that differ by character.
#[derive(Any)]
#[rune(item = ::draw)]
struct Chance(#[rune(skip)] Cell<u64>);

impl Chance {
    fn of(name: &str) -> Self {
        let hash = name.bytes().fold(0xcbf29ce484222325, |hash: u64, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
        Chance(Cell::new(hash | 1))
    }

    /// Below 1.
    fn next(&self) -> f64 {
        let mut state = self.0.get();
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        self.0.set(state);
        (state >> 40) as f64 / (1u64 << 24) as f64
    }
}

/// Stops the script where it asked for what can't be done.
fn tell<T>(run: impl FnOnce() -> Read<T>) -> Result<T, VmError> {
    run().map_err(VmError::panic)
}

fn module() -> Result<Module, ContextError> {
    let mut m = Module::with_crate("draw")?;
    m.ty::<Pen>()?;
    m.ty::<Chance>()?;
    m.function("rgb", |hex: i64| {
        let [r, g, b] = rgb(hex as u32).map(f64::from);
        (r, g, b)
    })
    .build()?;
    m.function("chance", Chance::of).build()?;
    m.associated_function("draw", Chance::next)?;
    pages(&mut m)?;
    shapes(&mut m)?;
    groups(&mut m)?;
    texts(&mut m)?;
    Ok(m)
}

/// Pages of any size, and what leads to them.
fn pages(m: &mut Module) -> Result<(), ContextError> {
    m.associated_function("page", |c: &Pen, width: Value, height: Value| {
        tell(|| c.page(&width, &height))
    })?;
    m.associated_function("page_number", |c: &Pen| {
        tell(|| Ok(c.canvas()?.pages.len() as i64))
    })?;
    m.associated_function("bookmark", |c: &Pen, title: &str| {
        tell(|| {
            c.on()?.bookmark(words(title)?);
            Ok(())
        })
    })?;
    Ok(())
}

fn shapes(m: &mut Module) -> Result<(), ContextError> {
    for (name, close) in [("polygon", true), ("path", false)] {
        m.associated_function(name, move |c: &Pen, outline: Value, with: Value| {
            tell(|| {
                c.on()?.shape(&steps(&outline)?, paint(&with)?, close);
                Ok(())
            })
        })?;
    }
    m.associated_function(
        "sheen",
        |c: &Pen, outline: Value, from: Value, to: Value, colors: Value| {
            tell(|| {
                let sheen = Sheen {
                    from: point(&from)?,
                    to: point(&to)?,
                    colors: stops(&colors)?,
                };
                c.on()?.sheen(&steps(&outline)?, sheen);
                Ok(())
            })
        },
    )?;
    m.associated_function(
        "glow",
        |c: &Pen, center: Value, radius: Value, inner: Value, outer: Value| {
            tell(|| {
                let glow = Glow {
                    center: point(&center)?,
                    radius: amount(&radius)?,
                    inner: color(&inner)?,
                    outer: color(&outer)?,
                };
                c.on()?.glow(glow);
                Ok(())
            })
        },
    )?;
    // Width and height in pixels.
    m.associated_function("picture_size", |c: &Pen, file: &str| {
        tell(|| {
            let mut canvas = c.canvas()?;
            let picture = canvas.find_picture(file, || c.read_picture(file))?;
            let (wide, tall) = canvas.pictures[picture].size;
            Ok((f64::from(wide), f64::from(tall)))
        })
    })?;
    m.associated_function("picture", |c: &Pen, file: &str, at: Value, size: Value| {
        tell(|| {
            let mut canvas = c.on()?;
            let picture = canvas.find_picture(file, || c.read_picture(file))?;
            canvas.picture(picture, point(&at)?, extent(&size)?);
            Ok(())
        })
    })?;
    Ok(())
}

/// What holds for all that a function draws.
fn groups(m: &mut Module) -> Result<(), ContextError> {
    m.associated_function("moved", |c: &Pen, x: Value, y: Value, draw: Function| {
        let matrix = || Ok([1.0, 0.0, 0.0, 1.0, number(&x)?, number(&y)?]);
        c.placed(matrix(), draw)
    })?;
    // Clockwise, as y goes down.
    m.associated_function("turned", |c: &Pen, angle: Value, draw: Function| {
        let turned = number(&angle).map(f32::sin_cos);
        c.placed(
            turned.map(|(sin, cos)| [cos, sin, -sin, cos, 0.0, 0.0]),
            draw,
        )
    })?;
    // Mirrored, where it is less than nothing.
    m.associated_function("scaled", |c: &Pen, x: Value, y: Value, draw: Function| {
        let matrix = || Ok([number(&x)?, 0.0, 0.0, number(&y)?, 0.0, 0.0]);
        c.placed(matrix(), draw)
    })?;
    m.associated_function("faded", |c: &Pen, percent: Value, draw: Function| {
        c.within(|c| Ok(c.fade(number(&percent)?)), draw, Canvas::unfade)
    })?;
    m.associated_function("clipped", |c: &Pen, outline: Value, draw: Function| {
        let clip = |c: &mut Canvas| {
            c.clip(&steps(&outline)?);
            Ok(())
        };
        c.within(clip, draw, |c, ()| c.end())
    })?;
    // As light on what is there: black changes nothing.
    m.associated_function("lighting", |c: &Pen, draw: Function| {
        let light = |c: &mut Canvas| {
            c.light();
            Ok(())
        };
        c.within(light, draw, |c, ()| c.end())
    })?;
    m.associated_function(
        "fading",
        |c: &Pen, center: Value, between: Value, draw: Function| {
            faded_out(c, &center, &between, Ok(Veil::default()), draw)
        },
    )?;
    // The same, and weaker in the shapes of a veil.
    m.associated_function(
        "veiled",
        |c: &Pen, center: Value, between: Value, with: Value, draw: Function| {
            faded_out(c, &center, &between, veil(&with), draw)
        },
    )?;
    // On the layer that a viewer can hide.
    m.associated_function("art", |c: &Pen, draw: Function| {
        c.within(
            |c| {
                c.begin_art();
                Ok(())
            },
            draw,
            |c, ()| c.end_art(),
        )
    })?;
    // Where the drawing is now, to draw beneath what follows.
    m.associated_function("mark", |c: &Pen| tell(|| Ok(c.on()?.mark() as i64)))?;
    m.associated_function("beneath", |c: &Pen, mark: i64, draw: Function| {
        let lift = |c: &mut Canvas| match usize::try_from(mark) {
            Ok(mark) if mark <= c.mark() => Ok(c.lift(mark)),
            _ => Err("this mark is not on this page".into()),
        };
        c.within(lift, draw, Canvas::lower)
    })?;
    Ok(())
}

fn faded_out(
    c: &Pen,
    center: &Value,
    between: &Value,
    veil: Read<Veil>,
    draw: Function,
) -> Result<(), VmError> {
    let begin = |c: &mut Canvas| {
        let size = c.pages.last().map_or((0.0, 0.0), |page| page.size);
        c.mask(Mask {
            center: point(center)?,
            radii: radii(between)?,
            veil: veil?,
            size,
        });
        Ok(())
    };
    c.within(begin, draw, |c, ()| c.end())
}

fn texts(m: &mut Module) -> Result<(), ContextError> {
    m.associated_function("tr", |c: &Pen, english: &str| (c.translate)(english))?;
    m.associated_function("font", |c: &Pen, name: &str, file: &str| {
        tell(|| c.canvas()?.add_font(name, c.read(file)?))
    })?;
    // Whether a font has all the letters of a text.
    m.associated_function("has", |c: &Pen, name: &str, text: &str| {
        tell(|| {
            let c = c.canvas()?;
            Ok(c.has(font(&c, name)?, words(text)?))
        })
    })?;
    m.associated_function("measure", |c: &Pen, text: &str, with: Value| {
        tell(|| {
            let mut c = c.canvas()?;
            let style = style(&c, &with)?;
            Ok(f64::from(c.measure(words(text)?, style)))
        })
    })?;
    // The size alone: a style of the script would be changed with its copy.
    m.associated_function("fit", |c: &Pen, text: &str, with: Value, width: Value| {
        tell(|| {
            let mut c = c.canvas()?;
            let style = style(&c, &with)?;
            Ok(f64::from(c.fit(words(text)?, style, number(&width)?)))
        })
    })?;
    m.associated_function("wrap", |c: &Pen, text: &str, with: Value, width: Value| {
        tell(|| {
            let mut c = c.canvas()?;
            let style = style(&c, &with)?;
            Ok(c.wrap(words(text)?, style, number(&width)?))
        })
    })?;
    // Returns how wide it is.
    m.associated_function(
        "text",
        |c: &Pen, x: Value, y: Value, text: &str, with: Value| {
            tell(|| {
                let mut c = c.on()?;
                let (at, style) = ((number(&x)?, number(&y)?), style(&c, &with)?);
                c.text(at, words(text)?, style);
                Ok(f64::from(c.measure(text, style)))
            })
        },
    )?;
    m.associated_function(
        "tick",
        |c: &Pen, name: &str, at: Value, line: Value, mark: Value| {
            tell(|| {
                let mut c = c.on()?;
                let (since, colors) = (c.mark(), (color(&line)?, color(&mark)?));
                c.tick(words(name)?, corners(&at)?, colors, since);
                Ok(())
            })
        },
    )?;
    // The same, with a drawing that shows on the box once it is ticked.
    m.associated_function(
        "tick_under",
        |c: &Pen, name: &str, at: Value, tints: Value, draw: Function| {
            let begin = |c: &mut Canvas| {
                let colors = line_and_mark(&tints)?;
                Ok((words(name)?, corners(&at)?, colors, c.mark()))
            };
            c.within(begin, draw, |c, (name, at, colors, since)| {
                c.tick(name, at, colors, since);
            })
        },
    )?;
    // A box to type in, at (x, y, width, height): nothing of it shows, and the text is as large as fits.
    m.associated_function(
        "input",
        |c: &Pen, name: &str, at: Value, with: Value, centered: bool| {
            tell(|| {
                let mut c = c.on()?;
                let (at, size) = place(&at)?;
                let style = style(&c, &with)?;
                c.input(words(name)?, at, size, style, centered);
                Ok(())
            })
        },
    )?;
    Ok(())
}

/// The PDF of a layout: its function `draw` gets the canvas and what is given, by the names of its
/// fields. In grey there are no colors, whatever the layout draws. An error says where it is in the
/// script.
pub fn draw(
    layout: &Path,
    given: &impl Serialize,
    translate: Translate,
    title: &str,
    grey: bool,
) -> Read<Vec<u8>> {
    drawn(layout, given, translate, grey, LIMITS)?.finish(title)
}

fn drawn(
    layout: &Path,
    given: &impl Serialize,
    translate: Translate,
    grey: bool,
    limits: Limits,
) -> Read<Canvas> {
    let told = |error: &dyn std::fmt::Display| error.to_string();
    let mut context = Context::with_default_modules().map_err(|e| told(&e))?;
    let own = module().and_then(|module| context.install(module));
    own.map_err(|e| told(&e))?;
    let main = layout.join(MAIN);
    let source = Source::from_path(&main).map_err(|e| format!("{}: {e}", main.display()))?;
    let mut sources = Sources::new();
    sources.insert(source).map_err(|e| told(&e))?;
    // Its warnings call every tuple pattern one that might panic.
    let mut found = Diagnostics::without_warnings();
    let built = rune::prepare(&mut sources)
        .with_context(&context)
        .with_diagnostics(&mut found)
        .build();
    let Ok(unit) = built else {
        let mut words = Buffer::no_color();
        found.emit(&mut words, &sources).map_err(|e| told(&e))?;
        return Err(String::from_utf8_lossy(words.as_slice()).into_owned());
    };
    let runtime = context.runtime().map_err(|e| told(&e))?;
    let runtime = Arc::try_new(runtime).map_err(|e| told(&e))?;
    let unit = Arc::try_new(unit).map_err(|e| told(&e))?;
    let given = serde_json::to_value(given).map_err(|e| told(&e))?;
    let given: Value = serde_json::from_value(given).map_err(|e| told(&e))?;

    let canvas = Rc::new(RefCell::new(Canvas::new(grey)));
    let pen = Pen {
        canvas: canvas.clone(),
        folder: layout.into(),
        limits,
        translate,
        until: Instant::now() + limits.time,
        within: Cell::new(false),
    };
    let mut vm = Vm::new(runtime, unit);
    let run = budget::with(limits.steps, || vm.call(["draw"], (pen, given)));
    let result = rune::alloc::limit::with(limits.memory, || run.call()).call();
    if let Err(error) = result {
        let mut words = Buffer::no_color();
        error.emit(&mut words, &sources).map_err(|e| told(&e))?;
        return Err(String::from_utf8_lossy(words.as_slice()).into_owned());
    }
    // A script may have kept the pen.
    Ok(canvas.replace(Canvas::new(grey)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
    use lopdf::Document;
    use serde_json::json;

    /// A folder with a layout, gone at the end.
    struct Folder(PathBuf);

    impl Folder {
        fn new(name: &str, script: &str) -> Self {
            let folder = format!("persona-print-{}-{name}", std::process::id());
            let folder = Folder(std::env::temp_dir().join(folder));
            std::fs::create_dir_all(&folder.0).unwrap();
            folder.with(MAIN, script.as_bytes());
            let font = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../data/play-sheet/fonts/DINish-Regular.ttf"
            );
            folder.with("font.ttf", &std::fs::read(font).unwrap());
            folder
        }

        fn with(&self, file: &str, data: &[u8]) {
            std::fs::write(self.0.join(file), data).unwrap();
        }

        fn draw(&self, grey: bool) -> Document {
            let pdf = draw(&self.0, &json!({ "name": "Zoë" }), german, "Zoë", grey);
            Document::load_mem(&pdf.unwrap_or_else(|error| panic!("{error}"))).unwrap()
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).ok();
        }
    }

    fn german(english: &str) -> String {
        english.replace("Skills", "Fertigkeiten")
    }

    fn body(name: &str, body: &str) -> Folder {
        Folder::new(name, &format!("pub fn draw(c, given) {{ {body} }}"))
    }

    const ALL: &str = r#"
        mod part;
        pub fn draw(c, given) {
            c.font("plain", "font.ttf");
            let style = #{ font: "plain", size: 12, color: 0xb3161b, tracking: 0.5, slant: 0.2 };
            c.page(595, 842.0);
            c.bookmark("Übersicht");
            assert!(c.tr("Skills") == "Fertigkeiten");
            let wide = c.text(20, 40, given.name, style);
            assert!(wide == c.measure(given.name, style));
            assert!(c.fit(given.name, style, wide / 2.0) < 7.0);
            assert!(c.wrap("one two three", style, 40).len() == 3);
            assert!(c.has("plain", "ä") && !c.has("plain", "龍"));
            let square = [(0, 0), (10, 0), (10, 10), (0, 10)];
            let mark = c.mark();
            part::shapes(c, square);
            c.beneath(mark, || c.polygon(square, #{ fill: ::draw::rgb(0x00ff00) }));
            c.veiled((50, 50), (10, 90), #{ shapes: [[square, square]], rest: 0.1 }, || {
                c.lighting(|| c.glow((50, 50), 40, 0xffffff, (0.5, 0, 0)));
            });
            c.moved(100, 100, || c.turned(0.5, || c.scaled(-2, 2, || {
                c.tick("box", square, 0, 0xff0000);
                c.tick_under("box", square, (0, 0xff0000), || c.faded(50, || c.text(1, 9, "1", style)));
                c.input("box", (0, 0, 10, 5), #{ font: "plain", color: 0xff0000 }, true);
            })));
            c.page(792, 612);
            assert!(c.page_number() == 2);
            let (wide, tall) = c.picture_size("clear.png");
            c.clipped(square, || c.picture("clear.png", (0, 0), (wide * 5.0, tall * 5.0)));
            c.picture("photo.jpg", (20, 20), (30, 30));
        }
    "#;

    const PART: &str = "
        pub fn shapes(c, square) {
            let chance = ::draw::chance(\"a\");
            assert!(chance.draw() < 1.0);
            c.art(|| c.path([(0, 0), (1, 2, 3, 4, 5, 6)], #{ stroke: 0x0000ff, width: 2, dash: (3, 1) }));
            c.sheen(square, (0, 0), (10, 0), [(0, 0xff0000), (0.4, 0x00ff00), (1, 0x0000ff)]);
            c.fading((5, 5), (1, 9), || c.polygon(square, #{ fill: 0xff0000, stroke: 0 }));
        }
    ";

    fn everything(name: &str) -> Folder {
        let folder = Folder::new(name, ALL);
        folder.with("part.rn", PART.as_bytes());
        let clear = RgbaImage::from_fn(4, 2, |x, _| Rgba([255, 0, 0, x as u8 * 60]));
        let clear = DynamicImage::from(clear);
        let photo = DynamicImage::from(clear.to_rgb8());
        clear.save(folder.0.join("clear.png")).unwrap();
        let photo_file = folder.0.join("photo.jpg");
        photo
            .save_with_format(photo_file, ImageFormat::Jpeg)
            .unwrap();
        folder
    }

    /// The drawing commands of a page.
    fn commands(pdf: &Document, page: u32) -> String {
        let content = pdf.get_page_content(pdf.get_pages()[&page]);
        String::from_utf8(content).unwrap()
    }

    #[test]
    fn all_there_is_can_be_drawn() {
        let pdf = everything("all").draw(false);
        assert_eq!(pdf.get_pages().len(), 2);
        let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
        let texts = streams.filter_map(|s| s.decompressed_content().ok());
        let texts = texts.filter_map(|text| String::from_utf8(text).ok());
        // To search and copy it: "ë".
        assert!(
            texts
                .into_iter()
                .any(|t| t.contains("beginbfchar") && t.contains("<00eb>"))
        );
        for page in [1, 2] {
            let commands = commands(&pdf, page);
            let count = |what: &str| commands.split_whitespace().filter(|c| *c == what).count();
            assert_eq!(count("q"), count("Q"), "{commands}");
            assert_eq!(count("BDC"), count("EMC"));
        }
        // What was drawn beneath comes first.
        let first = commands(&pdf, 1);
        assert!(first.find("0.000 1.000 0.000 rg").unwrap() < first.find("/Art").unwrap());
        let named = |key: &[u8], name: &str| {
            let objects = pdf.objects.values().filter_map(|o| o.as_dict().ok());
            let texts = objects.filter_map(|d| d.get(key).ok());
            let texts = texts.filter_map(|text| lopdf::decode_text_string(text).ok());
            texts.filter(|text| text == name).count()
        };
        let lit = first.split_once("/L gs").unwrap().1;
        assert!(lit.trim_start().starts_with("/G0 sh"), "{lit}");
        // Boxes of the same name are ticked one by one.
        assert_eq!((named(b"T", "box"), named(b"T", "box 2")), (1, 1));
        // One to type in too, with a font that has more letters than the sheet uses.
        assert_eq!(named(b"T", "box 3"), 1);
        let dicts = || pdf.objects.values().filter_map(|o| o.as_dict().ok());
        let is = |d: &lopdf::Dictionary, key: &[u8], name: &[u8]| {
            d.get(key)
                .and_then(|v| v.as_name())
                .is_ok_and(|v| v == name)
        };
        let input = dicts().find(|d| is(d, b"FT", b"Tx")).unwrap();
        let look = input.get(b"DA").and_then(|look| look.as_str()).unwrap();
        assert_eq!(look, b"/T0 0 Tf 1.000 0.000 0.000 rg");
        let font = dicts().find(|d| is(d, b"Encoding", b"WinAnsiEncoding"));
        let widths = font.unwrap().get(b"Widths").and_then(|w| w.as_array());
        let widths = widths.unwrap();
        assert_eq!(widths.len(), 224);
        // "€" and "ü".
        assert!(
            [0x80, 0xfc]
                .iter()
                .all(|code| widths[code - 32].as_float().unwrap() > 0.0)
        );
        // What a sheet switches off in the reader it puts back.
        let code = |script: &lopdf::Object| {
            let code = script.as_dict().and_then(|script| script.get(b"JS"));
            String::from_utf8(code.and_then(|code| code.as_str()).unwrap().into()).unwrap()
        };
        let catalog = pdf.catalog().unwrap();
        let opened = code(catalog.get(b"OpenAction").unwrap());
        let closing = catalog.get(b"AA").and_then(|on| on.as_dict()?.get(b"WC"));
        assert!(opened.contains("app.runtimeHighlight = false;"));
        assert!(opened.contains("var restoreHighlight = "));
        assert_eq!(code(closing.unwrap()), "restoreHighlight();");
        // Acrobat's own drawing of a box is a square in the color of the mark.
        let boxes = pdf.objects.values().filter_map(|o| o.as_dict().ok());
        let boxes: Vec<_> = boxes.filter(|d| d.has(b"MK")).collect();
        assert_eq!(boxes.len(), 2);
        for one in boxes {
            let sign = one.get(b"MK").and_then(|mk| mk.as_dict()?.get(b"CA"));
            assert_eq!(sign.and_then(|sign| sign.as_str()).unwrap(), b"n");
            let look = one.get(b"DA").and_then(|look| look.as_str()).unwrap();
            assert_eq!(look, b"/ZaDb 0 Tf 1.000 0.000 0.000 rg");
        }
        // Only the drawing on a ticked box needs the fonts and all else of the page.
        let forms = pdf.objects.values().filter_map(|o| o.as_stream().ok());
        let forms = forms.filter(|s| {
            s.dict
                .get(b"Resources")
                .is_ok_and(|r| r.as_reference().is_ok())
        });
        assert_eq!(forms.count(), 1);
        assert_eq!(named(b"Title", "Übersicht"), 1);
        // The picture, what shows of it, and the photo.
        let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
        let images = streams.filter(|s| s.dict.has_type(b"XObject") && s.dict.has(b"Width"));
        assert_eq!(images.count(), 3);
    }

    #[test]
    fn a_picture_can_be_in_the_data() {
        let photo = DynamicImage::new_rgb8(4, 5);
        let file = |format| {
            let mut file = std::io::Cursor::new(Vec::new());
            photo.write_to(&mut file, format).unwrap();
            BASE64_STANDARD.encode(file.into_inner())
        };
        let plain = GIVEN_JPEG.to_owned() + &file(ImageFormat::Jpeg);
        let masked = format!("{plain}{GIVEN_MASK}{}", file(ImageFormat::Png));
        for (url, masks) in [(plain, 0), (masked, 1)] {
            let script = format!(
                "c.page(9, 9); assert!(c.picture_size(\"{url}\") == (4.0, 5.0)); \
                 c.picture(\"{url}\", (0, 0), (4, 5));"
            );
            let pdf = body("given", &script).draw(false);
            let streams = pdf.objects.values().filter_map(|o| o.as_stream().ok());
            assert_eq!(streams.filter(|s| s.dict.has(b"SMask")).count(), masks);
        }
    }

    /// On an e-reader a color could be too weak to read.
    #[test]
    fn grey_leaves_no_color() {
        let pdf = everything("grey").draw(true);
        for page in [1, 2] {
            for line in commands(&pdf, page).lines() {
                let words: Vec<_> = line.split(' ').collect();
                for (i, _) in words
                    .iter()
                    .enumerate()
                    .filter(|(_, w)| matches!(**w, "rg" | "RG"))
                {
                    assert!(
                        words[i - 3] == words[i - 2] && words[i - 2] == words[i - 1],
                        "{line}"
                    );
                }
            }
        }
        for object in pdf.objects.values() {
            let Ok(stream) = object.as_stream() else {
                continue;
            };
            if stream.dict.has(b"Width") {
                let colors = stream.dict.get(b"ColorSpace").unwrap();
                assert_eq!(colors.as_name().unwrap(), b"DeviceGray");
            }
        }
    }

    #[test]
    fn what_can_not_be_drawn_is_told() {
        let page = |rest: &str| format!("c.page(99, 99); {rest}");
        let square = "[(0, 0), (1, 0), (1, 1), (0, 1)]";
        let style = "#{ font: \"f\", size: 0 }";
        for (script, words) in [
            ("".into(), "no page"),
            (
                "c.text(1, 1, \"a\", #{ font: \"none\" })".into(),
                "no page yet",
            ),
            ("c.bookmark(\"a\")".into(), "no page yet"),
            ("c.page(0, 99)".into(), "a page of 0 x 99 points"),
            (
                page("c.text(1, 1, \"a\", #{ font: \"none\" })"),
                "no font \"none\"",
            ),
            (page("c.text(1, 1, \"a\", #{})"), "a text needs a font"),
            (
                page(&format!(
                    "c.font(\"f\", \"font.ttf\"); c.text(1, 1, \"a\", {style})"
                )),
                "size 0",
            ),
            (
                "c.font(\"f\", \"font.ttf\"); c.font(\"f\", \"font.ttf\")".into(),
                "already is a font",
            ),
            ("c.font(\"f\", \"layout.rn\")".into(), "no TrueType font"),
            (
                "c.font(\"f\", \"../secret.ttf\")".into(),
                "not in the folder",
            ),
            (
                "c.font(\"f\", \"C:/Windows/Fonts/arial.ttf\")".into(),
                "not in the folder",
            ),
            (
                "c.font(\"f\", \"/etc/secret.ttf\")".into(),
                "not in the folder",
            ),
            ("c.picture_size(\"font.ttf\")".into(), "font.ttf: "),
            ("c.picture_size(\"none.png\")".into(), "none.png: "),
            (
                format!("c.picture_size(\"{GIVEN_JPEG}AAAA\")"),
                "data:image/jpeg: ",
            ),
            (
                page("c.polygon([(1, 2, 3)], #{ fill: 0 })"),
                "a point has two numbers",
            ),
            (
                page("c.polygon([(1, 2, 3, 4, 5, 6)], #{ fill: 0 })"),
                "begins with a point",
            ),
            (page("c.polygon([], #{ fill: 0 })"), "without points"),
            (page("c.polygon([(1, 2)], #{})"), "a fill or a stroke"),
            (
                page("c.polygon([(1, \"a\")], #{ fill: 0 })"),
                "a number is needed here",
            ),
            (
                page("c.path([(0.0 / 0.0, 1)], #{ stroke: 0 })"),
                "no number to draw with",
            ),
            (
                page("c.path([(1e300, 1)], #{ stroke: 0 })"),
                "no number to draw with",
            ),
            (
                page(&format!("c.sheen({square}, (0, 0), (1, 1), [(0, 0)])")),
                "two or more colors",
            ),
            (page("c.tick(\"a\", [(0, 0)], 0, 0)"), "4 corners, not 1"),
            (
                page("c.input(\"a\", (0, 0), #{ font: \"f\" }, true)"),
                "(x, y, width, height)",
            ),
            (
                page("c.moved(1, 1, || c.page(99, 99))"),
                "within another drawing",
            ),
            (page("c.beneath(9999, || ())"), "not on this page"),
            ("nothing()".into(), "layout.rn:1"),
            ("let a = ;".into(), "layout.rn:1"),
        ] {
            let folder = body("told", &script);
            let error = draw(&folder.0, &json!({}), german, "", false).expect_err(&script);
            assert!(error.contains(words), "{script}: {error}");
        }
    }

    #[test]
    fn a_layout_is_stopped_instead_of_the_app() {
        let limits = Limits {
            time: Duration::from_millis(300),
            steps: 5_000_000,
            memory: 8 << 20,
            drawn: 1 << 20,
        };
        let patient = Limits {
            time: LIMITS.time,
            steps: LIMITS.steps,
            ..limits
        };
        let font = "c.font(\"f\", \"font.ttf\"); let n = 0; loop { n += 1; c.measure(`${n}`, #{ font: \"f\" }); }";
        let sheen =
            "c.page(9, 9); let all = [(0, 0), (1, 0)]; for i in 0..20000 { all.push((1, 0)); }
            loop { c.sheen([(0, 0)], (0, 0), (1, 1), all); }";
        let deep = "fn deep(c) { c.moved(1, 1, || deep(c)); } c.page(99, 99); deep(c)";
        for (script, limits, words) in [
            ("loop {}", limits, "exhausted the budget"),
            (
                "loop { c.page_number(); }",
                Limits {
                    steps: usize::MAX,
                    ..limits
                },
                "longer than 0.3 seconds",
            ),
            (
                "let a = []; loop { a.push(\"some more memory\".to_string()); }",
                patient,
                "memory",
            ),
            ("loop { c.page(99, 99); }", patient, "draws too much"),
            (
                "c.page(99, 99); loop { c.bookmark(\"some more memory\"); }",
                patient,
                "draws too much",
            ),
            (font, patient, "draws too much"),
            (sheen, patient, "draws too much"),
            (deep, patient, "nested too deeply"),
        ] {
            let folder = body("stopped", script);
            let error = drawn(&folder.0, &json!({}), german, false, limits).err();
            let error = error.unwrap_or_else(|| panic!("{script}"));
            assert!(error.to_lowercase().contains(words), "{script}: {error}");
        }
    }
}
