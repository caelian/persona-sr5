use super::*;
use crate::rules::Amount;

const PRIORITY: &str = r#"name = "Kyra"
metatype = "elf"

[creation]
method = "priority"
level = "street"

[creation.priorities]
metatype = "C"
attributes = "A"
magic = "E"
skills = "B"
resources = "D"

[attributes]
body = 3
agility = 6
reaction = 5
strength = 4
willpower = 5
logic = 3
intuition = 5
charisma = 4
edge = 4

[attribute-points]
body = 2
agility = 4
reaction = 4
strength = 3
willpower = 4
logic = 2
intuition = 4
charisma = 1
edge = 3

[skill-groups]
athletics = 2
stealth = 3

[[skill]]
id = "pistols"
rating = 6
points = 6
specializations = ["semi-automatics"]
specialization-points = 1

[[skill]]
id = "exotic-ranged-weapon"
detail = "Grapple gun"
rating = 1
points = 1

[[skill]]
id = "perception"
rating = 6
points = 6
specializations = ["visual"]

[[skill]]
id = "etiquette"
rating = 6
points = 6

[[skill]]
id = "con"
rating = 6
points = 6

[[skill]]
id = "first-aid"
rating = 5
points = 5

[[skill]]
id = "unarmed-combat"
rating = 5
points = 5

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 4
points = 4

[[knowledge]]
name = "Japanese"
kind = "language"
rating = 6
points = 6

[[knowledge]]
name = "Elven wine"
kind = "interest"
rating = 6
points = 6

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "allergy"
detail = "Pollen"

[quality.parts]
prevalence = "common"
severity = "mild"

[[quality]]
id = "exceptional-attribute"
attribute = "agility"
"#;

const POINT_BUY: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[[quality]]
id = "high-pain-tolerance"
rating = 2
"#;

/// `text` with a `[magic]` table and extra attribute lines after Edge.
fn magical(text: &str, magic: &str, attributes: &str) -> String {
    let table = format!("\n[magic]\n{magic}\n\n[attributes]\n");
    assert!(text.contains("\n[attributes]\n"), "no attributes in {text}");
    let edge = text.find("\nedge = ").expect("an Edge rating") + 1;
    let edge = edge + text[edge..].find('\n').unwrap() + 1;
    let text = format!("{}{attributes}{}", &text[..edge], &text[edge..]);
    text.replacen("\n[attributes]\n", &table, 1)
}

