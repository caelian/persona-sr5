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
    // A development build draws much slower, and its tests share the processor.
    time: Duration::from_secs(if cfg!(debug_assertions) { 300 } else { 30 }),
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
mod tests;
