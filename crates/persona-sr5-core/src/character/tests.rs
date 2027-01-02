use super::*;
use crate::names::rule_changes;
use crate::rules::Amount;
use crate::rules::RAW;
use crate::rules::shipped_rules as rules;

mod addiction;
mod autosofts;
mod career;
mod check;
mod convert;
mod creation;
mod defending;
mod drugs;
mod essence;
mod foci;
mod gear;
mod implants;
mod karma;
mod lifestyles;
mod limbs;
mod matrix;
mod model;
mod modifications;
mod network;
mod pools;
mod skillsofts;
mod toxins;
mod traits;
mod vehicles;
mod weapons;
mod work;

trait Texts {
    fn texts(&self) -> Vec<String>;
}

impl Texts for Vec<Problem> {
    fn texts(&self) -> Vec<String> {
        self.iter().map(|p| p.text.clone()).collect()
    }
}

/// The pool's bonuses of the kind, as condition and amount.
fn of(pool: &DicePool, kind: BonusKind) -> Vec<(Option<String>, i32)> {
    let bonuses = pool.bonuses.iter().filter(|b| b.kind == kind);
    bonuses.map(|b| (b.when.map(str::to_owned), b.by)).collect()
}

/// The skill's pool with what helps or hinders against spirits of the type counted in.
fn spirit_pool<'a>(
    c: &'a Character,
    rules: &'a Rules,
    skill: &str,
    spirit: &str,
) -> Option<DicePool<'a>> {
    let mut pool = c.dice_pool(rules, &skill.into(), None)?;
    pool.bonuses
        .retain(|b| b.scope == Scope::All || b.scope.covers_spirit(spirit));
    for bonus in &mut pool.bonuses {
        bonus.scope = Scope::All;
    }
    Some(pool)
}

/// Condition and dice of what needs one.
fn on_condition(bonuses: &[Bonus]) -> Vec<(String, i32)> {
    let dice = bonuses.iter().filter(|b| b.kind == BonusKind::Dice);
    dice.filter_map(|b| Some((b.when?.to_owned(), b.by)))
        .collect()
}

fn conditional(pool: &DicePool) -> Vec<(String, i32)> {
    on_condition(&pool.bonuses)
}

fn situational_of(c: &Character, rules: &Rules) -> Vec<(String, i32)> {
    on_condition(&c.situational_dice(rules))
}

fn skill_dice<'a>(c: &'a Character, rules: &'a Rules, skill: &str) -> DicePool<'a> {
    c.dice_pool(rules, &skill.into(), None).unwrap()
}

const PRIORITY: &str = r#"name = "Kyra"
metatype = "metatype/elf"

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
"skill-group/athletics" = 2
"skill-group/stealth" = 3

[[skill]]
id = "skill/pistols"
rating = 6
points = 6
specializations = ["semi-automatics"]
specialization-points = 1

[[skill]]
id = "skill/exotic-ranged-weapon"
detail = "weapon/grapple-gun"
rating = 1
points = 1

[[skill]]
id = "skill/perception"
rating = 6
points = 6
specializations = ["visual"]

[[skill]]
id = "skill/etiquette"
rating = 6
points = 6

[[skill]]
id = "skill/con"
rating = 6
points = 6

[[skill]]
id = "skill/first-aid"
rating = 5
points = 5

[[skill]]
id = "skill/unarmed-combat"
rating = 5
points = 5

[[knowledge]]
name = "knowledge-skill/english"
kind = "language"
native = true

[[knowledge]]
kind = "street"
rating = 4
points = 4

[knowledge.name]
custom = "Seattle gangs"

[[knowledge]]
name = "knowledge-skill/japanese"
kind = "language"
rating = 6
points = 6

[[knowledge]]
name = "knowledge-skill/elven-wine"
kind = "interest"
rating = 6
points = 6

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "quality/allergy"

[quality.parts]
prevalence = "common"
severity = "mild"

[quality.detail]
custom = "Pollen"

[[quality]]
id = "quality/exceptional-attribute"
attribute = "agility"

[[lifestyle]]
id = "lifestyle/street"

[[gear]]
id = "device/erika-elite"

[[gear]]
id = "identity/fake-sin"
rating = 3

[gear.detail]
custom = "Kira Moss"
"#;

const POINT_BUY: &str = r#"name = "Brick"
metatype = "metatype/troll"

[creation]
method = "point-buy"

[rules]
books = ["book/rf"]

[[quality]]
id = "quality/high-pain-tolerance"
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