#[test]
fn round_trips_byte_identical() {
    let aspected = magical(
        PRIORITY,
        "type = \"aspected-magician\"\naspect = \"sorcery\"",
        "magic = 2\n",
    );
    let adept = magical(
        PRIORITY,
        "type = \"adept\"\nfree-skills = [\"pistols\"]",
        "magic = 6\n",
    );
    let magician = magical(
        PRIORITY,
        "type = \"magician\"\n\n[[magic.spell]]\nid = \"fireball\"\n\n[[magic.spell]]\nid = \"increase-attribute\"\nattribute = \"body\"\n\n[[magic.ritual]]\nid = \"ward\"",
        "magic = 2\n",
    );
    let mystic = magical(
        PRIORITY,
        "type = \"mystic-adept\"\npower-points = 2\n\n[[magic.power]]\nid = \"improved-reflexes\"\nlevel = 1\n\n[[magic.power]]\nid = \"critical-strike\"\nskill = \"blades\"",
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

fn rules() -> Rules {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    Rules::load(std::path::Path::new(dir)).unwrap_or_else(|e| panic!("{e:#?}"))
}

/// Asserts that `PRIORITY` with `from` replaced by `to` fails `check` with `message`.
#[track_caller]
fn assert_check(rules: &Rules, from: &str, to: &str, message: &str) {
    assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
    let character = Character::from_toml(&PRIORITY.replacen(from, to, 1)).unwrap();
    let errors = character.check(rules);
    assert!(
        errors.iter().any(|e| e.contains(message)),
        "no `{message}` in {errors:#?}"
    );
}

#[test]
fn check_passes_fixture() {
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(character.check(&rules()), Vec::<String>::new());
}

#[test]
fn check_unknown_ids() {
    let rules = rules();
    assert_check(&rules, "\"elf\"", "\"gnome\"", "unknown metatype `gnome`");
    assert_check(
        &rules,
        "athletics = 2",
        "sports = 2",
        "unknown skill group `sports`",
    );
    assert_check(&rules, "\"pistols\"", "\"guns\"", "unknown skill `guns`");
    assert_check(
        &rules,
        "\"semi-automatics\"",
        "\"lasers\"",
        "unknown specialization `lasers`",
    );
    assert_check(
        &rules,
        "\"allergy\"",
        "\"lucky-socks\"",
        "unknown quality `lucky-socks`",
    );
}

#[test]
fn check_attributes() {
    let rules = rules();
    assert_check(&rules, "edge = 4\n", "", "Edge: missing");
    assert_check(
        &rules,
        "edge = 4",
        "edge = 4\nmagic = 3",
        "Magic: needs a magic type",
    );
    assert_check(
        &rules,
        "charisma = 4",
        "charisma = 2",
        "Charisma: below metatype minimum 3",
    );
    assert_check(
        &rules,
        "agility = 4",
        "agility = 5",
        "Agility: more points than ranks",
    );
}

#[test]
fn check_magic() {
    let rules = rules();
    let errors = |magic, attributes| {
        Character::from_toml(&magical(PRIORITY, magic, attributes))
            .unwrap()
            .check(&rules)
    };
    assert_eq!(
        errors("type = \"adept\"", "magic = 6\n"),
        Vec::<String>::new()
    );
    assert_eq!(
        errors("type = \"shaman\"", ""),
        ["unknown magic type `shaman`"]
    );
    assert_eq!(
        errors("type = \"aspected-magician\"", "magic = 2\n"),
        ["magic type `aspected-magician`: needs an aspect"]
    );
    assert_eq!(
        errors("type = \"adept\"\naspect = \"sorcery\"", "magic = 6\n"),
        ["magic type `adept`: cannot take aspect `sorcery`"]
    );
    assert_eq!(
        errors("type = \"magician\"", "resonance = 3\n"),
        [
            "Magic: missing",
            "Resonance: not with magic type `magician`"
        ]
    );
    // Adept at B starts at Magic 6; elf C has 3 special attribute points.
    let adept_b = magical(PRIORITY, "type = \"adept\"", "magic = 6\n")
        .replacen("magic = \"E\"", "magic = \"B\"", 1)
        .replacen("edge = 3\n", "edge = 2\nmagic = 1\n", 1);
    assert_eq!(
        Character::from_toml(&adept_b).unwrap().check(&rules),
        ["Magic: more points than ranks above the starting rating"]
    );
}

#[test]
fn check_free_skills() {
    let rules = rules();
    let errors = |free: &str, edits: &[(&str, &str)]| {
        let magic = format!("type = \"adept\"\nfree-skills = {free}");
        let mut text =
            magical(PRIORITY, &magic, "magic = 6\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap().check(&rules)
    };
    // Adept at B: one free skill at 4; pistols is the first rating 6 entry.
    let pistols = "rating = 6\npoints = 6";
    let above_free = [(pistols, "rating = 6\npoints = 2")];
    assert_eq!(errors("[\"pistols\"]", &above_free), Vec::<String>::new());
    assert_eq!(
        errors("[\"pistols\"]", &[]),
        ["skill `pistols`: more points than ranks"]
    );
    assert_eq!(
        errors("[\"pistols\"]", &[(pistols, "rating = 3\npoints = 0")]),
        ["skill `pistols`: below its free rating 4"]
    );
    assert_eq!(errors("[\"guns\"]", &[]), ["unknown free skill `guns`"]);
    assert_eq!(
        errors("[\"archery\"]", &[]),
        ["free skill `archery`: needs exactly one [[skill]] entry"]
    );
    assert_eq!(
        errors("[\"pistols\", \"pistols\"]", &above_free),
        ["free skill `pistols`: listed twice"]
    );

    let techno = magical(
        BRICK,
        "type = \"technomancer\"\nfree-skills = [\"hacking\"]",
        "resonance = 3\n",
    );
    let errors = Character::from_toml(&techno).unwrap().check(&rules);
    assert!(
        errors.contains(
            &"magic type `technomancer`: free skills need priority or sum-to-ten".to_owned()
        ),
        "{errors:#?}"
    );
}

#[test]
fn check_points_need_priority() {
    let rules = rules();
    let point_buy = |field| {
        let text = PRIORITY.replace("method = \"priority\"", "method = \"point-buy\"");
        let start = text.find("[creation.priorities]").unwrap();
        let end = text.find("[attributes]").unwrap();
        let text = format!("{}{}", &text[..start], &text[end..]);
        Character::from_toml(&text)
            .unwrap()
            .check(&rules)
            .into_iter()
            .any(|e| e.starts_with(field) && e.contains("points need priority"))
    };
    assert!(point_buy("attribute-points"));
    assert!(point_buy("skill-groups"));
    assert!(point_buy("skill `pistols`"));
}

#[test]
fn check_skill_picks() {
    let rules = rules();
    let extra = "[[skill]]\nid = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"\nrating = 2\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        extra,
        "(Grapple gun): listed twice",
    );
    assert_check(
        &rules,
        "detail = \"Grapple gun\"\n",
        "",
        "exotic-ranged-weapon`: needs a detail",
    );
    assert_check(
        &rules,
        "id = \"pistols\"",
        "id = \"pistols\"\ndetail = \"Ares Predator\"",
        "(Ares Predator): takes no detail",
    );
    assert_check(
        &rules,
        "rating = 6\npoints = 6",
        "rating = 6\npoints = 7",
        "skill `pistols`: more points than ranks",
    );
    assert_check(
        &rules,
        "specialization-points = 1",
        "specialization-points = 3",
        "more specialization points than specializations",
    );
    let member = "[[skill]]\nid = \"gymnastics\"\nrating = 1\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        member,
        "gymnastics`: below its group rating 2",
    );
    let member = "[[skill]]\nid = \"gymnastics\"\nrating = 3\npoints = 2\n\n[[knowledge]]";
    assert_check(
        &rules,
        "[[knowledge]]",
        member,
        "gymnastics`: more points than ranks",
    );
}

#[test]
fn check_knowledge() {
    let rules = rules();
    assert_check(
        &rules,
        "native = true",
        "native = true\nrating = 3",
        "native language has no rating",
    );
    assert_check(
        &rules,
        "kind = \"language\"",
        "kind = \"street\"",
        "only a language can be native",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "points = 4",
        "Seattle gangs`: needs a rating",
    );
    assert_check(
        &rules,
        "rating = 4\npoints = 4",
        "rating = 2\npoints = 4",
        "more points than ranks",
    );
}

#[test]
fn check_contacts() {
    assert_check(
        &rules(),
        "loyalty = 2",
        "loyalty = 0",
        "connection and loyalty start at 1",
    );
}

#[test]
fn check_quality_picks() {
    let rules = rules();
    let quality = |extra: &str| {
        format!("[[quality]]\nid = \"high-pain-tolerance\"\n{extra}\n[[quality]]\nid = \"allergy\"")
    };
    let allergy = "[[quality]]\nid = \"allergy\"";
    assert_check(
        &rules,
        allergy,
        &quality(""),
        "high-pain-tolerance`: needs a rating",
    );
    assert_check(
        &rules,
        allergy,
        &quality("rating = 4"),
        "rating 4 not in 1-3",
    );
    assert_check(
        &rules,
        "severity = \"mild\"\n",
        "",
        "one option for each karma part",
    );
    assert_check(
        &rules,
        "prevalence = \"common\"",
        "prevalence = \"rare\"",
        "one option for each karma part",
    );
    assert_check(
        &rules,
        allergy,
        &quality("parts = { severity = \"mild\" }"),
        "one option for each karma part",
    );
    assert_check(
        &rules,
        "attribute = \"agility\"\n",
        "",
        "exceptional-attribute`: needs an attribute",
    );
    assert_check(&rules, "\"agility\"\n", "\"edge\"\n", "cannot choose Edge");
    assert_check(
        &rules,
        "detail = \"Pollen\"",
        "attribute = \"body\"",
        "allergy`: takes no attribute",
    );
    let twice = |id: &str, a: &str, b: &str| {
        format!("[[quality]]\nid = \"{id}\"\n{a}\n[[quality]]\nid = \"{id}\"\n{b}\n{allergy}")
    };
    assert_check(
        &rules,
        allergy,
        &twice("bilingual", "", ""),
        "`bilingual`: listed twice",
    );
    let category = |c| format!("parts = {{ category = \"{c}\" }}");
    let home = twice(
        "home-ground",
        &category("digital-turf"),
        &format!("{}\ndetail = \"Another host\"", category("digital-turf")),
    );
    assert_check(&rules, allergy, &home, "`home-ground`: listed twice");
    let home = twice(
        "home-ground",
        &category("street-politics"),
        &category("on-the-lam"),
    );
    let character = Character::from_toml(&PRIORITY.replacen(allergy, &home, 1)).unwrap();
    assert_eq!(character.check(&rules), Vec::<String>::new());
}

/// `PRIORITY` with `from` replaced by `to`, checked against the creation limits.
#[track_caller]
fn creation_errors(rules: &Rules, from: &str, to: &str) -> Vec<String> {
    assert!(PRIORITY.contains(from), "no `{from}` in the fixture");
    Character::from_toml(&PRIORITY.replacen(from, to, 1))
        .unwrap()
        .creation_report(rules)
        .errors
}

#[track_caller]
fn assert_creation(rules: &Rules, from: &str, to: &str, message: &str) {
    let errors = creation_errors(rules, from, to);
    assert!(
        errors.iter().any(|e| e.contains(message)),
        "no `{message}` in {errors:#?}"
    );
}

#[track_caller]
fn priority_report(rules: &Rules, edits: &[(&str, &str)]) -> CreationReport {
    let mut text = PRIORITY.to_owned();
    for (from, to) in edits {
        assert!(text.contains(from), "no `{from}` in the fixture");
        text = text.replacen(from, to, 1);
    }
    Character::from_toml(&text).unwrap().creation_report(rules)
}

#[test]
fn creation_passes_fixture() {
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(
        character.creation_report(&rules()),
        CreationReport::default()
    );
}

#[test]
fn creation_attribute_limits() {
    let rules = rules();
    assert_creation(
        &rules,
        "agility = 6",
        "agility = 9",
        "Agility: above maximum 8",
    );
    assert_eq!(
        creation_errors(&rules, "agility = 6", "agility = 8"),
        ["Karma: 86 spent, 13 available"]
    );
    let two = "natural maximum: Body, Agility";
    let body_agility = "body = 3\nagility = 6";
    assert_creation(&rules, body_agility, "body = 6\nagility = 7", two);
    assert_creation(&rules, body_agility, "body = 6\nagility = 8", two);
    assert_eq!(
        creation_errors(&rules, "charisma = 4\nedge = 4", "charisma = 8\nedge = 6"),
        ["Karma: 196 spent, 13 available"]
    );
}

#[test]
fn creation_skill_limits() {
    let rules = rules();
    assert_creation(
        &rules,
        "rating = 6",
        "rating = 7",
        "skill `pistols`: above 6",
    );
    assert_creation(
        &rules,
        "athletics = 2",
        "athletics = 7",
        "skill group `athletics`: above 6",
    );
    assert_creation(
        &rules,
        "specialization-points = 1",
        "custom-specializations = [\"Ares Predator\"]\nspecialization-points = 1",
        "skill `pistols`: only one specialization at creation",
    );
    assert_creation(
        &rules,
        "name = \"Japanese\"\nkind = \"language\"\nrating = 6",
        "name = \"Japanese\"\nkind = \"language\"\nrating = 7",
        "knowledge `Japanese`: above 6",
    );
}

#[test]
fn creation_native_languages() {
    let rules = rules();
    let natives = |edits: &[(&str, &str)]| {
        let report = priority_report(&rules, edits);
        let lines = report.errors.into_iter().chain(report.warnings);
        lines.filter(|l| l.contains("native")).collect::<Vec<_>>()
    };
    let japanese = (
        "kind = \"language\"\nrating = 6\npoints = 6",
        "kind = \"language\"\nnative = true",
    );
    let bilingual = (
        "[[quality]]\nid = \"allergy\"",
        "[[quality]]\nid = \"bilingual\"\n\n[[quality]]\nid = \"allergy\"",
    );
    let wine = (
        "kind = \"interest\"\nrating = 6\npoints = 6",
        "kind = \"language\"\nnative = true",
    );
    let english = ("native = true", "rating = 1");
    assert_eq!(natives(&[]), Vec::<String>::new());
    assert_eq!(natives(&[japanese]), ["native languages: 2, at most 1"]);
    assert_eq!(natives(&[japanese, bilingual]), Vec::<String>::new());
    assert_eq!(
        natives(&[japanese, bilingual, wine]),
        ["native languages: 3, at most 2"]
    );
    assert_eq!(natives(&[english]), ["no native language"]);
}

#[test]
fn creation_quality_requirements() {
    let rules = rules();
    let allergy = "[[quality]]\nid = \"allergy\"";
    let lucky = "[[quality]]\nid = \"lucky\"\n\n[[quality]]\nid = \"allergy\"";
    assert_creation(&rules, allergy, lucky, "`lucky`: requirements not met");
    assert_creation(
        &rules,
        allergy,
        lucky,
        "`exceptional-attribute`: requirements not met",
    );
    let poser = "[[quality]]\nid = \"elf-poser\"\n\n[[quality]]\nid = \"allergy\"";
    assert_creation(&rules, allergy, poser, "`elf-poser`: requirements not met");
}

#[test]
fn creation_magic_requirement() {
    let rules = rules();
    let errors = |magic: &str, attributes: &str, quality: &str| {
        let mut text = BRICK.to_owned();
        if !magic.is_empty() {
            text = magical(&text, magic, attributes);
        }
        text += &format!("\n[[quality]]\nid = \"{quality}\"\n");
        Character::from_toml(&text)
            .unwrap()
            .creation_report(&rules)
            .errors
    };
    let unmet = |q: &str| format!("quality `{q}`: requirements not met");
    let mage = "type = \"magician\"";
    let techno = "type = \"technomancer\"";
    assert!(errors("", "", "astral-chameleon").contains(&unmet("astral-chameleon")));
    assert!(
        errors(techno, "resonance = 1\n", "astral-chameleon").contains(&unmet("astral-chameleon"))
    );
    assert!(!errors(mage, "magic = 1\n", "astral-chameleon").contains(&unmet("astral-chameleon")));
    // Still a magic user at Magic 0.
    assert!(!errors(mage, "magic = 0\n", "astral-chameleon").contains(&unmet("astral-chameleon")));
    assert!(errors(mage, "magic = 1\n", "magic-resistance").contains(&unmet("magic-resistance")));
    assert!(!errors("", "", "magic-resistance").contains(&unmet("magic-resistance")));
}

#[test]
fn creation_skill_restrictions() {
    let rules = rules();
    let blocked = |magic: &str, attributes: &str, skill: &str| {
        let mut text = BRICK.to_owned();
        if !magic.is_empty() {
            text = magical(&text, magic, attributes);
        }
        text += &format!("\n[[skill]]\nid = \"{skill}\"\nrating = 1\n");
        let errors = Character::from_toml(&text)
            .unwrap()
            .creation_report(&rules)
            .errors;
        errors
            .into_iter()
            .find(|e| e.starts_with(&format!("skill `{skill}`: not available")))
    };
    let adept = "type = \"adept\"";
    let conjurer = "type = \"aspected-magician\"\naspect = \"conjuring\"";
    let mage = "type = \"magician\"";
    let techno = "type = \"technomancer\"";
    let magic = "magic = 1\n";
    assert_eq!(
        blocked(adept, magic, "spellcasting").as_deref(),
        Some("skill `spellcasting`: not available to adept")
    );
    assert_eq!(blocked(adept, magic, "astral-combat"), None);
    assert!(blocked(conjurer, magic, "spellcasting").is_some());
    assert_eq!(blocked(conjurer, magic, "summoning"), None);
    assert_eq!(blocked(conjurer, magic, "assensing"), None);
    assert_eq!(blocked("", "", "arcana"), None);
    assert_eq!(
        blocked("", "", "astral-combat").as_deref(),
        Some("skill `astral-combat`: not available to mundanes")
    );
    assert!(blocked(mage, magic, "compiling").is_some());
    assert_eq!(blocked(techno, "resonance = 1\n", "compiling"), None);
    assert_eq!(blocked(mage, magic, "spellcasting"), None);
    // Q7a: adepts and mystic adepts assense only with Astral Perception.
    let perceiving = "power = [{ id = \"astral-perception\" }]";
    for kind in ["adept", "mystic-adept"] {
        let kind = format!("type = \"{kind}\"");
        assert!(blocked(&kind, magic, "assensing").is_some());
        let with = format!("{kind}\n{perceiving}");
        assert_eq!(blocked(&with, magic, "assensing"), None);
    }

    let report = priority_report(
        &rules,
        &[("athletics = 2\n", "athletics = 2\nsorcery = 1\n")],
    );
    assert!(
        report
            .errors
            .contains(&"skill group `sorcery`: not available to mundanes".to_owned())
    );
}

#[test]
fn incompetent_skill_group() {
    let rules = rules();
    let incompetent = |pick: &str, skills: &str| {
        let text = format!("{PRIORITY}{skills}\n[[quality]]\nid = \"incompetent\"\n{pick}\n");
        Character::from_toml(&text).unwrap()
    };
    let errors = |c: &Character| -> Vec<String> {
        let mut errors = c.check(&rules);
        errors.extend(c.creation_report(&rules).errors);
        errors.retain(|e| e.contains("group") || e.contains("ruled out"));
        errors
    };

    // Unaware: no defaulting, not even for a defaultable member.
    let c = incompetent("group = \"electronics\"", "");
    assert_eq!(errors(&c), Vec::<String>::new());
    assert!(
        incompetent("", "")
            .dice_pool(&rules, "computer", None)
            .is_some()
    );
    assert!(c.dice_pool(&rules, "computer", None).is_none());
    assert!(c.dice_pool(&rules, "pistols", None).is_some());
    let computer = rules.skills.iter().find(|s| s.id == "computer").unwrap();
    assert!(!c.skill_available(&rules, computer));

    let c = incompetent(
        "group = \"electronics\"",
        "\n[[skill]]\nid = \"computer\"\nrating = 1\n",
    );
    assert_eq!(errors(&c), ["skill `computer`: ruled out by `incompetent`"]);
    let c = incompetent("group = \"athletics\"", "");
    assert_eq!(
        errors(&c),
        ["skill group `athletics`: ruled out by `incompetent`"]
    );
    let c = incompetent("group = \"sorcery\"", "");
    assert_eq!(
        errors(&c),
        ["quality `incompetent`: skill group `sorcery` not available to mundanes"]
    );

    for (pick, message) in [
        ("", "needs a skill group"),
        ("group = \"nope\"", "unknown skill group `nope`"),
    ] {
        assert!(
            errors(&incompetent(pick, ""))
                .iter()
                .any(|e| e.ends_with(message)),
            "{message}"
        );
    }
    let text = format!("{PRIORITY}\n[[quality]]\nid = \"lucky\"\ngroup = \"electronics\"\n");
    let lucky = Character::from_toml(&text).unwrap();
    assert!(
        errors(&lucky)
            .iter()
            .any(|e| e.ends_with("takes no skill group"))
    );
}

#[test]
fn uncouth_and_uneducated() {
    let rules = rules();
    let with = |base: &str, extra: &str, quality: &str| {
        let text = format!("{base}{extra}\n[[quality]]\nid = \"{quality}\"\n");
        Character::from_toml(&text).unwrap()
    };
    let skill_points = |c: &Character| {
        let pools = c.pools(&rules);
        let pool = pools.iter().find(|p| p.name == "skill points").unwrap();
        pool.used
    };

    // Uncouth: Social ranks cost double skill points (etiquette, con 6 each),
    // the Combat spec point does not.
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let uncouth = with(PRIORITY, "", "uncouth");
    assert_eq!(skill_points(&kyra), 36);
    assert_eq!(skill_points(&uncouth), 48);
    assert!(kyra.dice_pool(&rules, "intimidation", None).is_some());
    assert!(uncouth.dice_pool(&rules, "intimidation", None).is_none());
    assert!(
        uncouth
            .situational_dice(&rules)
            .contains(&("resisting-impulsive-acts".to_owned(), -2))
    );
    let acting = PRIORITY.replace("stealth = 3", "acting = 3");
    let errors = with(&acting, "", "uncouth").creation_report(&rules).errors;
    assert!(errors.contains(&"skill group `acting`: ruled out by `uncouth`".to_owned()));
    let acting =
        |c: &Character| ["athletics", "acting", "influence"].map(|g| c.group_available(&rules, g));
    assert_eq!(acting(&uncouth), [true, false, false]);

    // Point-buy: Acting all at 1 is a group (5) without Uncouth; with it only
    // single ranks at double Karma (3 x 2 x 2).
    let members = "\n[[skill]]\nid = \"con\"\nrating = 1\n\n[[skill]]\nid = \"impersonation\"\nrating = 1\n\n[[skill]]\nid = \"performance\"\nrating = 1\n";
    let brick = Character::from_toml(BRICK)
        .unwrap()
        .karma(&rules)
        .active_skills;
    let plain = with(BRICK, members, "lucky").karma(&rules).active_skills;
    assert_eq!(plain - brick, 5);
    let doubled = with(BRICK, members, "uncouth").karma(&rules).active_skills;
    assert_eq!(doubled - brick, 12);

    // Uneducated: double Karma for Technical ranks and specializations and
    // academic/professional knowledge; Outdoors counts as Technical through
    // Navigation, so its group costs 10 and single ranks (2 x 2 + 2 + 2) win.
    let uneducated = |extra: &str| with(BRICK, extra, "uneducated").karma(&rules);
    let computer = "\n[[skill]]\nid = \"computer\"\nrating = 2\nspecializations = [\"hacking\"]\n";
    let karma = uneducated(computer);
    assert_eq!(karma.active_skills - brick, 12);
    assert_eq!(karma.specializations, 14 + 14);
    let academic = "\n[[knowledge]]\nname = \"Chemistry\"\nkind = \"academic\"\nrating = 2\n";
    assert_eq!(uneducated(academic).knowledge, 6 + 6);
    let outdoors = "\n[[skill]]\nid = \"navigation\"\nrating = 1\n\n[[skill]]\nid = \"survival\"\nrating = 1\n\n[[skill]]\nid = \"tracking\"\nrating = 1\n";
    assert_eq!(
        with(BRICK, outdoors, "lucky").karma(&rules).active_skills - brick,
        5
    );
    assert_eq!(uneducated(outdoors).active_skills - brick, 8);
    assert!(
        with(BRICK, "", "uneducated")
            .dice_pool(&rules, "computer", None)
            .is_none()
    );

    // Converting spends double points on Social ranks and never overspends.
    let con = "\n[[skill]]\nid = \"con\"\nrating = 6\n";
    let text = format!("{BRICK}{con}\n[[quality]]\nid = \"uncouth\"\n");
    let c = converted(&rules, &text, false);
    let pools = c.pools(&rules);
    let pool = pools.iter().find(|p| p.name == "skill points").unwrap();
    assert!(pool.used <= pool.available, "{pool:?}");
    assert!(c.skills.iter().any(|p| p.id == "con" && p.points > 0));
}

#[test]
fn creation_contact_limit() {
    let rules = rules();
    assert_creation(
        &rules,
        "loyalty = 2",
        "loyalty = 4",
        "contact `Fixer`: more than 7 Karma",
    );
    assert_eq!(
        creation_errors(&rules, "loyalty = 2", "loyalty = 3"),
        Vec::<String>::new()
    );
}

#[test]
fn creation_point_buy_has_no_level() {
    let text = POINT_BUY.replace(
        "method = \"point-buy\"",
        "method = \"point-buy\"\nlevel = \"street\"",
    );
    let errors = Character::from_toml(&text)
        .unwrap()
        .creation_report(&rules())
        .errors;
    assert_eq!(errors, ["point-buy has no play levels"]);
}

#[test]
fn creation_quality_caps() {
    let rules = rules();
    assert_creation(
        &rules,
        "id = \"exceptional-attribute\"",
        "id = \"lucky\"\n\n[[quality]]\nid = \"exceptional-attribute\"",
        "positive qualities: 26 Karma, at most 25",
    );
    let allergy = "severity = \"mild\"";
    assert_eq!(
        creation_errors(&rules, allergy, "severity = \"extreme\""),
        Vec::<String>::new()
    );
    assert_creation(
        &rules,
        "severity = \"mild\"",
        "severity = \"extreme\"\n\n[[quality]]\nid = \"combat-paralysis\"",
        "negative qualities: 37 Karma, at most 25",
    );
}

#[test]
fn creation_point_buy_budgets() {
    let rules = rules();
    let report = |text: &str| Character::from_toml(text).unwrap().creation_report(&rules);
    // karma_point_buy's lines, contacts less CHA 1 x 3:
    // 90 + 75 + 93 + 14 + 6 + 3 + 14 - 10 = 285.
    assert_eq!(
        report(BRICK),
        CreationReport {
            errors: vec![],
            warnings: vec![
                "free knowledge points: 4 unspent".to_owned(),
                "Karma: 515 unspent, lost after creation".to_owned(),
            ],
        }
    );

    // Seattle gangs from 3 free points: knowledge 6 -> 0 Karma.
    let gangs = "kind = \"street\"\nrating = 3";
    let free = BRICK.replace(gangs, &format!("{gangs}\npoints = 3"));
    assert_eq!(
        report(&free).warnings,
        [
            "free knowledge points: 1 unspent",
            "Karma: 521 unspent, lost after creation"
        ]
    );
    let over = BRICK.replace(gangs, "kind = \"street\"\nrating = 5\npoints = 5");
    assert_eq!(
        report(&over).errors,
        ["free knowledge points: 5 spent, 4 available"]
    );

    // + 5 x 93 attribute ranks (Str 6-9 30, Bod 8-9 17, Rea 2-5 14, Wil 2-5 14,
    // Edg 3-6 18), Agi 2-4 45 and a 5 Karma contact = 515.
    let full = BRICK
        .replace("body = 7", "body = 9")
        .replace("agility = 1", "agility = 4")
        .replace("reaction = 1", "reaction = 5")
        .replace("strength = 5", "strength = 9")
        .replace("willpower = 1", "willpower = 5")
        .replace("edge = 2", "edge = 6")
        .replace(
            "[[quality]]\nid = \"high",
            "[[contact]]\nname = \"Bartender\"\nconnection = 3\nloyalty = 2\n\n[[quality]]\nid = \"high",
        );
    assert_eq!(
        report(&full),
        CreationReport {
            errors: vec![],
            warnings: vec!["free knowledge points: 4 unspent".to_owned()],
        }
    );
    let one_over = full.replace("loyalty = 2\n\n[[quality]]", "loyalty = 3\n\n[[quality]]");
    assert_eq!(
        report(&one_over).errors,
        ["Karma: 801 spent, 800 available"]
    );
}

#[test]
fn creation_priority_letters() {
    let rules = rules();
    assert_creation(
        &rules,
        "skills = \"B\"",
        "skills = \"A\"",
        "priority A: chosen more than once",
    );
    assert_creation(
        &rules,
        "metatype = \"C\"",
        "metatype = \"E\"",
        "metatype `elf`: not available at priority E",
    );
}

/// `PRIORITY` as an adept at magic B with `magic`, skills dropped to E.
fn adept_report(rules: &Rules, magic: &str, edits: &[(&str, &str)]) -> CreationReport {
    let mut text = magical(PRIORITY, "type = \"adept\"", &format!("magic = {magic}\n"))
        .replacen("magic = \"E\"", "magic = \"B\"", 1)
        .replacen("skills = \"B\"", "skills = \"E\"", 1);
    for (from, to) in edits {
        assert!(text.contains(from), "no `{from}` in the fixture");
        text = text.replacen(from, to, 1);
    }
    Character::from_toml(&text).unwrap().creation_report(rules)
}

#[test]
fn creation_magic_priority() {
    let rules = rules();
    let magic_errors = |report: CreationReport| -> Vec<String> {
        let magic = |e: &&String| e.contains("Magic") || e.contains("magic");
        report.errors.iter().filter(magic).cloned().collect()
    };
    assert_eq!(
        magic_errors(adept_report(&rules, "6", &[])),
        Vec::<String>::new()
    );
    assert_eq!(
        magic_errors(adept_report(&rules, "7", &[])),
        ["Magic: above maximum 6"]
    );
    let exceptional = [("attribute = \"agility\"", "attribute = \"magic\"")];
    assert_eq!(
        magic_errors(adept_report(&rules, "7", &exceptional)),
        Vec::<String>::new()
    );
    assert_eq!(
        magic_errors(adept_report(&rules, "5", &[])),
        ["Magic: below starting rating 6"]
    );
    // Magic at its maximum does not count toward the one-at-maximum rule.
    let agility_max = [("agility = 6", "agility = 7")];
    let report = adept_report(&rules, "6", &agility_max);
    assert!(!report.errors.iter().any(|e| e.contains("natural maximum")));
    assert_eq!(
        magic_errors(adept_report(
            &rules,
            "6",
            &[("magic = \"B\"", "magic = \"E\"")]
        )),
        ["magic type `adept`: not available at priority E"]
    );
    // Only the free ranks: a magic rating at its start costs nothing.
    let text = magical(PRIORITY, "type = \"adept\"", "magic = 6\n").replacen(
        "magic = \"E\"",
        "magic = \"B\"",
        1,
    );
    let character = Character::from_toml(&text).unwrap();
    assert_eq!(character.attribute_karma(&rules, Attribute::Magic), 0);

    let mundane = priority_report(&rules, &[("magic = \"E\"", "magic = \"D\"")]);
    assert!(
        mundane
            .warnings
            .contains(&"magic priority D: no magic type chosen".to_owned()),
        "{mundane:#?}"
    );
}

#[test]
fn check_spell_picks() {
    let rules = rules();
    let errors = |spells: &str| {
        let magic = format!("type = \"magician\"\n{spells}");
        let text = magical(PRIORITY, &magic, "magic = 2\n");
        let mut e = Character::from_toml(&text).unwrap().check(&rules);
        e.retain(|e| {
            ["spell", "ritual", "preparation"]
                .iter()
                .any(|w| e.contains(w))
        });
        e
    };
    assert!(
        errors("spell = [{ id = \"fireball\" }, { id = \"detect-object\", detail = \"guns\" }]")
            .is_empty()
    );
    assert_eq!(
        errors(
            "spell = [{ id = \"nope\" }, { id = \"fireball\" }, { id = \"fireball\" }, { id = \"fireball\", detail = \"x\" }]"
        ),
        [
            "unknown spell `nope`",
            "spell `fireball`: listed twice",
            "spell `fireball`: takes no version",
        ]
    );
    assert_eq!(
        errors(
            "preparation = [{ id = \"increase-attribute\" }, { id = \"increase-attribute\", attribute = \"edge\" }, { id = \"detect-object\", detail = \" \" }]"
        ),
        [
            "preparation `increase-attribute`: needs a physical or mental `attribute`",
            "preparation `increase-attribute`: needs a physical or mental `attribute`",
            "preparation `detect-object`: needs a `detail`",
        ]
    );
    // The same spell as a spell and as a preparation, and per version.
    assert!(
        errors(
            "spell = [{ id = \"heal\" }, { id = \"increase-attribute\", attribute = \"body\" }, { id = \"increase-attribute\", attribute = \"logic\" }]\npreparation = [{ id = \"heal\" }]"
        )
        .is_empty()
    );
    assert_eq!(
        errors("ritual = [{ id = \"ward\" }, { id = \"ward\" }, { id = \"nope\" }]"),
        ["ritual `ward`: listed twice", "unknown ritual `nope`"]
    );
}

#[test]
fn check_power_picks() {
    let rules = rules();
    let errors = |powers: &str| {
        let magic = format!("type = \"adept\"\npower = [{powers}]");
        let text = magical(BRICK, &magic, "magic = 6\n");
        let mut e = Character::from_toml(&text).unwrap().check(&rules);
        e.retain(|e| e.contains("power"));
        e
    };
    let fine = [
        r#"{ id = "astral-perception" }"#,
        r#"{ id = "improved-reflexes", level = 3 }"#,
        r#"{ id = "critical-strike", skill = "blades" }"#,
        r#"{ id = "critical-strike", skill = "exotic-melee-weapon", detail = "Whip" }"#,
        r#"{ id = "enhanced-accuracy", skill = "throwing-weapons" }"#,
        r#"{ id = "improved-ability", skill = "pistols", level = 1 }"#,
        r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }"#,
        r#"{ id = "improved-physical-attribute", attribute = "agility", level = 1 }"#,
        r#"{ id = "improved-potential", limit = "physical", level = 1 }"#,
        r#"{ id = "improved-sense", detail = "Direction Sense" }"#,
    ];
    assert_eq!(errors(&fine.join(", ")), Vec::<String>::new());
    let cases = [
        (r#"{ id = "nope" }"#, "unknown power `nope`"),
        (
            r#"{ id = "astral-perception", level = 1 }"#,
            "takes no level",
        ),
        (r#"{ id = "combat-sense" }"#, "needs a level"),
        (r#"{ id = "combat-sense", level = 0 }"#, "needs a level"),
        (
            r#"{ id = "improved-reflexes", level = 4 }"#,
            "needs a level from 1 to 3",
        ),
        (
            r#"{ id = "astral-perception", limit = "social" }"#,
            "takes no choice",
        ),
        (
            r#"{ id = "critical-strike", skill = "pistols" }"#,
            "skill `pistols` not allowed",
        ),
        (
            r#"{ id = "enhanced-accuracy", skill = "unarmed-combat" }"#,
            "not allowed",
        ),
        (
            r#"{ id = "critical-strike", skill = "exotic-melee-weapon" }"#,
            "needs a detail",
        ),
        (
            r#"{ id = "critical-strike", skill = "blades", detail = "x" }"#,
            "takes no detail",
        ),
        (
            r#"{ id = "critical-strike", skill = "nah" }"#,
            "unknown skill `nah`",
        ),
        (
            r#"{ id = "critical-strike", limit = "social" }"#,
            "needs a `skill`",
        ),
        (
            r#"{ id = "attribute-boost", attribute = "logic", level = 1 }"#,
            "Physical",
        ),
        (
            r#"{ id = "improved-potential", level = 1 }"#,
            "needs a `limit`",
        ),
        (
            r#"{ id = "improved-sense", detail = " " }"#,
            "needs a `detail`",
        ),
    ];
    for (power, error) in cases {
        let e = errors(power);
        assert!(e.len() == 1 && e[0].contains(error), "{power}: {e:?}");
    }
    // Q5: once per attribute; levels don't make it a different pick.
    let twice = r#"{ id = "improved-physical-attribute", attribute = "body", level = 1 }, { id = "improved-physical-attribute", attribute = "body", level = 2 }"#;
    assert_eq!(
        errors(twice),
        ["power `improved-physical-attribute`: listed twice"]
    );
}

#[test]
fn power_effects() {
    let mut rules = rules();
    // Bought once: counts as level 1.
    let astral = rules
        .adept_powers
        .iter_mut()
        .find(|p| p.id == "astral-perception");
    astral.unwrap().effects.push(Effect::Dice {
        pool: Some(PoolTarget::Test(Test::Defense)),
        by: Amount::PerLevel { per_level: 1 },
        when: None,
    });
    let powers = r#"{ id = "improved-ability", skill = "pistols", level = 2 }, { id = "combat-sense", level = 3 }, { id = "astral-perception" }, { id = "improved-potential", limit = "mental", level = 2 }"#;
    let magic = format!("type = \"adept\"\npower = [{powers}]");
    let brick = Character::from_toml(&magical(BRICK, &magic, "magic = 6\n")).unwrap();
    let plain = Character::from_toml(BRICK).unwrap();
    assert_eq!(brick.check(&rules), Vec::<String>::new());
    let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier;
    assert_eq!(pistols(&brick) - pistols(&plain), 2);
    let defense = brick.test_pool(&rules, Test::Defense);
    let (rea, int) = (Attribute::Reaction, Attribute::Intuition);
    let sum = i32::from(brick.attribute(rea) + brick.attribute(int));
    assert_eq!((defense.base, defense.modifier), (sum, 4));
    let (after, before) = (brick.derived(&rules), plain.derived(&rules));
    assert_eq!(after.mental_limit, before.mental_limit + 2);
    assert_eq!(after.physical_limit, before.physical_limit);
    let tolerant = format!(
        "{}\n[[quality]]\nid = \"high-pain-tolerance\"\nrating = 1\n",
        magical(
            BRICK,
            "type = \"adept\"\npower = [{ id = \"pain-resistance\", level = 1 }]",
            "magic = 6\n"
        )
    );
    let errors = Character::from_toml(&tolerant)
        .unwrap()
        .creation_report(&rules)
        .errors;
    assert!(errors.contains(&"quality `high-pain-tolerance`: requirements not met".to_owned()));
}

#[test]
fn creation_powers() {
    let rules = rules();
    // Brick (point-buy troll): Pistols 5.
    let character = |magic: &str, rating: u8| {
        let text = magical(BRICK, magic, &format!("magic = {rating}\n"));
        Character::from_toml(&text).unwrap()
    };
    let report = |c: &Character| {
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let r = c.creation_report(&rules);
        let lines = r.errors.into_iter().chain(r.warnings);
        lines.filter(|l| l.contains("ower")).collect::<Vec<_>>()
    };
    let adept =
        |powers: &str, rating| character(&format!("type = \"adept\"\npower = [{powers}]"), rating);
    // 1.5 + 0.5 + 0.25 x 2 = 2.5 of Magic 3.
    let some = r#"{ id = "improved-reflexes", level = 1 }, { id = "critical-strike", skill = "blades" }, { id = "danger-sense", level = 2 }"#;
    let a = adept(some, 3);
    assert_eq!(a.power_points(&rules), (2.5, 3.0));
    assert_eq!(report(&a), ["Power Points: 0.5 unspent"]);
    assert_eq!(
        report(&adept(some, 2)),
        ["Power Points: 2.5 spent, 2 available"]
    );
    assert_eq!(
        report(&adept(r#"{ id = "danger-sense", level = 4 }"#, 3)),
        [
            "power `danger-sense`: level 4, at most Magic 3",
            "Power Points: 2 unspent",
        ]
    );
    // Q3: Pistols 5 allows at most ceil(7.5) - 5 = 3 levels.
    assert_eq!(
        report(&adept(
            r#"{ id = "improved-ability", skill = "pistols", level = 4 }"#,
            6
        )),
        [
            "power `improved-ability`: level 4, at most 3 for `pistols` rated 5",
            "Power Points: 4 unspent",
        ]
    );

    let mystic =
        |rest: &str, rating| character(&format!("type = \"mystic-adept\"\n{rest}"), rating);
    let m = mystic(
        "power-points = 2\npower = [{ id = \"astral-perception\" }]",
        3,
    );
    assert_eq!(m.karma(&rules).power_points, 10);
    assert_eq!(report(&m), ["Power Points: 1 unspent"]);
    assert_eq!(
        report(&mystic("power-points = 4", 3)),
        [
            "power points: 4, at most Magic 3",
            "Power Points: 4 unspent"
        ]
    );
    assert_eq!(
        report(&character("type = \"adept\"\npower-points = 1", 1)),
        [
            "power-points: only mystic adepts buy Power Points",
            "Power Points: 1 unspent",
        ]
    );
    assert_eq!(
        report(&character(
            "type = \"magician\"\npower = [{ id = \"astral-perception\" }]",
            1
        )),
        [
            "adept powers: not available to magician",
            "Power Points: 1 spent, 0 available",
        ]
    );
}

#[test]
fn creation_spells() {
    let rules = rules();
    // Magician at B: Magic 4, 7 free spells, at most 8 (Magic x 2).
    let character = |magic: &str| {
        let text =
            magical(PRIORITY, magic, "magic = 4\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
        Character::from_toml(&text).unwrap()
    };
    let spells = |n: usize| {
        let ids = [
            "fireball", "heal", "manabolt", "punch", "clout", "blast", "stunbolt",
        ];
        let list: Vec<_> = ids
            .iter()
            .take(n)
            .map(|i| format!("{{ id = \"{i}\" }}"))
            .collect();
        format!("spell = [{}]", list.join(", "))
    };
    let report = |c: &Character| {
        let r = c.creation_report(&rules);
        let lines = r.errors.into_iter().chain(r.warnings);
        lines
            .filter(|l| {
                ["spell", "ritual", "preparation"]
                    .iter()
                    .any(|w| l.contains(w))
            })
            .collect::<Vec<_>>()
    };
    let magician = |rest: &str| {
        character(&format!(
            "type = \"magician\"\nfree-skills = [\"pistols\"]\n{rest}"
        ))
    };
    let seven = magician(&spells(7));
    assert!(report(&seven).is_empty(), "{:?}", report(&seven));
    assert_eq!(seven.karma(&rules).spells, 0);
    assert_eq!(report(&magician(&spells(5))), ["5 of 7 free spells chosen"]);
    // Two beyond the free seven, 5 Karma each; nine is over the cap.
    let nine = magician(&format!(
        "{}\npreparation = [{{ id = \"heal\" }}]\nritual = [{{ id = \"ward\" }}]",
        spells(7)
    ));
    assert_eq!(nine.karma(&rules).spells, 10);
    assert_eq!(
        report(&nine),
        ["spells, rituals and preparations: 9, at most 8"]
    );

    let aspected = |aspect: &str, rest: &str| {
        character(&format!(
            "type = \"aspected-magician\"\naspect = \"{aspect}\"\n{rest}"
        ))
    };
    assert!(
        report(&aspected(
            "sorcery",
            "spell = [{ id = \"heal\" }]\nritual = [{ id = \"ward\" }]"
        ))
        .is_empty()
    );
    assert_eq!(
        report(&aspected("sorcery", "preparation = [{ id = \"heal\" }]")),
        ["preparations: skill `alchemy` not available to aspected-magician"]
    );
    assert_eq!(
        report(&aspected(
            "enchanting",
            "spell = [{ id = \"heal\" }]\nritual = [{ id = \"ward\" }]"
        )),
        [
            "spells: skill `spellcasting` not available to aspected-magician",
            "rituals: skill `ritual-spellcasting` not available to aspected-magician",
        ]
    );

    // Point-buy: no free spells.
    let text = magical(
        BRICK,
        "type = \"magician\"\nspell = [{ id = \"heal\" }]",
        "magic = 1\n",
    );
    let point_buy = Character::from_toml(&text).unwrap();
    assert_eq!(point_buy.karma(&rules).spells, 5);
    assert!(report(&point_buy).is_empty(), "{:?}", report(&point_buy));
}

#[test]
fn creation_free_skills() {
    let rules = rules();
    let character = |magic: &str, attributes: &str, edits: &[(&str, &str)]| {
        let mut text =
            magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1);
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&text).unwrap()
    };
    let free = |c: Character| {
        let report = c.creation_report(&rules);
        let lines = report.errors.into_iter().chain(report.warnings);
        lines
            .filter(|l| l.contains("free skill"))
            .collect::<Vec<_>>()
    };
    let adept = |skills: &str| format!("type = \"adept\"\nfree-skills = {skills}");
    let six = "magic = 6\n";
    assert_eq!(
        free(character(&adept("[\"pistols\"]"), six, &[])),
        Vec::<String>::new()
    );
    assert_eq!(
        free(character(&adept("[]"), six, &[])),
        ["magic type `adept`: 0 of 1 free skills chosen"]
    );
    assert_eq!(
        free(character(&adept("[\"pistols\", \"perception\"]"), six, &[])),
        ["magic type `adept`: 2 free skills, at most 1"]
    );
    // Ranks 5-6 above the free 4 with Karma: 2 x (5 + 6).
    let karma = character(
        &adept("[\"pistols\"]"),
        six,
        &[("rating = 6\npoints = 6", "rating = 6")],
    )
    .karma(&rules);
    assert_eq!(karma.active_skills, 22);

    let magician = "type = \"magician\"\nfree-skills = [\"pistols\"]";
    assert_eq!(
        free(character(magician, "magic = 4\n", &[])),
        [
            "free skill `pistols`: not allowed for magic type `magician`",
            "magic type `magician`: 1 of 2 free skills chosen",
        ]
    );
    let techno = "type = \"technomancer\"\nfree-skills = [\"hacking\", \"pistols\"]";
    let hacking = "[[skill]]\nid = \"hacking\"\nrating = 4\n\n[[skill]]\nid = \"pistols\"";
    assert_eq!(
        free(character(
            techno,
            "resonance = 4\n",
            &[("[[skill]]\nid = \"pistols\"", hacking)]
        )),
        [
            "free skill `pistols`: not allowed for magic type `technomancer`",
            "magic type `technomancer`: 2 of 3 free skills chosen",
        ]
    );

    // Aspected at B: the aspect group at 4; group points count above it.
    let aspected = "type = \"aspected-magician\"\naspect = \"sorcery\"";
    let c = character(aspected, "magic = 5\n", &[]);
    assert_eq!(c.skill_rating(&rules, "spellcasting", None), 4);
    let group_points = |c: Character| {
        let pools = c.pools(&rules);
        pools
            .into_iter()
            .find(|p| p.name == "skill group points")
            .unwrap()
            .used
    };
    assert_eq!(group_points(c), 5);
    let sorcery = ("stealth = 3", "stealth = 3\nsorcery = 5");
    assert_eq!(
        group_points(character(aspected, "magic = 5\n", &[sorcery])),
        6
    );
    let below = ("stealth = 3", "stealth = 3\nsorcery = 2");
    assert_eq!(
        character(aspected, "magic = 5\n", &[below]).check(&rules),
        ["skill group `sorcery`: below its free rating 4"]
    );
    let raised = (
        "[[skill]]\nid = \"pistols\"",
        "[[skill]]\nid = \"spellcasting\"\nrating = 5\npoints = 1\n\n[[skill]]\nid = \"pistols\"",
    );
    let report = character(aspected, "magic = 5\n", &[raised]).creation_report(&rules);
    assert!(
        report.errors.contains(
            &"skill `spellcasting`: points can't raise the bought group `sorcery`".to_owned()
        ),
        "{report:#?}"
    );
}

#[test]
fn free_skill_allowed_filters() {
    let rules = rules();
    let allowed = |magic: &str, attributes: &str, extra: &str, ids: &[&str]| {
        let text =
            magical(PRIORITY, magic, attributes).replacen("magic = \"E\"", "magic = \"B\"", 1)
                + extra;
        let c = Character::from_toml(&text).unwrap();
        ids.iter()
            .map(|id| c.free_skill_allowed(&rules, id))
            .collect::<Vec<_>>()
    };
    let ids = ["pistols", "spellcasting", "summoning", "nonexistent"];
    // Any active skill, but adepts can't take Spellcasting.
    assert_eq!(
        allowed("type = \"adept\"", "magic = 6\n", "", &ids),
        [true, false, false, false]
    );
    // Full: one of one chosen.
    let adept = "type = \"adept\"\nfree-skills = [\"pistols\"]";
    assert_eq!(
        allowed(adept, "magic = 6\n", "", &ids),
        [false, false, false, false]
    );
    // Magical only, and not chosen twice.
    let magician = "type = \"magician\"\nfree-skills = [\"spellcasting\"]";
    let spellcasting = "\n[[skill]]\nid = \"spellcasting\"\nrating = 4\n\n";
    assert_eq!(
        allowed(magician, "magic = 4\n", spellcasting, &ids),
        [false, false, true, false]
    );
    // Aspected magicians get a group, not skills.
    let aspected = "type = \"aspected-magician\"\naspect = \"sorcery\"";
    assert_eq!(
        allowed(aspected, "magic = 5\n", "", &ids),
        [false, false, false, false]
    );
}

#[test]
fn creation_technomancer_point_buy() {
    let rules = rules();
    let techno = |resonance: &str| {
        let text = magical(
            BRICK,
            "type = \"technomancer\"",
            &format!("resonance = {resonance}\n"),
        );
        Character::from_toml(&text).unwrap()
    };
    let character = techno("3");
    assert_eq!(character.check(&rules), Vec::<String>::new());
    let karma = character.karma(&rules);
    // Resonance 1 -> 3: 5 x (2 + 3).
    assert_eq!((karma.magic_type, karma.attributes), (15, 75 + 25));
    assert_eq!(
        character.creation_report(&rules),
        CreationReport {
            errors: vec![],
            warnings: vec![
                "free knowledge points: 4 unspent".to_owned(),
                "Karma: 475 unspent, lost after creation".to_owned(),
            ],
        }
    );
    assert_eq!(
        techno("7").creation_report(&rules).errors,
        ["Resonance: above maximum 6"]
    );
    assert_eq!(
        techno("0").creation_report(&rules).errors,
        ["Resonance: below starting rating 1"]
    );
}

#[test]
fn creation_sum_to_ten() {
    let rules = rules();
    let report = |from: &str, to: &str| {
        let text = PRIORITY
            .replacen("method = \"priority\"", "method = \"sum-to-ten\"", 1)
            .replacen(from, to, 1);
        Character::from_toml(&text).unwrap().creation_report(&rules)
    };
    // C A E B D = 2 + 4 + 0 + 3 + 1.
    assert_eq!(report("", ""), CreationReport::default());
    assert_eq!(
        report("resources = \"D\"", "resources = \"C\"").errors,
        ["Sum to Ten: 11 points spent, 10 available"]
    );
    // Letters repeat freely: C A E B E = 9.
    let repeated = report("resources = \"D\"", "resources = \"E\"");
    assert_eq!(
        repeated,
        CreationReport {
            errors: vec![],
            warnings: vec!["Sum to Ten: 1 points unspent".to_owned()],
        }
    );
}

#[test]
fn creation_priority_pools() {
    let rules = rules();
    let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
    let errors = |edits: &[(&str, &str)]| report(edits).errors;
    let unarmed = "id = \"unarmed-combat\"\nrating = 5\npoints = 5";
    let unarmed_4 = "id = \"unarmed-combat\"\nrating = 4\npoints = 4";
    let gangs = "rating = 4\npoints = 4";

    // Elf at metatype C: 3 special attribute points.
    assert_eq!(
        report(&[
            ("charisma = 4\nedge = 4", "charisma = 4\nedge = 2"),
            ("edge = 3\n", "edge = 1\n"),
        ]),
        CreationReport {
            errors: vec![],
            warnings: vec!["special attribute points: 2 unspent".to_owned()],
        }
    );
    assert_eq!(
        errors(&[
            ("charisma = 4\nedge = 4", "charisma = 4\nedge = 5"),
            ("edge = 3\n", "edge = 4\n"),
        ]),
        ["special attribute points: 4 spent, 3 available"]
    );
    assert_eq!(
        errors(&[
            ("charisma = 4\nedge = 4", "charisma = 3\nedge = 4"),
            ("charisma = 1\n", ""),
        ]),
        ["attribute points: 23 spent, 24 available"]
    );
    assert_eq!(
        errors(&[(unarmed, unarmed_4)]),
        ["skill points: 35 spent, 36 available"]
    );
    assert_eq!(
        errors(&[("stealth = 3", "stealth = 2")]),
        ["skill group points: 4 spent, 5 available"]
    );

    // Free knowledge points (INT 5 + LOG 3) x 2 = 16; more come from skill points.
    assert_eq!(
        report(&[(gangs, "rating = 5\npoints = 5"), (unarmed, unarmed_4)]),
        CreationReport::default()
    );
    assert_eq!(
        errors(&[(gangs, "rating = 5\npoints = 5")]),
        ["skill points: 37 spent, 36 available"]
    );
    assert_eq!(
        report(&[(
            "rating = 6\npoints = 6\n\n[[contact]]",
            "rating = 5\npoints = 5\n\n[[contact]]"
        )])
        .warnings,
        ["free knowledge points: 1 unspent"]
    );

    // Core p.88-89: a bought group is not broken with points.
    let gymnastics = |pick: &str| {
        errors(&[
            (unarmed, unarmed_4),
            (
                "[[knowledge]]",
                &format!("[[skill]]\nid = \"gymnastics\"\n{pick}\n\n[[knowledge]]"),
            ),
        ])
    };
    let broken = ["skill `gymnastics`: points can't raise the bought group `athletics`"];
    assert_eq!(gymnastics("rating = 3\npoints = 1"), broken);
    assert_eq!(
        gymnastics("rating = 2\ncustom-specializations = [\"Parkour\"]\nspecialization-points = 1"),
        broken
    );
}

#[test]
fn creation_priority_karma() {
    let rules = rules();
    let report = |edits: &[(&str, &str)]| priority_report(&rules, edits);
    let street = "level = \"street\"\n";
    let exceptional = "id = \"exceptional-attribute\"\nattribute = \"agility\"";
    let contact = "[[quality]]\nid = \"allergy\"";
    let second_contact = "[[contact]]\nname = \"Fence\"\nconnection = 4\nloyalty = 3\n\n[[quality]]\nid = \"allergy\"";

    // Street 13 Karma, spent 7 + 14 - 10 = 11 (contacts 6 within CHA 4 x 3): 2 carry over.
    assert_eq!(report(&[]), CreationReport::default());
    // Standard 25: 14 left.
    assert_eq!(
        report(&[(street, "")]).warnings,
        ["Karma: 14 unspent, only 7 carry over"]
    );
    // First Aid 5 -> 6 for 12 Karma.
    assert_eq!(
        report(&[(
            "id = \"first-aid\"\nrating = 5",
            "id = \"first-aid\"\nrating = 6"
        )])
        .errors,
        ["Karma: 23 spent, 13 available"]
    );
    // Contacts 13: 1 Karma beyond CHA 4 x 3 at street, none beyond x 6 at prime.
    assert_eq!(
        report(&[(contact, second_contact)]),
        CreationReport::default()
    );
    assert_eq!(
        report(&[(contact, second_contact), (street, "level = \"prime\"\n")]).warnings,
        ["Karma: 24 unspent, only 7 carry over"]
    );

    // Street pool: 13 + 25 negative - positive <= 26.
    let allergy = ("severity = \"mild\"", "severity = \"extreme\"");
    assert_eq!(
        report(&[allergy, (exceptional, "id = \"first-impression\"")]).errors,
        ["Karma pool: 27, at most 26 (starting + negative - positive qualities)"]
    );
    assert_eq!(
        report(&[
            allergy,
            (
                exceptional,
                "id = \"human-looking\"\n\n[[quality]]\nid = \"double-jointed\""
            ),
        ])
        .errors,
        Vec::<String>::new()
    );
}

#[test]
fn karma_budget_totals() {
    let rules = rules();
    let budget = |text: &str| Character::from_toml(text).unwrap().karma_budget(&rules);
    // Totals worked by hand in creation_point_buy_budgets / creation_priority_karma.
    assert_eq!(budget(BRICK), (285, 800));
    assert_eq!(budget(PRIORITY), (11, 13));
}

#[test]
fn pools_totals() {
    let rules = rules();
    let pools = |text: &str| -> Vec<_> {
        Character::from_toml(text)
            .unwrap()
            .pools(&rules)
            .into_iter()
            .map(|p| (p.name, p.used, p.available))
            .collect()
    };
    assert_eq!(pools(BRICK), [("free knowledge points", 0, 4)]);
    // Elf at C, attributes A, skills B (Core p.65); (INT 5 + LOG 3) x 2 free.
    assert_eq!(
        pools(PRIORITY),
        [
            ("special attribute points", 3, 3),
            ("attribute points", 24, 24),
            ("skill points", 36, 36),
            ("skill group points", 5, 5),
            ("free knowledge points", 16, 16),
        ]
    );
}

#[test]
fn skill_rating_counts_groups() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    let rating = |id, detail| character.skill_rating(&rules, id, detail);
    assert_eq!(rating("pistols", None), 6);
    assert_eq!(rating("gymnastics", None), 2);
    assert_eq!(rating("exotic-ranged-weapon", Some("Grapple gun")), 1);
    assert_eq!(rating("exotic-ranged-weapon", Some("Bow")), 0);
    assert_eq!(rating("hacking", None), 0);
}

fn effects<'a>(rules: &'a mut Rules, quality: &str) -> &'a mut Vec<Effect> {
    &mut rules
        .qualities
        .iter_mut()
        .find(|q| q.id == quality)
        .unwrap()
        .effects
}

#[test]
fn dice_pool_applies_effects() {
    let mut rules = rules();
    let dice = |pool, by, when: Option<&str>| Effect::Dice {
        pool: Some(pool),
        by: Amount::Flat(by),
        when: when.map(str::to_owned),
    };
    effects(&mut rules, "allergy").clear();
    let pistols = || PoolTarget::Skill(SkillRef::Id("pistols".into()));
    effects(&mut rules, "exceptional-attribute").extend([
        dice(pistols(), 2, None),
        dice(PoolTarget::Attribute(Attribute::Agility), 1, None),
        dice(pistols(), 3, Some("in-darkness")),
    ]);
    // Granted by the elf metatype.
    let perception = PoolTarget::Skill(SkillRef::Id("perception".into()));
    effects(&mut rules, "low-light-vision").push(dice(perception, 1, None));
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let pool = |skill, detail| {
        kyra.dice_pool(&rules, skill, detail)
            .map(|p| (p.base, p.modifier, p.conditional))
    };
    let darkness = vec![("in-darkness".to_owned(), 3)];
    assert_eq!(pool("pistols", None), Some((12, 3, darkness)));
    assert_eq!(pool("perception", None), Some((11, 1, vec![])));
    // Athletics 2 + Agility 6.
    assert_eq!(pool("gymnastics", None), Some((8, 1, vec![])));
    assert_eq!(pool("archery", None), Some((5, 1, vec![])));
    assert_eq!(
        pool("exotic-ranged-weapon", Some("Grapple gun")),
        Some((7, 1, vec![]))
    );
    assert_eq!(pool("exotic-ranged-weapon", Some("Bow")), None);
    assert_eq!(pool("arcana", None), None);
    assert_eq!(pool("no-such-skill", None), None);
}

#[test]
fn test_pool_uses_the_formula() {
    let mut rules = rules();
    let dice = |pool| Effect::Dice {
        pool: Some(pool),
        by: Amount::Flat(1),
        when: None,
    };
    effects(&mut rules, "exceptional-attribute").extend([
        dice(PoolTarget::Test(Test::Memory)),
        dice(PoolTarget::Attribute(Attribute::Charisma)),
    ]);
    let kyra = Character::from_toml(PRIORITY).unwrap();
    let pool = |t| {
        let p = kyra.test_pool(&rules, t);
        (p.base, p.modifier)
    };
    let sum = |t: Test| {
        t.attributes()
            .iter()
            .map(|a| i32::from(kyra.attribute(*a)))
            .sum()
    };
    assert_eq!(pool(Test::Composure), (sum(Test::Composure), 1));
    assert_eq!(pool(Test::JudgeIntentions), (sum(Test::JudgeIntentions), 1));
    assert_eq!(pool(Test::Memory), (sum(Test::Memory), 1));
}

#[test]
fn quality_dice() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let picks = concat!(
        "\n[[quality]]\nid = \"catlike\"\n",
        "\n[[quality]]\nid = \"natural-athlete\"\n",
        "\n[[quality]]\nid = \"photographic-memory\"\n",
        "\n[[quality]]\nid = \"toughness\"\n",
        "\n[[quality]]\nid = \"guts\"\n",
        "\n[[quality]]\nid = \"magic-resistance\"\nrating = 3\n",
    );
    let brick = Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let modifier = |skill| brick.dice_pool(&rules, skill, None).unwrap().modifier;
    assert_eq!(modifier("sneaking"), 2);
    assert_eq!(modifier("running"), 2);
    assert_eq!(modifier("gymnastics"), 2);
    assert_eq!(modifier("escape-artist"), 0);
    assert_eq!(brick.test_pool(&rules, Test::Memory).modifier, 2);
    // Body 7 + troll dermal armor 1, Toughness +1.
    let damage = brick.test_pool(&rules, Test::DamageResistance);
    assert_eq!((damage.base, damage.modifier), (8, 1));
    let mut situational = brick.situational_dice(&rules);
    situational.sort();
    let expected = [("resisting-fear", 2), ("resisting-spells", 3)];
    assert_eq!(situational, expected.map(|(c, n)| (c.to_owned(), n)));

    let dwarf = Character::from_toml(&BRICK.replacen("troll", "dwarf", 1)).unwrap();
    // Body 7 + Willpower 1, dwarf trait +2.
    let toxin = dwarf.test_pool(&rules, Test::ToxinResistance);
    assert_eq!((toxin.base, toxin.modifier), (8, 2));
    let pathogens = [("resisting-pathogens".to_owned(), 2)];
    assert_eq!(dwarf.situational_dice(&rules), pathogens);
}

