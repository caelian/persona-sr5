use super::*;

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

#[test]
fn best_skills_come_first() {
    let (rules, human) = rules_and_human();
    let picks = "[[skill]]\nid = \"skill/pistols\"\nrating = 2\n\
        [[skill]]\nid = \"skill/con\"\nrating = 5\n[[skill]]\nid = \"skill/clubs\"\nrating = 2\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    let pools = trained_pools(&rules, &c);
    let shown: Vec<_> = pools.iter().map(|(n, p)| (n.as_str(), p.total())).collect();
    assert_eq!(shown, [("Con", 8), ("Clubs", 5), ("Pistols", 5)]);
}

#[test]
fn a_character_with_errors_is_still_summed_up() {
    let (rules, human) = rules_and_human();
    let picks = "[[gear]]\nid = \"x\"\n[[quality]]\nid = \"x\"\n\
        [[skill]]\nid = \"x\"\nrating = 2\n[magic]\ntype = \"x\"\ntradition = \"x\"\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.metatype = "x".into();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    assert!(!c.check(&rules).is_empty());
    assert_eq!(c.derived(&rules).physical_monitor, 10);
    assert_eq!(trained_pools(&rules, &c).len(), 0);
}
