use super::*;

#[test]
fn letters_say_what_they_give() {
    let (rules, mut c) = rules_and_human();
    let gives = |c: &Character, letter: Priority| {
        PRIORITY_COLUMNS.map(|(_, _, gives)| {
            gives(&rules, c, &rules.priority[&letter]).unwrap_or_else(|problem| problem)
        })
    };
    let [metatype, attributes, magic, skills, resources] = gives(&c, Priority::A);
    assert_eq!(metatype, "Human, 9 special points");
    assert_eq!(attributes, "24 points");
    assert_eq!(magic, "Nothing without a magic type");
    assert_eq!(skills, "46 skill points, 10 group points");
    assert_eq!(resources, "450,000¥");
    assert_eq!(gives(&c, Priority::E)[4], "6,000¥");
    assert_eq!(
        (nuyen(0), nuyen(1_000_000)),
        ("0¥".into(), "1,000,000¥".into())
    );

    c.metatype = "metatype/dwarf".into();
    assert_eq!(gives(&c, Priority::C)[0], "Dwarf, 1 special point");
    assert_eq!(gives(&c, Priority::E)[0], "Not available for Dwarf");

    for (kind, letter, expected) in [
        (
            "magic-type/magician",
            Priority::A,
            "Magic 6, 2 skills at 5, 10 spells",
        ),
        (
            "magic-type/aspected-magician",
            Priority::B,
            "Magic 5, 1 skill group at 4",
        ),
        (
            "magic-type/technomancer",
            Priority::C,
            "Resonance 3, 3 skills at 2, 3 complex forms",
        ),
        (
            "magic-type/magician",
            Priority::E,
            "Not available for Magician",
        ),
    ] {
        c.magic = Some(Magic {
            kind: kind.into(),
            ..Magic::default()
        });
        assert_eq!(gives(&c, letter)[2], expected);
    }
}