#[test]
fn conditional_quality_effects() {
    let rules = rules();
    // BRICK has a common, mild allergy.
    let picks = |severity: &str| {
        let picks = "\n[[quality]]\nid = \"juryrigger\"\n\n[[quality]]\nid = \"social-stress\"\n";
        let brick = BRICK.replacen("\"mild\"", &format!("\"{severity}\""), 1);
        Character::from_toml(&format!("{brick}{picks}")).unwrap()
    };
    let pool = |c: &Character, skill| c.dice_pool(&rules, skill, None).unwrap();
    let exposure = |n| vec![("allergen-exposure".to_owned(), n)];
    let attack = |n| ("allergen-attack".to_owned(), n);

    let mild = picks("mild");
    assert_eq!(pool(&mild, "running").conditional, exposure(-2));
    assert_eq!(pool(&mild, "perception").conditional, vec![]);
    let surprise = mild.test_pool(&rules, Test::Surprise);
    assert_eq!(surprise.conditional, exposure(-2));
    // Agility 1 + Body 7.
    assert_eq!(mild.test_pool(&rules, Test::UnsteadyHands).base, 8);
    assert_eq!(mild.situational_dice(&rules), vec![attack(-1)]);
    let armorer = pool(&mild, "armorer");
    let juryrigging = Some("juryrigging".to_owned());
    assert_eq!(armorer.conditional, vec![("juryrigging".to_owned(), 2)]);
    assert_eq!(armorer.threshold, vec![(juryrigging, -1)]);
    assert_eq!(pool(&mild, "leadership").glitch, vec![(None, -1)]);
    assert_eq!(pool(&mild, "negotiation").glitch, vec![]);

    let severe = picks("severe");
    assert_eq!(pool(&severe, "running").conditional, vec![]);
    let mut situational = severe.situational_dice(&rules);
    situational.sort();
    assert_eq!(situational, [attack(-3), exposure(-4).remove(0)]);
}

