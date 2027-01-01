use super::*;

fn by_priority(c: &mut Character) {
    c.creation = Creation::Priority {
        level: None,
        priorities: Priorities {
            metatype: Priority::D,
            attributes: Priority::A,
            magic: Priority::C,
            skills: Priority::B,
            resources: Priority::E,
        },
    };
}

#[test]
fn a_metatype_tells_its_price_and_attributes() {
    let (rules, mut c) = rules_and_human();
    let troll = metatype_entry(&rules, &c, "metatype/troll").unwrap();
    assert_eq!(lines(&troll, "Cost"), ["Karma: 90"]);
    assert_eq!(lines(&troll, "Attributes")[0], "Body: 5 to 10");
    assert!(lines(&troll, "Traits").contains(&"Dermal Armor: granted".into()));
    by_priority(&mut c);
    assert_eq!(
        metatype_price(&rules, &c, "metatype/troll").0,
        "Not at priority D"
    );
    let troll = metatype_entry(&rules, &c, "metatype/troll").unwrap();
    assert_eq!(
        lines(&troll, "By priority"),
        ["A: 5 special points: ", "B: 0 special points: "]
    );
    let human = metatype_entry(&rules, &c, "metatype/human").unwrap();
    assert!(lines(&human, "By priority")[3].ends_with(": yours"));
    let oni = metatype_entry(&rules, &c, "metatype/oni").unwrap();
    assert_eq!(
        lines(&oni, "By priority")[0],
        "A: 7 special points, 4 Karma: "
    );
}

#[test]
fn a_magic_type_tells_what_it_opens() {
    let (rules, mut c) = rules_and_human();
    // What the character has now changes nothing.
    set_magic_type(&rules, &mut c, Some("magic-type/technomancer".into()));
    let of = |c: &Character, id, title| lines(&magic_type_entry(&rules, c, id).unwrap(), title);
    let skills = |id| of(&c, id, "Opens the skills");
    assert_eq!(skills("magic-type/technomancer"), ["Tasking group: "]);
    assert_eq!(skills(ADEPT), ["Astral Combat: "]);
    assert_eq!(skills("magic-type/magician").len(), 5);
    assert_eq!(
        skills("magic-type/aspected-magician"),
        ["Assensing: ", "Astral Combat: "]
    );
    let groups = of(
        &c,
        "magic-type/aspected-magician",
        "One group, chosen for good",
    );
    assert_eq!(groups.len(), 3);
    assert_eq!(of(&c, ADEPT, "Uses"), ["Adept powers: 1 PP per Magic"]);
    assert_eq!(
        of(&c, "magic-type/technomancer", "Uses"),
        ["Complex forms: "]
    );
    assert_eq!(of(&c, "magic-type/magician", "Cost"), ["Karma: 30"]);
    by_priority(&mut c);
    let adept = of(&c, ADEPT, "By priority");
    assert_eq!(adept[0], "B: Magic 6, 1 skill at 4: ");
}
