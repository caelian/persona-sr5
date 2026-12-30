//! What a script gives to the canvas, read and checked.

use crate::Read;
use crate::canvas::{Canvas, Paint, Point, Rgb, Step, Style, Veil, rgb};
use rune::Value;
use rune::runtime::{Object, Vec as List};

/// More at once is no text of a page, and would take too long.
const LETTERS: usize = 100_000;

fn kind(value: &Value) -> String {
    value.type_info().to_string()
}

/// The items of a list or tuple.
fn all<T>(value: &Value, what: &str, read: impl Fn(&Value) -> Read<T>) -> Read<Vec<T>> {
    if let Ok(tuple) = value.borrow_tuple_ref() {
        return tuple.iter().map(read).collect();
    }
    match value.borrow_ref::<List>() {
        Ok(list) => list.iter().map(read).collect(),
        Err(_) => Err(format!("{what} is needed here, not {}", kind(value))),
    }
}

fn field<T>(value: &Value, name: &str, read: impl Fn(&Value) -> Read<T>) -> Read<Option<T>> {
    let object = value.borrow_ref::<Object>();
    let object = object.map_err(|_| format!("an object is needed here, not {}", kind(value)))?;
    let found = object.get(name).map(read).transpose();
    found.map_err(|error| format!("{name}: {error}"))
}

pub fn number(value: &Value) -> Read<f32> {
    let whole = || value.as_integer::<i64>().map(|v| v as f64);
    let number = value.as_float().or_else(|_| whole());
    let number = number.map_err(|_| format!("a number is needed here, not {}", kind(value)))?;
    // Also what is only too large for the canvas.
    match number as f32 {
        number if number.is_finite() => Ok(number),
        _ => Err(format!("{number} is no number to draw with")),
    }
}

/// Zero or more.
pub fn amount(value: &Value) -> Read<f32> {
    match number(value)? {
        amount if amount >= 0.0 => Ok(amount),
        amount => Err(format!("{amount} is less than zero")),
    }
}

pub fn words(text: &str) -> Read<&str> {
    match text.len() {
        0..=LETTERS => Ok(text),
        _ => Err("this text is too long".into()),
    }
}

fn pair(value: &Value, what: &str, read: impl Fn(&Value) -> Read<f32>) -> Read<(f32, f32)> {
    match all(value, what, read)?[..] {
        [a, b] => Ok((a, b)),
        ref other => Err(format!("{what} has two numbers, not {}", other.len())),
    }
}

pub fn point(value: &Value) -> Read<Point> {
    pair(value, "a point (x, y)", number)
}

/// The two radii between which a drawing fades.
pub fn radii(value: &Value) -> Read<(f32, f32)> {
    match pair(value, "a pair of radii", amount)? {
        (from, to) if from <= to => Ok((from, to)),
        _ => Err("the first radius is the smaller one".into()),
    }
}

/// Width and height.
pub fn extent(value: &Value) -> Read<(f32, f32)> {
    pair(value, "a size (width, height)", amount)
}

/// `#{ shapes, rest }`: lists of nested shapes, and the part that is left in the innermost.
pub fn veil(value: &Value) -> Read<Veil> {
    let lists = |value: &Value| {
        all(value, "a list of veils", |veil| {
            all(veil, "a list of shapes", |shape| {
                all(shape, "a list of points", point)
            })
        })
    };
    Ok(Veil {
        shapes: field(value, "shapes", lists)?.ok_or("a veil needs shapes")?,
        rest: field(value, "rest", number)?.unwrap_or(0.0).clamp(0.0, 1.0),
    })
}

/// An outline: points, and curves as six numbers, the two handles and the end.
pub fn steps(value: &Value) -> Read<Vec<Step>> {
    let steps = all(value, "an outline", |step| {
        match all(step, "a point or a curve", number)?[..] {
            [x, y] => Ok(Step::To((x, y))),
            [a, b, c, d, x, y] => Ok(Step::Curve((a, b), (c, d), (x, y))),
            ref other => Err(format!(
                "a point has two numbers and a curve six, not {}",
                other.len()
            )),
        }
    })?;
    match steps.first() {
        Some(Step::To(_)) => Ok(steps),
        Some(Step::Curve(..)) => Err("an outline begins with a point, not with a curve".into()),
        None => Err("an outline without points".into()),
    }
}