#[test]
fn karma_part_dice() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick = |resists: &str, category: &str| {
        let picks = format!(
            "\n[[quality]]\nid = \"resistance-to-pathogens-toxins\"\n\
             parts = {{ resists = \"{resists}\" }}\n\
             \n[[quality]]\nid = \"home-ground\"\nparts = {{ category = \"{category}\" }}\n"
        );
        Character::from_toml(&format!("{BRICK}{picks}")).unwrap()
    };
    let toxin = |c: &Character| c.test_pool(&rules, Test::ToxinResistance).modifier;
    let situational = |c: &Character| {
        let mut dice = c.situational_dice(&rules);
        dice.sort();
        dice
    };
    let dice = |pairs: &[(&str, i32)]| -> Vec<(String, i32)> {
        pairs.iter().map(|&(c, n)| (c.to_owned(), n)).collect()
    };

    let both = brick("both", "the-transporter");
    assert_eq!(toxin(&both), 1);
    let expected = dice(&[("chasing-on-home-ground", 2), ("resisting-pathogens", 1)]);
    assert_eq!(situational(&both), expected);
    let sneaking = both.dice_pool(&rules, "sneaking", None).unwrap();
    assert_eq!(sneaking.conditional, dice(&[("evading-on-home-ground", 2)]));

    let toxins = brick("toxins", "astral-acclimation");
    assert_eq!(toxin(&toxins), 1);
    assert_eq!(situational(&toxins), vec![]);
    assert_eq!(toxin(&brick("pathogens", "digital-turf")), 0);
}

