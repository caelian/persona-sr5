use super::*;

#[test]
fn the_archetype_is_guessed() {
    let (rules, human) = rules_and_human();
    let of = |more: &str| {
        let text = human.to_toml().unwrap() + more;
        let mut character = Character::from_toml(&text).unwrap();
        for attribute in [Attribute::Magic, Attribute::Resonance] {
            character.attributes.insert(attribute, 4);
        }
        archetype(&rules, &character)
    };
    let skill = |id: &str| format!("[[skill]]\nid = \"skill/{id}\"\nrating = 4\n");
    let magic = |more: &str| format!("[magic]\ntype = \"magic-type/{more}\n");
    for (more, archetype) in [
        (String::new(), "samurai"),
        (skill("pistols"), "samurai"),
        (skill("sneaking"), "infiltrator"),
        (skill("negotiation"), "face"),
        (skill("hacking"), "decker"),
        (
            skill("pistols") + "[[gear]]\nid = \"device/erika-mcd-1\"\n",
            "decker",
        ),
        (skill("pilot-walker"), "rigger"),
        (
            magic("magician\"\ntradition = \"tradition/hermetic\""),
            "mage",
        ),
        (
            magic("magician\"\ntradition = \"tradition/shamanic\""),
            "shaman",
        ),
        (magic("adept\""), "adept"),
        (magic("mystic-adept\""), "mystic-adept"),
        (magic("technomancer\""), "technomancer"),
    ] {
        assert_eq!(of(&more), archetype, "{more}");
        assert!(names().iter().any(|(id, _)| *id == archetype));
    }
}
