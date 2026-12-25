use super::*;

#[test]
fn round_trips_byte_identical() {
    let aspected = magical(
        PRIORITY,
        "type = \"magic-type/aspected-magician\"\naspect = \"skill-group/sorcery\"",
        "magic = 2\n",
    );
    let adept = magical(
        PRIORITY,
        "type = \"magic-type/adept\"\nfree-skills = [\"skill/pistols\"]",
        "magic = 6\n",
    );
    let magician = magical(
        PRIORITY,
        "type = \"magic-type/magician\"\n\n[[magic.spell]]\nid = \"spell/fireball\"\n\n[[magic.spell]]\nid = \"spell/increase-attribute\"\nattribute = \"body\"\n\n[[magic.ritual]]\nid = \"ritual/ward\"",
        "magic = 2\n",
    );
    let mystic = magical(
        PRIORITY,
        "type = \"magic-type/mystic-adept\"\npower-points = 2\n\n[[magic.power]]\nid = \"adept-power/improved-reflexes\"\nlevel = 1\n\n[[magic.power]]\nid = \"adept-power/critical-strike\"\nskill = \"skill/blades\"",
        "magic = 2\n",
    );
    for text in [PRIORITY, POINT_BUY, &aspected, &adept, &magician, &mystic] {
        let character = Character::from_toml(text).unwrap();
        assert_eq!(character.to_toml().unwrap(), text);
    }
}

#[test]
fn reads_methods_and_levels() {
    let character = Character::from_toml(PRIORITY).unwrap();
    let Creation::Priority { level, priorities } = &character.creation else {
        panic!("{:?}", character.creation);
    };
    assert_eq!(*level, Some(Level::Street));
    assert_eq!(priorities.attributes, Priority::A);
    assert_eq!(character.attributes[&Attribute::Agility], 6);

    let character = Character::from_toml(POINT_BUY).unwrap();
    assert_eq!(character.creation, Creation::PointBuy { level: None });

    let sum = POINT_BUY.replace(
        "method = \"point-buy\"",
        "method = \"sum-to-ten\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"E\" }",
    );
    assert!(matches!(
        Character::from_toml(&sum).unwrap().creation,
        Creation::SumToTen { level: None, .. }
    ));
}

#[track_caller]
fn assert_rejected(text: &str, message: &str) {
    let error = Character::from_toml(text).unwrap_err().to_string();
    assert!(error.contains(message), "no `{message}` in {error}");
}

#[test]
fn rejects_unknown_fields_and_methods() {
    assert_rejected(&POINT_BUY.replace("name", "nick"), "unknown field `nick`");
    assert_rejected(
        &POINT_BUY.replace(
            "method = \"point-buy\"",
            "method = \"point-buy\"\nkarma = 800",
        ),
        "unknown field `karma`",
    );
    assert_rejected(
        &POINT_BUY.replace("rating = 2", "rating = 2\nlevel = 1"),
        "unknown field `level`",
    );
    assert_rejected(
        &PRIORITY.replace("resources = \"D\"", "resources = \"D\"\nmagics = \"E\""),
        "unknown field `magics`",
    );
    assert_rejected(
        &PRIORITY.replace("edge = 4", "luck = 2"),
        "unknown variant `luck`",
    );
    assert_rejected(
        &POINT_BUY.replace("point-buy", "life-modules"),
        "life-modules",
    );
    assert_rejected(&PRIORITY.replace("\"street\"", "\"elite\""), "elite");
}