#[test]
fn addiction_effects() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick = |severity: &str| {
        let pick =
            format!("\n[[quality]]\nid = \"addiction\"\nparts = {{ severity = \"{severity}\" }}\n");
        Character::from_toml(&format!("{BRICK}{pick}")).unwrap()
    };
    let social = |c: &Character| {
        let etiquette = c.dice_pool(&rules, "etiquette", None).unwrap().modifier;
        let tests = [Test::Composure, Test::JudgeIntentions, Test::Memory];
        (etiquette, tests.map(|t| c.test_pool(&rules, t).modifier))
    };
    let withdrawal = |c: &Character| c.situational_dice(&rules);

    assert_eq!(social(&brick("mild")), (0, [0, 0, 0]));
    assert_eq!(
        withdrawal(&brick("mild")),
        vec![("in-withdrawal".to_owned(), -2)]
    );
    assert_eq!(social(&brick("severe")), (-2, [-2, -2, 0]));
    assert_eq!(social(&brick("burnout")), (-3, [-3, -3, 0]));
    assert_eq!(
        withdrawal(&brick("burnout")),
        vec![("in-withdrawal".to_owned(), -6)]
    );
}

#[test]
fn first_impression_and_combat_paralysis() {
    let mut rules = rules();
    effects(&mut rules, "allergy").clear();
    let brick =
        |id: &str| Character::from_toml(&format!("{BRICK}\n[[quality]]\nid = \"{id}\"\n")).unwrap();

    let first = brick("first-impression");
    let etiquette = first.dice_pool(&rules, "etiquette", None).unwrap();
    assert_eq!(etiquette.modifier, 0);
    assert_eq!(etiquette.conditional, vec![("first-meeting".to_owned(), 2)]);

    let frozen = brick("combat-paralysis");
    let surprise = Character::from_toml(BRICK)
        .unwrap()
        .test_pool(&rules, Test::Surprise);
    assert_eq!(
        frozen.test_pool(&rules, Test::Surprise).modifier,
        surprise.modifier - 3
    );
    let composure = frozen.test_pool(&rules, Test::Composure);
    assert_eq!(composure.modifier, 0);
    assert_eq!(composure.threshold, vec![(Some("in-combat".to_owned()), 1)]);
}