/// The real rules plus option `o` (choices `a`, `b`) and rulesets `ra` (`o = a`),
/// `rb` (`o = b`) and `x` (`nope = a`).
fn rules_with_rulesets() -> Rules {
    let mut rules = rules();
    let choice = |id: &str| crate::rules::Choice {
        id: id.into(),
        patches: Vec::new(),
    };
    rules.options.push(crate::rules::RuleOption {
        id: "o".into(),
        default: None,
        choices: vec![choice("a"), choice("b")],
    });
    for (id, option, choice) in [("ra", "o", "a"), ("rb", "o", "b"), ("x", "nope", "a")] {
        rules.rulesets.push(crate::rules::Ruleset {
            id: id.into(),
            choices: BTreeMap::from([(option.into(), choice.into())]),
        });
    }
    rules
}

#[track_caller]
fn assert_rule_choices(section: &str, expected: Result<&[(&str, &str)], &[&str]>) {
    let rules = rules_with_rulesets();
    let character = Character::from_toml(&format!("{PRIORITY}\n[rules]\n{section}\n")).unwrap();
    let to_map = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|(o, c)| (o.to_string(), c.to_string()))
            .collect::<BTreeMap<_, _>>()
    };
    let expected = expected
        .map(to_map)
        .map_err(|e| e.iter().map(|e| e.to_string()).collect::<Vec<_>>());
    assert_eq!(character.rule_choices(&rules), expected);
}

#[test]
fn rule_choices_resolve() {
    assert_rule_choices("", Ok(&[]));
    assert_rule_choices("rulesets = [\"ra\"]", Ok(&[("o", "a")]));
    assert_rule_choices("rulesets = [\"ra\", \"ra\"]", Ok(&[("o", "a")]));
    let both = "rulesets = [\"ra\", \"rb\"]";
    assert_rule_choices(
        both,
        Err(&["rulesets `ra` and `rb` disagree on option `o`"]),
    );
    let settled = format!("{both}\nchoices = {{ o = \"raw\" }}");
    assert_rule_choices(&settled, Ok(&[("o", "raw")]));
    assert_rule_choices(
        "rulesets = [\"nope\"]\nchoices = { o = \"c\", p = \"a\" }",
        Err(&[
            "unknown ruleset `nope`",
            "unknown choice `c` of option `o`",
            "unknown option `p`",
        ]),
    );
    // A ruleset naming an unknown option fails the rules load, not the character.
    assert_rule_choices("rulesets = [\"x\"]", Ok(&[("nope", "a")]));
}

#[test]
fn a_character_extends_and_overrides_its_profile() {
    let rules = rules_with_rulesets();
    let profile = |books: &[&str], choice: Option<&str>| Profile {
        name: "Table".into(),
        books: books.iter().map(|b| b.to_string()).collect(),
        choices: choice.map(|c| ("o".into(), c.into())).into_iter().collect(),
        ..Profile::default()
    };
    let mut c = Character::from_toml(PRIORITY).unwrap();
    c.rules.profile = Some(profile(&["book/sg", "book/rf"], Some("a")));
    let played = |c: &Character| c.rule_choices(&rules).unwrap()["o"].clone();
    assert_eq!(played(&c), "a");
    assert!(c.rules.allows("book/sg") && c.rules.allows_method(CreationMethod::PointBuy));

    c.rules.allow_book("book/fa", true);
    c.rules.allow_book("book/rf", false);
    assert_eq!(
        c.rules.allowed_books().collect::<Vec<_>>(),
        ["book/fa", "book/sg"]
    );
    assert_eq!(c.rules.without_books, ["book/rf"]);
    c.rules.rulesets = vec!["rb".into()];
    assert_eq!(played(&c), "b");
    c.rules.choices.insert("o".into(), RAW.into());
    assert_eq!(played(&c), RAW);
    let saved = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(saved, c);

    // Back to what the profile says leaves nothing of the character's own.
    c.rules.rulesets.clear();
    c.rules.choices.clear();
    c.rules.allow_book("book/fa", false);
    c.rules.allow_book("book/rf", true);
    let followed = |profile| RuleChoices {
        profile: Some(profile),
        ..RuleChoices::default()
    };
    assert_eq!(
        c.rules,
        followed(profile(&["book/sg", "book/rf"], Some("a")))
    );

    // A changed profile: the differences become the character's own.
    let mut kept = c.clone();
    kept.keep_rules_under(&rules, profile(&["book/sg", "book/fa"], None));
    assert_eq!(kept.rules.books, ["book/rf"]);
    assert_eq!(kept.rules.without_books, ["book/fa"]);
    assert_eq!(played(&kept), "a");
    // An option new in the profile stays as written.
    let mut kept = Character::from_toml(PRIORITY).unwrap();
    kept.keep_rules_under(&rules, profile(&[], Some("b")));
    assert_eq!(played(&kept), RAW);
    // The same rules need nothing kept.
    let same = profile(&["book/rf", "book/sg"], Some("a"));
    c.keep_rules_under(&rules, same.clone());
    assert_eq!(c.rules, followed(same));

    // A choice that is gone from the rules takes none of the others with it.
    let mut stale = profile(&[], Some("a"));
    stale.choices.insert("gone".into(), "a".into());
    let mut kept = Character::from_toml(PRIORITY).unwrap();
    kept.rules.profile = Some(stale);
    let mut own = kept.clone();
    kept.keep_rules_under(&rules, profile(&[], None));
    assert_eq!(played(&kept), "a");
    own.rules.choices.insert("o".into(), "b".into());
    own.keep_rules_under(&rules, profile(&[], None));
    assert_eq!(played(&own), "b");

    // Nor does it hide what a changed profile would change.
    let mut asked = Character::from_toml(PRIORITY).unwrap();
    asked.rules.profile = Some(profile(&[], Some("a")));
    asked.rules.choices.insert("gone".into(), "a".into());
    let using = Character {
        rules: asked.meet_profile(&rules, profile(&[], Some("b"))).unwrap(),
        ..asked.clone()
    };
    assert_eq!(rule_changes(&rules, &asked, &using), ["o: b"]);
}