pub fn corners(value: &Value) -> Read<[Point; 4]> {
    let points = all(value, "a list of 4 corners", point)?;
    let count = points.len();
    let corners = points.try_into();
    corners.map_err(|_| format!("a box to tick has 4 corners, not {count}"))
}

/// Where the top left is, then the width and height.
pub fn place(value: &Value) -> Read<(Point, (f32, f32))> {
    let what = "a place (x, y, width, height)";
    match all(value, what, number)?[..] {
        [x, y, wide, tall] => Ok(((x, y), (wide, tall))),
        ref other => Err(format!("{what} has 4 numbers, not {}", other.len())),
    }
}

/// `0xrrggbb` or three parts of 1.
pub fn color(value: &Value) -> Read<Rgb> {
    if let Ok(hex) = value.as_integer::<i64>() {
        return Ok(rgb(hex as u32));
    }
    let parts = all(value, "a color", number)?;
    let count = parts.len();
    let parts: Rgb = parts
        .try_into()
        .map_err(|_| format!("a color has 3 parts, not {count}"))?;
    Ok(parts.map(|part| part.clamp(0.0, 1.0)))
}

/// The colors of a box to tick.
pub fn line_and_mark(value: &Value) -> Read<(Rgb, Rgb)> {
    match all(value, "a pair of colors", color)?[..] {
        [line, mark] => Ok((line, mark)),
        ref other => Err(format!("a box to tick has 2 colors, not {}", other.len())),
    }
}

/// `#{ fill, stroke, width, dash }`, with one of the first two.
pub fn paint(value: &Value) -> Read<Paint> {
    let width = field(value, "width", amount)?.unwrap_or(1.0);
    let dash = field(value, "dash", |dash| pair(dash, "a dash", amount))?;
    let paint = Paint {
        fill: field(value, "fill", color)?,
        stroke: field(value, "stroke", color)?.map(|color| (color, width)),
        // One of nothing at all would never end.
        dash: dash.filter(|(on, off)| on + off > 0.0),
    };
    match paint.fill.is_some() || paint.stroke.is_some() {
        true => Ok(paint),
        false => Err("a fill or a stroke is needed here".into()),
    }
}

/// The place of the font that is called so.
pub fn font(c: &Canvas, name: &str) -> Read<usize> {
    let font = c.font(name);
    font.ok_or_else(|| format!("there is no font {name:?}"))
}

/// `#{ font, size, color, tracking, slant }`, of which only the font is needed.
pub fn style(c: &Canvas, value: &Value) -> Read<Style> {
    let named = |name: &Value| match name.borrow_string_ref() {
        Ok(name) => font(c, &name),
        Err(_) => Err(format!("a name is needed here, not {}", kind(name))),
    };
    let or = |name: &str, other: f32| Ok::<_, String>(field(value, name, number)?.unwrap_or(other));
    let style = Style {
        font: field(value, "font", named)?.ok_or("a text needs a font")?,
        size: or("size", 10.0)?,
        color: field(value, "color", color)?.unwrap_or_default(),
        tracking: or("tracking", 0.0)?,
        slant: or("slant", 0.0)?,
    };
    match style.size > 0.0 {
        true => Ok(style),
        false => Err(format!("a text of size {}", style.size)),
    }
}

/// Two or more pairs of a part of the way and the color there, in their order.
pub fn stops(value: &Value) -> Read<Vec<(f32, Rgb)>> {
    let what = "a list of (part, color)";
    let stops = all(value, what, |stop| {
        let mut items = all(stop, "a pair (part, color)", |item| Ok(item.clone()))?;
        match (items.pop(), items.pop(), items.pop()) {
            (Some(tint), Some(at), None) => Ok((number(&at)?, color(&tint)?)),
            _ => Err("a pair (part, color) is needed here".into()),
        }
    })?;
    let within = stops.iter().all(|(at, _)| (0.0..=1.0).contains(at));
    match stops.len() > 1 && within && stops.is_sorted_by(|a, b| a.0 <= b.0) {
        true => Ok(stops),
        false => Err("a sheen needs two or more colors, from 0 to 1 of the way".into()),
    }
}
