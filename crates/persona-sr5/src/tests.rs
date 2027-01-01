use super::*;
use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

/// The shipped rules and a point-buy human, for the tabs' tests.
pub(crate) fn rules_and_human() -> (Rules, Character) {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let rules = Rules::load(data.as_ref()).unwrap();
    let c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"",
    )
    .unwrap();
    (rules, c)
}

/// The same with this gear, as "gear = [...]".
pub(crate) fn with_gear(gear: &str) -> (Rules, Character) {
    let (rules, mut character) = rules_and_human();
    #[derive(serde::Deserialize)]
    struct Bag {
        gear: Vec<GearPick>,
    }
    character.gear = toml::from_str::<Bag>(gear).unwrap().gear;
    (rules, character)
}

/// A window of the app with this character on this tab, with the usual settings. Changing a
/// setting in it would write the player's own file (`change_settings`).
pub(crate) fn window_with(
    rules: Rules,
    character: Character,
    tab: Tab,
    cx: &mut TestAppContext,
) -> VisualTestContext {
    cx.update(|cx| {
        gpui_component::init(cx);
        cx.set_global(Settings::default());
        apply_theme(cx);
        let rules: SharedRules = Ok(Arc::new(rules));
        cx.set_global(Agents::new(rules.clone()));
        open_window(cx, rules, Some((None, character)), Vec::new());
    });
    cx.run_until_parked();
    let mut cx = VisualTestContext::from_window(cx.windows()[0], cx);
    cx.update(|window, cx| {
        let view = Root::read(window, cx).view().clone();
        let view = view.downcast::<Persona>().unwrap();
        view.update(cx, |this, _| this.tab = tab);
    });
    // Without it nothing keeps the labels.
    cx.simulate_accessibility_activation();
    cx
}

/// Draws the window; what a screen reader would be told of it.
fn drawn(cx: &mut VisualTestContext) -> serde_json::Value {
    let tree = cx.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        window.debug_a11y_tree_json()
    });
    serde_json::from_str(&tree.unwrap()).unwrap()
}

/// The labels of the buttons, tabs and other controls in the window.
pub(crate) fn drawn_labels(cx: &mut VisualTestContext) -> Vec<String> {
    let tree = drawn(cx);
    let nodes = tree["nodes"].as_object().unwrap().values();
    nodes
        .filter_map(|node| node["aria"]["label"].as_str())
        .map(str::to_owned)
        .collect()
}

/// Presses Tab until the control with this label has the focus.
pub(crate) fn focus_on(label: &str, cx: &mut VisualTestContext) {
    for _ in 0..drawn_labels(cx).len() {
        cx.simulate_keystrokes("tab");
        let tree = drawn(cx);
        let focused = tree["gpui_focus"].as_str();
        if focused.is_some_and(|node| tree["nodes"][node]["aria"]["label"] == label) {
            return;
        }
    }
    panic!("Tab doesn't reach {label}");
}

/// Presses the control that has the focus.
pub(crate) fn press(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("enter");
    // The click comes with the release, which `simulate_keystrokes` leaves out.
    let keystroke = Keystroke::parse("enter").unwrap();
    cx.simulate_event(KeyUpEvent { keystroke });
}

#[test]
fn tabs_go_round() {
    let shown = [Tab::Overview, Tab::Creation, Tab::Contacts];
    assert_eq!(tab_beside(&shown, Tab::Overview, 1), Tab::Creation);
    assert_eq!(tab_beside(&shown, Tab::Contacts, 1), Tab::Overview);
    assert_eq!(tab_beside(&shown, Tab::Overview, -1), Tab::Contacts);
}
