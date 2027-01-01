//! Opens `.psr5` files with Persona once installed; the installer runs the app for this.

use std::path::Path;

use windows::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
use windows_registry::{CURRENT_USER, Key, Result};

const CLASSES: &str = r"Software\Classes";
const EXTENSION: &str = ".psr5";
const CLASS: &str = "PersonaSR5.Character";

pub fn add(exe: &Path) -> Result<()> {
    add_to(&CURRENT_USER.create(CLASSES)?, exe)?;
    tell_explorer();
    Ok(())
}

pub fn remove() -> Result<()> {
    remove_from(&CURRENT_USER.create(CLASSES)?)?;
    tell_explorer();
    Ok(())
}

fn add_to(classes: &Key, exe: &Path) -> Result<()> {
    let exe = exe.display();
    let class = classes.create(CLASS)?;
    class.set_string("", "Persona character")?;
    let icon = class.create("DefaultIcon")?;
    icon.set_string("", format!("{exe},0"))?;
    let command = class.create(r"shell\open\command")?;
    command.set_string("", format!("\"{exe}\" \"%1\""))?;
    classes.create(EXTENSION)?.set_string("", CLASS)
}

/// Leaves the extension alone if another program has taken it since.
fn remove_from(classes: &Key) -> Result<()> {
    let extension = classes.create(EXTENSION)?;
    if extension.get_string("").is_ok_and(|class| class == CLASS) {
        extension.remove_value("")?;
    }
    classes.remove_tree(CLASS)
}

fn tell_explorer() {
    // SAFETY: this event takes no items, so there are no pointers to keep valid.
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) }
}

#[cfg(test)]
mod tests;
