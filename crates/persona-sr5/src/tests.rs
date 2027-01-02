use super::*;
use gpui::{KeyUpEvent, Keystroke, TestAppContext, VisualTestContext};

mod files;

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

/// A window of the app with this character on this tab, with the usual settings. They have no
/// file: a test that changes one sets a `SettingsFile`.
pub(crate) fn window_with(
    rules: Rules,
    character: Character,
    tab: Tab,
    cx: &mut TestAppContext,
) -> VisualTestContext {
    cx.update(|cx| {
        gpui_component::init(cx);
        cx.set_global(Settings::default());
        cx.set_global(SettingsFile(None));
        apply_theme(cx);
        let rules: SharedRules = Ok(Arc::new(rules));
        cx.set_global(Agents::new(rules.clone()));
        open_window(cx, rules, Some((None, character)), Vec::new());
    });
    cx.run_until_parked();
    let mut cx = VisualTestContext::from_window(*cx.windows().last().unwrap(), cx);
    show(tab, &mut cx);
    // Without it nothing keeps the labels.
    cx.simulate_accessibility_activation();
    cx
}

/// Reads or changes what the window shows.
pub(crate) fn with_persona<T>(
    cx: &mut VisualTestContext,
    with: impl FnOnce(&mut Persona) -> T,
) -> T {
    cx.update(|window, cx| {
        let view = Root::read(window, cx).view().clone();
        let view = view.downcast::<Persona>().unwrap();
        view.update(cx, |this, _| with(this))
    })
}

/// Opens this tab.
pub(crate) fn show(tab: Tab, cx: &mut VisualTestContext) {
    with_persona(cx, |this| this.tab = tab);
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

#[gpui::test]
fn every_tab_draws(cx: &mut TestAppContext) {
    let gear = "gear = [{ id = 'device/meta-link' }, { id = 'weapon/ares-predator-v' }]";
    let (rules, mut mage) = with_gear(gear);
    set_magic_type(&rules, &mut mage, Some("magic-type/magician".into()));
    set_dracomorphosis(&rules, &mut mage, Some(&QualityId::new("quality/drake")));
    mage.career = Some(Career::new(mage.clone()));
    let in_play = [
        (Tab::Overview, "Condition"),
        (Tab::Career, "Month passes…"),
        (Tab::Rules, "Edit profiles…"),
        (Tab::Creation, "Back to creation…"),
        (Tab::Attributes, "+"),
        (Tab::Magic, "Add spell"),
        (Tab::Drake, "Fire"),
        (Tab::Qualities, "Add positive quality"),
        (Tab::Skills, "Only trained skills"),
        (Tab::Gear, "Add electronics"),
        (Tab::Matrix, "Ares Predator V"),
        (Tab::Lifestyle, "Add lifestyle"),
        (Tab::Contacts, "Add contact…"),
        (Tab::Profile, "Choose picture…"),
    ];
    // A new tab belongs in the list.
    assert_eq!(shown_tabs(&rules, &mage), in_play.map(|(tab, _)| tab));
    let mut window = window_with(rules, mage, Tab::Overview, cx);
    for (tab, control) in in_play {
        assert_drawn(tab, control, &mut window);
    }

    let (rules, mut technomancer) = rules_and_human();
    set_magic_type(
        &rules,
        &mut technomancer,
        Some("magic-type/technomancer".into()),
    );
    let mut window = window_with(rules, technomancer, Tab::Overview, cx);
    assert_drawn(Tab::Resonance, "Add complex form", &mut window);
    assert_drawn(Tab::Creation, "Start career…", &mut window);
}

/// Opens the tab and looks for one of its controls.
fn assert_drawn(tab: Tab, control: &str, cx: &mut VisualTestContext) {
    show(tab, cx);
    let labels = drawn_labels(cx);
    let name = tab.name();
    assert!(labels.iter().any(|l| l == control), "{name}: {labels:?}");
}

#[gpui::test]
fn problems_are_looked_for_again_only_after_a_change(cx: &mut TestAppContext) {
    let (rules, human) = rules_and_human();
    let again = Arc::new(rules_and_human().0);
    let mut window = window_with(rules, human, Tab::Overview, cx);
    // How many are shown once `change` is made, after all were taken away.
    let mut shown_after = |change: &dyn Fn(&mut Persona)| {
        drawn(&mut window);
        with_persona(&mut window, |this| {
            this.judged.as_mut().unwrap().problems.clear();
            change(this);
        });
        drawn(&mut window);
        with_persona(&mut window, |this| {
            this.judged.as_ref().unwrap().problems.len()
        })
    };
    assert_eq!(shown_after(&|_| ()), 0);
    assert_eq!(shown_after(&|this| this.tab = Tab::Gear), 0);
    let edit = |this: &mut Persona| this.character.as_mut().unwrap().name = "B".into();
    assert_ne!(shown_after(&edit), 0);
    assert_ne!(shown_after(&|this| this.rules = Ok(again.clone())), 0);
    assert_ne!(shown_after(&|_| Language::German.use_here()), 0);
}