#[test]
fn a_profile_starts_characters_with_a_method_its_books_have() {
    let mut rules = RuleChoices::default();
    assert_eq!(rules.starting_method(), CreationMethod::Priority);
    rules.profile = Some(Profile {
        books: vec!["book/rf".into()],
        method: CreationMethod::SumToTen,
        ..Profile::default()
    });
    assert_eq!(rules.starting_method(), CreationMethod::SumToTen);
    rules.allow_book("book/rf", false);
    assert_eq!(rules.starting_method(), CreationMethod::Priority);
}

#[test]
fn rule_choices_round_trip() {
    let rules = rules();
    let text = format!("{PRIORITY}\n[rules]\nrulesets = [\"nope\"]\nbooks = [\"book/sg\"]\n");
    let character = Character::from_toml(&text).unwrap();
    assert!(
        character
            .check(&rules)
            .texts()
            .contains(&"unknown ruleset `nope`".to_owned())
    );
    let saved = Character::from_toml(&character.to_toml().unwrap()).unwrap();
    assert_eq!(saved, character);
    let plain = Character::from_toml(PRIORITY).unwrap();
    assert!(!plain.to_toml().unwrap().contains("[rules]"));
}

#[test]
fn skill_rating_counts_groups() {
    let rules = rules();
    let character = Character::from_toml(PRIORITY).unwrap();
    let rating = |id: &str, detail: Option<&str>| {
        character.skill_rating(&rules, &id.into(), detail.map(Picked::listed).as_ref())
    };
    assert_eq!(rating("skill/pistols", None), 6);
    assert_eq!(rating("skill/gymnastics", None), 2);
    assert_eq!(
        rating("skill/exotic-ranged-weapon", Some("weapon/grapple-gun")),
        1
    );
    assert_eq!(rating("skill/exotic-ranged-weapon", Some("Bow")), 0);
    assert_eq!(rating("skill/hacking", None), 0);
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

    let lucky =
        Character::from_toml(&POINT_BUY.replace("quality/high-pain-tolerance", "quality/lucky"))
            .unwrap();
    assert_eq!(max(&lucky, Attribute::Edge), Some(7));
    assert_eq!(max(&lucky, Attribute::Body), Some(10));
}

/// The Firearms group of Core p.129 at creation: group 5, Automatics 6.
const BRICK: &str = r#"name = "Brick"
metatype = "metatype/troll"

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

[[lifestyle]]
id = "lifestyle/street"

[[skill]]
id = "skill/automatics"
rating = 6
specializations = ["assault-rifles"]

[[skill]]
id = "skill/longarms"
rating = 5

[[skill]]
id = "skill/pistols"
rating = 5
specializations = ["semi-automatics"]

[[skill]]
id = "skill/unarmed-combat"
rating = 2

[[knowledge]]
name = "knowledge-skill/english"
kind = "language"
native = true

[[knowledge]]
kind = "street"
rating = 3

[knowledge.name]
custom = "Seattle gangs"

[[contact]]
name = "Fixer"
connection = 4
loyalty = 2

[[quality]]
id = "quality/high-pain-tolerance"
rating = 2

[[quality]]
id = "quality/allergy"
parts = { prevalence = "common", severity = "mild" }
detail = { custom = "Pollen" }
"#;

fn converted(rules: &Rules, text: &str, sum_to_ten: bool) -> Character {
    let mut character = Character::from_toml(text).unwrap();
    character.convert_from_point_buy(rules, sum_to_ten);
    assert_eq!(character.check(rules).texts(), Vec::<String>::new());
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
        .map(|s| (&*s.id, s.points, s.specialization_points))
        .collect()
}
