//! Draws a PDF by a layout: a folder with a script in Rune, `layout.rn`, its modules, fonts and
//! pictures. The script gets a bare canvas and the data to show; nothing here knows what is drawn.

mod canvas;
mod font;
mod pdf;
mod picture;
mod script;
mod values;

pub use script::{Translate, draw};

/// What went wrong, in words for the user.
type Read<T> = Result<T, String>;