#[test]
fn attribute_max_applies_qualities() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    let max = |c: &Character, a| c.attribute_max(&rules, a);
    assert_eq!(max(&character, Attribute::Agility), Some(8));
    assert_eq!(max(&character, Attribute::Body), Some(6));
    assert_eq!(max(&character, Attribute::Edge), Some(6));
    assert_eq!(max(&character, Attribute::Magic), Some(6));

    let lucky = Character::from_toml(&POINT_BUY.replace("high-pain-tolerance", "lucky")).unwrap();
    assert_eq!(max(&lucky, Attribute::Edge), Some(7));
    assert_eq!(max(&lucky, Attribute::Body), Some(10));
}

#[test]
fn karma_priority_fixture() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    assert_eq!(
        character.karma(&rules),
        Karma {
            metatype: 0,
            magic_type: 0,
            spells: 0,
            power_points: 0,
            attributes: 0,
            active_skills: 0,
            // Perception's, bought with Karma.
            specializations: 7,
            knowledge: 0,
            contacts: 6,
            positive_qualities: 14,
            negative_qualities: 10,
        }
    );

    let addicted = PRIORITY.replace(
        "id = \"allergy\"\ndetail = \"Pollen\"\n\n[quality.parts]\nprevalence = \"common\"\nseverity = \"mild\"",
        "id = \"addiction\"\nparts = { severity = \"burnout\" }",
    );
    let addicted = Character::from_toml(&addicted).unwrap();
    assert_eq!(addicted.karma(&rules).negative_qualities, 25);
}

