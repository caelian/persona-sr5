use super::*;
use crate::rules_and_human;
use persona_sr5_core::character::NATURAL;

#[test]
fn boxes_follow_what_changes_wound_modifiers() {
    let (rules, human) = rules_and_human();
    let boxes = |picks: &str| {
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        let d = c.derived(&rules);
        let boxes = wound_boxes(10, &d).into_iter().map(|b| match b {
            WoundBox::Ignored => 'i',
            WoundBox::Counted => '.',
            WoundBox::Step(by) => (b'0' + by) as char,
        });
        (boxes.collect::<String>(), wound_text(&d))
    };
    let quality = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
    let rated = |id: &str| format!("[[gear]]\nid = \"{id}\"\nrating = 4\n");
    let tolerant = quality("quality/high-pain-tolerance") + "rating = 2\n";
    let compensators = rated("bio/damage-compensators");
    let editor = "[[gear]]\nid = \"bio/pain-editor\"\n";
    let split = "4 ignored on either monitor or split";
    for (picks, shown, text) in [
        (String::new(), "..1..2..3.", "-1 per 3 boxes".to_owned()),
        (
            quality("quality/low-pain-tolerance"),
            ".1.2.3.4.5",
            "-1 per 2 boxes".into(),
        ),
        // "The -1 would kick in when the character takes her fifth box."
        (
            tolerant.clone(),
            "ii..1..2..",
            "-1 per 3 boxes, 2 ignored".into(),
        ),
        (
            compensators.clone(),
            "..1..2..3.",
            format!("-1 per 3 boxes, {split}"),
        ),
        (editor.into(), "..........", "none".into()),
    ] {
        assert_eq!(boxes(&picks), (shown.to_owned(), text), "{picks}");
    }
}
