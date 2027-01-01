use super::*;

#[test]
fn details_in_old_files_are_updated() {
    let rules = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data").as_ref());
    let rules = rules.unwrap();
    // Details in the order below, as a file has them.
    let character = |details: [&str; 14]| {
        let mut details = details.iter();
        let mut table = |head: &str| format!("{head}\ndetail = {}\n", details.next().unwrap());
        let melee = "[[skill]]\nid = \"skill/exotic-melee-weapon\"\nrating = 1";
        let ranged = melee.replace("melee", "ranged");
        let mut text = String::from(
            "name = \"X\"\nmetatype = \"metatype/human\"\ncreation = { method = \"point-buy\" }\n",
        );
        for head in [
            melee,
            melee,
            &ranged,
            "[[gear]]\nid = \"weapon/monofilament-whip\"",
            "[[gear]]\nid = \"identity/fake-sin\"",
            "[[gear.with]]\nid = \"identity/fake-license\"",
            "[[gear]]\nid = \"software/linguasoft\"",
            "[[gear]]\nid = \"magic/combat-spell-formula\"",
            "[[gear]]\nid = \"focus/qi\"\n[gear.power]\nid = \"adept-power/improved-sense\"",
            "[[quality]]\nid = \"quality/allergy\"",
            "[[quality]]\nid = \"quality/addiction\"",
            "[[quality]]\nid = \"quality/aptitude\"\nskill = \"skill/exotic-melee-weapon\"",
            "[magic]\ntype = \"magic-type/adept\"\n[[magic.power]]\nid = \"adept-power/improved-sense\"",
        ] {
            text += &table(head);
        }
        let logged = table("");
        let logged = logged.trim();
        text += "[career.created]\nname = \"X\"\nmetatype = \"metatype/human\"\n\
                 creation = { method = \"point-buy\" }\n";
        text += &format!(
            "[[career.log]]\nadvance = {{ kind = \"skill\", id = \"skill/exotic-melee-weapon\", \
             rating = 1, {logged} }}\n"
        );
        Character::from_toml(&text).unwrap()
    };
    let whip = "\"weapon/monofilament-whip\"";
    let mut old = character([
        "\"Monofilamentpeitsche\"",
        "\"Horns\"",
        "\"Bow-gun\"",
        "\"monofilament whip\"",
        "\"Jane Doe\"",
        "\"Verborgenes Tragen\"",
        "\"Sperethiel\"",
        "\"Manabolt\"",
        "\"Direction Sense\"",
        "\"Sonnenlicht\"",
        "\"drug/jazz\"",
        "\"Monofilament whip\"",
        "\"smell\"",
        "\"Monofilament whip\"",
    ]);
    let new = character([
        whip,
        "\"quality/goring-horns\"",
        "{ custom = \"Bow-gun\" }",
        whip,
        "{ custom = \"Jane Doe\" }",
        "\"concealed-carry\"",
        "\"knowledge-skill/sperethiel\"",
        "\"spell/manabolt\"",
        "\"direction-sense\"",
        "\"sunlight\"",
        "\"drug/jazz\"",
        whip,
        "{ custom = \"smell\" }",
        whip,
    ]);
    old.update_choices(&rules);
    assert_eq!(old, new);
    // Once more changes nothing.
    old.update_choices(&rules);
    assert_eq!(old, new);
}