/// The Firearms group of Core p.129 at creation: group 5, Automatics 6.
const BRICK: &str = r#"name = "Brick"
metatype = "troll"

[creation]
method = "point-buy"

[attributes]
body = 7
agility = 1
reaction = 1
strength = 5
willpower = 1
logic = 1
intuition = 1
charisma = 1
edge = 2

[[skill]]
id = "automatics"
rating = 6
specializations = ["assault-rifles"]

[[skill]]
id = "longarms"
rating = 5

[[skill]]
id = "pistols"
rating = 5
specializations = ["semi-automatics"]

[[skill]]
id = "unarmed-combat"
rating = 2

[[knowledge]]
name = "English"
kind = "language"
native = true

[[knowledge]]
name = "Seattle gangs"
kind = "street"
rating = 3

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "high-pain-tolerance"
rating = 2

[[quality]]
id = "allergy"
parts = { prevalence = "common", severity = "mild" }
"#;

#[test]
fn karma_point_buy() {
    let rules = rules();
    let character = Character::from_toml(BRICK).unwrap();
    assert_eq!(character.check(&rules), Vec::<String>::new());
    assert_eq!(
        character.karma(&rules),
        Karma {
            metatype: 90,
            magic_type: 0,
            spells: 0,
            power_points: 0,
            attributes: 75,
            // Group 5 x (1..=5) = 75, Automatics 12, Unarmed Combat 6.
            active_skills: 93,
            specializations: 14,
            knowledge: 6,
            contacts: 6,
            positive_qualities: 14,
            negative_qualities: 10,
        }
    );
}

#[test]
fn karma_splits_groups_for_point_buy_only() {
    let rules = rules();
    let active = |text: &str| {
        Character::from_toml(text)
            .unwrap()
            .karma(&rules)
            .active_skills
    };
    let no_longarms = BRICK.replace("[[skill]]\nid = \"longarms\"\nrating = 5\n\n", "");
    assert_eq!(active(&no_longarms), 42 + 30 + 6);
    let priority = BRICK.replace(
        "method = \"point-buy\"",
        "method = \"priority\"\npriorities = { metatype = \"A\", attributes = \"B\", magic = \"E\", skills = \"C\", resources = \"D\" }",
    );
    assert_eq!(active(&priority), 42 + 30 + 30 + 6);
}

const EXTRA_SKILLS: &str = "[[skill]]\nid = \"perception\"\nrating = 6\n\n\
    [[skill]]\nid = \"sneaking\"\nrating = 6\n\n\
    [[skill]]\nid = \"gymnastics\"\nrating = 6\n\n[[knowledge]]\nname = \"English\"";

fn converted(rules: &Rules, text: &str, sum_to_ten: bool) -> Character {
    let mut character = Character::from_toml(text).unwrap();
    character.convert_from_point_buy(rules, sum_to_ten);
    assert_eq!(character.check(rules), Vec::<String>::new());
    character
}

fn priorities(letters: [Priority; 4]) -> Priorities {
    let [metatype, attributes, skills, resources] = letters;
    Priorities {
        metatype,
        attributes,
        magic: Priority::E,
        skills,
        resources,
    }
}

fn points(character: &Character) -> Vec<(&str, u8, u8)> {
    let skills = character.skills.iter();
    skills
        .map(|s| (s.id.as_str(), s.points, s.specialization_points))
        .collect()
}

#[test]
fn convert_brick() {
    use Priority::*;
    let rules = rules();
    // Covered Karma: Edge 2 = 10 (troll special points at A only), Body 6-7 = 65
    // (any letter), skills 42 + 30 + 30 + 6 + two specs 14 = 122 (A-D; E's
    // 18 points leave Unarmed Combat, 6). Best 197 with metatype A; on the
    // tie the better Resources letter wins, then the first in A-E order.
    let brick = converted(&rules, BRICK, false);
    let p = priorities([A, C, D, B]);
    assert_eq!(
        brick.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    let attributes = [(Attribute::Body, 2), (Attribute::Edge, 1)];
    assert_eq!(brick.attribute_points, BTreeMap::from(attributes));
    assert!(brick.skill_groups.is_empty());
    let skills = [
        ("automatics", 6, 1),
        ("longarms", 5, 0),
        ("pistols", 5, 1),
        ("unarmed-combat", 2, 0),
    ];
    assert_eq!(points(&brick), skills);
    let karma = brick.karma(&rules);
    assert_eq!(
        karma.attributes + karma.active_skills + karma.specializations,
        0
    );

    // Metatype A costs 4: Resources A needs attributes + skills to cost 2.
    let brick = converted(&rules, BRICK, true);
    let p = priorities([A, D, D, A]);
    assert_eq!(
        brick.creation,
        Creation::SumToTen {
            level: None,
            priorities: p
        }
    );
    assert_eq!(points(&brick), skills);

    // Edge at minimum, 38 skill points: skills A covers all, B loses 6, so
    // skills take A and the troll, at A or B only, takes B.
    let busy = BRICK
        .replace("edge = 2", "edge = 1")
        .replace("[[knowledge]]\nname = \"English\"", EXTRA_SKILLS);
    let busy = converted(&rules, &busy, false);
    let p = priorities([B, D, A, C]);
    assert_eq!(
        busy.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
}

#[test]
fn convert_buys_complete_groups() {
    use Priority::*;
    let rules = rules();
    // Firearms 5/5/5 without specs, 37 skill points: skills B (36 + 5 group
    // points) covers all only with the group, A covers all without it.
    // Metatype A for Edge, so skills B.
    let text = BRICK
        .replace(
            "rating = 6\nspecializations = [\"assault-rifles\"]",
            "rating = 5",
        )
        .replace(
            "rating = 5\nspecializations = [\"semi-automatics\"]",
            "rating = 5",
        )
        .replace(
            "id = \"unarmed-combat\"\nrating = 2",
            "id = \"unarmed-combat\"\nrating = 4",
        )
        .replace("[[knowledge]]\nname = \"English\"", EXTRA_SKILLS);
    let c = converted(&rules, &text, false);
    let p = priorities([A, D, B, C]);
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    assert_eq!(
        c.skill_groups,
        BTreeMap::from([("firearms".to_string(), 5)])
    );
    let skills = [
        ("unarmed-combat", 4, 0),
        ("perception", 6, 0),
        ("sneaking", 6, 0),
        ("gymnastics", 6, 0),
    ];
    assert_eq!(points(&c), skills);
    assert_eq!(c.karma(&rules).active_skills, 0);
}

#[test]
fn convert_picks_magic_letter() {
    use Priority::*;
    let rules = rules();
    let brick_skills = [
        ("automatics", 6, 1),
        ("longarms", 5, 0),
        ("pistols", 5, 1),
        ("unarmed-combat", 2, 0),
    ];
    // Adept Magic 3: only D (rating 2) fits; type 20 + rank 2 = 30. Metatype A's
    // 5 special points take Edge 2 and Magic 3. Skills C (122), attributes E (65),
    // so Resources B.
    let adept = magical(BRICK, "type = \"adept\"", "magic = 3\n");
    let c = converted(&rules, &adept, false);
    let p = Priorities {
        magic: D,
        ..priorities([A, E, C, B])
    };
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    let attributes = [
        (Attribute::Body, 2),
        (Attribute::Edge, 1),
        (Attribute::Magic, 1),
    ];
    assert_eq!(c.attribute_points, BTreeMap::from(attributes));
    assert_eq!(points(&c), brick_skills);
    let karma = c.karma(&rules);
    assert_eq!((karma.magic_type, karma.attributes), (0, 0));

    // Magic 1 is below every adept option: magic stays E, as for Brick.
    let low = magical(BRICK, "type = \"adept\"", "magic = 1\n");
    let c = converted(&rules, &low, false);
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: priorities([A, C, D, B])
        }
    );
    assert!(
        c.creation_report(&rules)
            .errors
            .contains(&"magic type `adept`: not available at priority E".to_owned())
    );

    // Aspected sorcery, Magic 5, members at 4. Magic B: 15 + ranks 2-5 (70)
    // + free group 3 x 20 = 145; Edge 10 (metatype A), attributes E 65,
    // skills D 122 = 342, Resources C. Magic D (skills B, Resources C) ties
    // at 342 but comes later; Magic C reaches 342 only with Resources D.
    let sorcery = "[[skill]]\nid = \"spellcasting\"\nrating = 4\n\n\
        [[skill]]\nid = \"counterspelling\"\nrating = 4\n\n\
        [[skill]]\nid = \"ritual-spellcasting\"\nrating = 4\n\n[[knowledge]]";
    let aspected = magical(
        &BRICK.replacen("[[knowledge]]", sorcery, 1),
        "type = \"aspected-magician\"\naspect = \"sorcery\"",
        "magic = 5\n",
    );
    let c = converted(&rules, &aspected, false);
    let p = Priorities {
        magic: B,
        ..priorities([A, E, D, C])
    };
    assert_eq!(
        c.creation,
        Creation::Priority {
            level: None,
            priorities: p
        }
    );
    assert!(c.skill_groups.is_empty());
    assert_eq!(points(&c), brick_skills);
    assert_eq!(c.skill_rating(&rules, "spellcasting", None), 4);
    let karma = c.karma(&rules);
    assert_eq!(
        karma.attributes + karma.active_skills + karma.specializations,
        0
    );
    // Only Brick's unspent pools; nothing about magic or the free group.
    assert_eq!(
        c.creation_report(&rules).errors,
        [
            "attribute points: 2 spent, 12 available",
            "skill points: 20 spent, 22 available"
        ]
    );
}

