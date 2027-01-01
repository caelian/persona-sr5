use super::*;
use crate::tests::{focus_on, press, window_with};
use gpui::TestAppContext;

#[gpui::test]
fn profiles_are_made_and_deleted(cx: &mut TestAppContext) {
    let folder = std::env::temp_dir().join(format!("persona-profiles-{}", std::process::id()));
    let path = folder.join("settings.toml");
    let saved = || {
        let settings: Settings = read_settings(Some(&path)).unwrap().unwrap();
        settings.profiles
    };
    let (rules, human) = rules_and_human();
    let mut cx = window_with(rules, human, Tab::Rules, cx);
    cx.update(|_, cx| cx.set_global(SettingsFile(Some(path.clone()))));

    cx.dispatch_action(RuleProfiles);
    focus_on("New profile…", &mut cx);
    press(&mut cx);
    cx.simulate_input("Street");
    focus_on("Create", &mut cx);
    press(&mut cx);
    assert_eq!(saved().list.len(), 1);
    assert!(saved().get("Street").is_some());

    focus_on("New characters start with this profile", &mut cx);
    press(&mut cx);
    assert_eq!(saved().new_characters.as_deref(), Some("Street"));

    focus_on("Delete…", &mut cx);
    press(&mut cx);
    focus_on("Delete", &mut cx);
    press(&mut cx);
    assert_eq!(saved(), Profiles::default());
    std::fs::remove_dir_all(&folder).unwrap();
}
