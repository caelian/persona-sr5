use super::*;

#[test]
fn sprites_are_for_who_can_compile_them() {
    let (rules, mut character) = rules_and_human();
    let kind = "type = \"magic-type/technomancer\"";
    character.magic = Some(toml::from_str(kind).unwrap());
    character.attributes.insert(Attribute::Resonance, 5);
    assert!(Sprites::of(&rules, &character).is_none());
    let learned = |id: &str| SkillPick {
        id: id.into(),
        rating: 4,
        ..Default::default()
    };
    character.skills.push(learned("skill/compiling"));
    let sprites = Sprites::of(&rules, &character).unwrap();
    assert_eq!((sprites.highest, sprites.compiling.dice), (10, 9));
    assert!(sprites.tells(COMPILE) && !sprites.tells(REGISTER));
    let levels: Vec<_> = sprites.levels.iter().map(|one| one.level).collect();
    assert_eq!(levels, [3, 4, 5, 6, 7]);
    let physical: Vec<_> = sprites.levels.iter().map(|o| o.physical_fading).collect();
    assert_eq!(physical, [false, false, false, true, true]);
    assert_eq!((sprites.levels[2].monitor, sprites.boxes), (11, 12));

    let courier = sprites
        .types
        .iter()
        .find(|one| one.id == "courier")
        .unwrap();
    assert_eq!(courier.levels[2].attributes, [5, 8, 6, 7]);
    assert_eq!(courier.levels[2].initiative, "11 + 4D6");
    let cookie = &courier.powers[0];
    assert!(
        cookie.starts_with("Cookie: Hacking + Level [Sleaze] · "),
        "{cookie}"
    );

    character.skills.push(learned("skill/decompiling"));
    let sprites = Sprites::of(&rules, &character).unwrap();
    assert!(sprites.decompiling.unwrap().limit.starts_with("Social "));
}