#[test]
fn derived_applies_quality_stats() {
    let rules = rules();
    let brick = Character::from_toml(BRICK).unwrap();
    let plain = brick.derived(&rules);
    // Troll traits; High Pain Tolerance 2.
    assert_eq!((plain.reach, plain.armor), (1, 1));
    assert_eq!((plain.wound_interval, plain.wound_boxes_ignored), (3, 2));
    let picks = concat!(
        "\n[[quality]]\nid = \"will-to-live\"\nrating = 2\n",
        "\n[[quality]]\nid = \"low-pain-tolerance\"\n",
        "\n[[quality]]\nid = \"natural-hardening\"\n",
    );
    let d = Character::from_toml(&format!("{BRICK}{picks}"))
        .unwrap()
        .derived(&rules);
    assert_eq!(d.overflow, plain.overflow + 2);
    assert_eq!((d.wound_interval, d.wound_boxes_ignored), (2, 2));
    assert_eq!(d.biofeedback_filtering, 1);
}

#[test]
fn notoriety_and_chosen_limits() {
    let rules = rules();
    let with = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let plain = with("").derived(&rules);
    assert_eq!(plain.notoriety, 0);
    let picks = concat!(
        "\n[[quality]]\nid = \"bad-rep\"\n",
        "\n[[quality]]\nid = \"lucky\"\n",
        "\n[[quality]]\nid = \"sinner-layered\"\nparts = { sin = \"criminal\" }\n",
        "\n[[quality]]\nid = \"indomitable\"\nrating = 3\nlimits = { physical = 2, social = 1 }\n",
    );
    let character = with(picks);
    assert_eq!(character.check(&rules), Vec::<String>::new());
    let d = character.derived(&rules);
    assert_eq!(d.notoriety, 3);
    assert_eq!(
        (d.physical_limit, d.mental_limit, d.social_limit),
        (
            plain.physical_limit + 2,
            plain.mental_limit,
            plain.social_limit + 1
        )
    );
    let national = with(&picks.replace("criminal", "national")).derived(&rules);
    assert_eq!(national.notoriety, 2);
    // Positive qualities never take it below 0.
    let bland = with("\n[[quality]]\nid = \"blandness\"\n").derived(&rules);
    assert_eq!(bland.notoriety, 0);

    let errors = with(&picks.replace("social = 1", "social = 0")).check(&rules);
    assert!(
        errors
            .iter()
            .any(|e| e.contains("`limits` must add up to the rating"))
    );
    let errors = with("\n[[quality]]\nid = \"lucky\"\nlimits = { mental = 1 }\n").check(&rules);
    assert!(errors.iter().any(|e| e.contains("takes no limits")));
}

#[test]
fn chosen_skill_qualities() {
    let rules = rules();
    let with = |edits: &[(&str, &str)], picks: &str| {
        let mut text = PRIORITY.to_owned();
        for (from, to) in edits {
            assert!(text.contains(from), "no `{from}` in the fixture");
            text = text.replacen(from, to, 1);
        }
        Character::from_toml(&format!("{text}{picks}")).unwrap()
    };
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let above = |c: &Character| -> Vec<String> {
        let report = c.creation_report(&rules);
        report
            .errors
            .into_iter()
            .filter(|e| e.contains("above"))
            .collect()
    };

    // Aptitude: 7 for the named skill only, active or knowledge.
    let pistols_7 = [("rating = 6", "rating = 7")];
    let japanese_7 = [(
        "kind = \"language\"\nrating = 6",
        "kind = \"language\"\nrating = 7",
    )];
    let c = with(&pistols_7, &quality("aptitude", "skill = \"pistols\""));
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(
        &japanese_7,
        &quality("aptitude", "knowledge = \"Japanese\""),
    );
    assert_eq!(above(&c), Vec::<String>::new());
    let c = with(&japanese_7, &quality("aptitude", "skill = \"pistols\""));
    assert_eq!(above(&c), ["knowledge `Japanese`: above 6"]);
    let grapple = quality(
        "aptitude",
        "skill = \"exotic-ranged-weapon\"\ndetail = \"Grapple gun\"",
    );
    let c = with(&[], &grapple);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let exotic = |detail| SkillKey::Active("exotic-ranged-weapon", Some(detail));
    assert_eq!(c.skill_max(&rules, exotic("Grapple gun")), 7);
    assert_eq!(c.skill_max(&rules, exotic("Net gun")), 6);

    // Loss of Confidence: -2 dice on the named skill, rated 4 or more.
    let plain = with(&[], "").dice_pool(&rules, "perception", None).unwrap();
    let c = with(
        &[],
        &quality("loss-of-confidence", "skill = \"perception\""),
    );
    let pool = c.dice_pool(&rules, "perception", None).unwrap();
    assert_eq!(pool.modifier, plain.modifier - 2);
    let pistols = |c: &Character| c.dice_pool(&rules, "pistols", None).unwrap().modifier;
    assert_eq!(pistols(&c), pistols(&with(&[], "")));
    let low = |c: &Character| {
        let report = c.creation_report(&rules);
        report
            .errors
            .into_iter()
            .any(|e| e.contains("skill rated below 4"))
    };
    assert!(!low(&c));
    assert!(!low(&with(
        &[],
        &quality("loss-of-confidence", "knowledge = \"Seattle gangs\"")
    )));
    let c = with(
        &[],
        &quality("loss-of-confidence", "knowledge = \"English\""),
    );
    assert!(low(&c));
    let grapple = grapple.replace("aptitude", "loss-of-confidence");
    assert!(low(&with(&[], &grapple)));

    let errors = |pick: &str| with(&[], pick).check(&rules);
    let cases = [
        (quality("aptitude", ""), "needs a skill"),
        (quality("lucky", "skill = \"pistols\""), "takes no skill"),
        (
            quality("aptitude", "skill = \"juggling\""),
            "unknown skill `juggling`",
        ),
        (
            quality("aptitude", "skill = \"exotic-ranged-weapon\""),
            "needs a detail",
        ),
        (
            quality("aptitude", "skill = \"pistols\"\ndetail = \"Hold-outs\""),
            "takes no detail",
        ),
        (
            quality("aptitude", "knowledge = \"Klingon\""),
            "no knowledge skill `Klingon`",
        ),
        (
            quality("aptitude", "skill = \"pistols\"\nknowledge = \"Japanese\""),
            "names both a skill and a knowledge skill",
        ),
    ];
    for (pick, message) in cases {
        let errors = errors(&pick);
        assert!(
            errors.iter().any(|e| e.contains(message)),
            "no `{message}` in {errors:#?}"
        );
    }
}

#[test]
fn matrix_action_qualities() {
    let rules = rules();
    let brick = |picks: &str| Character::from_toml(&format!("{BRICK}{picks}")).unwrap();
    let quality = |id: &str, pick: &str| format!("\n[[quality]]\nid = \"{id}\"\n{pick}\n");
    let slinger = |id: &str| quality(id, "matrix-action = \"brute-force\"");
    let pool = |c: &Character, action| c.matrix_pool(&rules, action).unwrap();

    // The test's attribute replaces the skill's linked one (Control Device: Intuition).
    let plain = brick("");
    let attribute = |a| i32::from(plain.attributes[&a]);
    let decker = brick("\n[[skill]]\nid = \"electronic-warfare\"\nrating = 1\n");
    let ew = decker
        .dice_pool(&rules, "electronic-warfare", None)
        .unwrap();
    assert_eq!(
        pool(&decker, "control-device").base - ew.base,
        attribute(Attribute::Intuition) - attribute(Attribute::Logic)
    );

    // Codeslinger and Codeblock: +2 / -2 on the named action only.
    let cybercombat = |c: &Character| c.dice_pool(&rules, "cybercombat", None).unwrap();
    for (id, by) in [("codeslinger", 2), ("codeblock", -2)] {
        let c = brick(&slinger(id));
        assert_eq!(c.check(&rules), Vec::<String>::new());
        assert_eq!(pool(&c, "brute-force").modifier, by);
        assert_eq!(pool(&c, "crash-program").modifier, 0);
        assert_eq!(cybercombat(&c), cybercombat(&plain));
    }

    let errors = |pick: &str| brick(pick).check(&rules);
    let cases = [
        (quality("codeslinger", ""), "needs a Matrix action"),
        (slinger("lucky"), "takes no Matrix action"),
        (
            quality("codeslinger", "matrix-action = \"juggling\""),
            "unknown Matrix action `juggling`",
        ),
        (
            quality("codeblock", "matrix-action = \"change-icon\""),
            "Matrix action `change-icon` has no test",
        ),
    ];
    for (pick, error) in cases {
        let errors = errors(&pick);
        assert!(errors.iter().any(|e| e.ends_with(error)), "{errors:?}");
    }

    // Ruling (user): only a character with Resonance erases Matrix signatures.
    let erase = quality("codeslinger", "matrix-action = \"erase-matrix-signature\"");
    let c = brick(&erase);
    assert_eq!(c.matrix_pool(&rules, "erase-matrix-signature"), None);
    assert!(
        c.creation_report(&rules).errors.contains(
            &"matrix action `erase-matrix-signature`: not available to mundanes".to_owned()
        )
    );
    let techno = magical(BRICK, "type = \"technomancer\"", "resonance = 3\n");
    let c = Character::from_toml(&format!("{techno}{erase}")).unwrap();
    assert_eq!(pool(&c, "erase-matrix-signature").modifier, 2);
    assert!(
        !c.creation_report(&rules)
            .errors
            .iter()
            .any(|e| e.starts_with("matrix action"))
    );
}

/// Mega Pulse, Core p.108; Resonance left out.
#[test]
fn derived_matches_core_sample() {
    let character = Character::from_toml(
        r#"name = "Mega Pulse"
metatype = "human"

[creation]
method = "point-buy"

[attributes]
body = 3
agility = 2
reaction = 2
strength = 3
willpower = 3
logic = 4
intuition = 4
charisma = 3
edge = 3
"#,
    )
    .unwrap();
    assert_eq!(
        character.derived(&rules()),
        Derived {
            initiative: Initiative { base: 6, dice: 1 },
            astral_initiative: Initiative { base: 8, dice: 2 },
            physical_limit: 4,
            mental_limit: 5,
            social_limit: 5,
            physical_monitor: 10,
            stun_monitor: 10,
            overflow: 3,
            lift: 45,
            carry: 30,
            walk: 4,
            run: 8,
            armor: 0,
            reach: 0,
            biofeedback_filtering: 0,
            wound_interval: 3,
            wound_boxes_ignored: 0,
            notoriety: 0,
        }
    );
    let test = |t| character.test_pool(&rules(), t).base;
    assert_eq!(
        [Test::Composure, Test::JudgeIntentions, Test::Memory].map(test),
        [6, 7, 7]
    );
}
