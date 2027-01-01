//! Opening and saving through the window.

use super::*;

/// Renames the character in the window, as an unsaved change.
fn rename(name: &str, cx: &mut VisualTestContext) {
    with_persona(cx, |this| {
        this.character.as_mut().unwrap().name = name.into()
    });
}

fn name_in(path: &Path) -> String {
    read_character(path.into(), None).unwrap().1.name
}

#[gpui::test]
fn a_character_is_saved_and_opened(cx: &mut TestAppContext) {
    let folder = std::env::temp_dir().join(format!("persona-window-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("a.psr5");
    let (rules, human) = rules_and_human();
    let mut window = window_with(rules, human, Tab::Overview, cx);

    // The first save asks where to, and adds the ending.
    window.dispatch_action(Save);
    assert!(window.did_prompt_for_new_path());
    window.simulate_new_path_selection(|_| Some(folder.join("a")));
    window.run_until_parked();
    assert_eq!(name_in(&path), "A");
    assert!(!with_persona(&mut window, |this| this.unsaved()));

    // The next one doesn't.
    rename("B", &mut window);
    window.dispatch_action(Save);
    assert!(!window.did_prompt_for_new_path());
    assert_eq!(name_in(&path), "B");

    // What someone else wrote stays until the player replaces it.
    let other = std::fs::read_to_string(&path).unwrap().replace('B', "C");
    std::fs::write(&path, other).unwrap();
    rename("D", &mut window);
    window.dispatch_action(Save);
    assert_eq!(name_in(&path), "C");
    focus_on("Replace file", &mut window);
    press(&mut window);
    assert_eq!(name_in(&path), "D");

    // This window has a character, so the opened one gets its own.
    window.dispatch_action(Open);
    window.simulate_path_prompt_response(|_| Some(vec![path.clone()]));
    window.run_until_parked();
    assert_eq!(cx.windows().len(), 2);
    let mut opened = VisualTestContext::from_window(*cx.windows().last().unwrap(), cx);
    let (name, file) = with_persona(&mut opened, |this| {
        let name = this.character.as_ref().unwrap().name.clone();
        (name, this.file.as_ref().unwrap().path.clone())
    });
    assert_eq!((name.as_str(), file), ("D", path));
    std::fs::remove_dir_all(&folder).unwrap();
}
