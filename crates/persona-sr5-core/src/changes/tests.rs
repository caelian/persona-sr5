use super::*;
use crate::character::{Contact, Profile, plain_portrait};

fn character() -> Character {
    let text = r#"
        name = "A"
        metatype = "metatype/elf"
        creation = { method = "point-buy" }
        attributes = { body = 3, agility = 4 }
        skill = [{ id = "skill/pistols", rating = 3 }, { id = "skill/sneaking", rating = 2 }]
        contact = [
            { name = "X", connection = 1, loyalty = 1 },
            { name = "Y", connection = 2, loyalty = 1 },
            { name = "Z", connection = 3, loyalty = 1 },
        ]
        gear = [{ id = "a", with = [{ id = "b" }, { id = "c", rating = 2 }] }]
        [magic]
        type = "magic-type/magician"
        spell = [{ id = "spell/fireball" }]
        [rules]
        profile = { name = "P", books = ["book/sg"], method = "point-buy" }
    "#;
    Character::from_toml(text).unwrap()
}

/// How many places the edit changed; both ways lead exactly to the other end.
fn places(edit: impl FnOnce(&mut Character)) -> usize {
    let before = character();
    let mut after = before.clone();
    edit(&mut after);
    let changes = Changes::between(&before, &after);
    assert_eq!(changes.back(&after), Some(before.clone()));
    assert_eq!(changes.forward(&before), Some(after));
    changes.places.len()
}

#[test]
fn keeps_only_the_places_that_changed_and_leads_both_ways() {
    assert_eq!(places(|_| ()), 0);
    assert_eq!(places(|c| c.name = "B".into()), 1);
    assert_eq!(places(|c| c.name = "\"'''\\\n\t\u{1}ß".into()), 1);
    assert_eq!(places(|c| c.magic = None), 1);
    assert_eq!(places(|c| c.attributes.clear()), 1);
    assert_eq!(places(|c| drop(c.contacts.remove(1))), 1);
    assert_eq!(places(|c| c.contacts.insert(1, c.contacts[2].clone())), 1);
    assert_eq!(places(|c| c.contacts.clear()), 1);
    assert_eq!(places(|c| c.contacts.reverse()), 4);
    assert_eq!(places(|c| c.gear[0].with[1].rating = None), 1);
    assert_eq!(places(|c| drop(c.gear[0].with.remove(0))), 1);
    let scattered = |c: &mut Character| {
        c.skills[1].rating = 4;
        c.skills[1].specializations.push("S".into());
        c.gear_karma = 5;
        c.gear[0].with.clear();
        c.magic.as_mut().unwrap().spells.clear();
        let contact = |name: &str| Contact {
            name: name.into(),
            connection: 1,
            loyalty: 1,
            role: None,
            ..Contact::default()
        };
        c.contacts
            .splice(0..2, [contact("Y"), contact("V"), contact("W")]);
    };
    assert_eq!(places(scattered), 6);
}

#[test]
fn portraits_are_shared_and_not_kept_as_text() {
    let mut before = character();
    before.portrait = Some(plain_portrait(0));
    let mut after = before.clone();
    after.portrait = Some(plain_portrait(200));
    after.name = "B".into();
    let changes = Changes::between(&before, &after);
    assert_eq!(changes.places.len(), 1);
    let same = |a: &Character, b: &Character| {
        let [a, b] = [a, b].map(|c| c.portrait.as_ref().unwrap().jpeg_place());
        a == b
    };
    assert!(same(&changes.back(&after).unwrap(), &before));
    // Another edit leaves the picture as it is.
    let mut renamed = after.clone();
    renamed.name = "C".into();
    let renaming = Changes::between(&after, &renamed);
    assert!(renaming.portrait.is_none());
    assert!(same(&renaming.back(&renamed).unwrap(), &after));
    after.portrait = None;
    let changes = Changes::between(&before, &after);
    assert_eq!(changes.forward(&before).unwrap().portrait, None);
}

#[test]
fn a_profile_that_changed_since_does_not_mix_with_another() {
    let before = character();
    let mut after = before.clone();
    after.rules.profile = Some(Profile {
        name: "Q".into(),
        books: vec!["book/fa".into(), "book/rf".into()],
        ..Profile::default()
    });
    after.name = "B".into();
    let changes = Changes::between(&before, &after);
    after.rules.profile.as_mut().unwrap().books.clear();
    assert_eq!(changes.back(&after), Some(before));
}
