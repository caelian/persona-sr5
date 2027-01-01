use super::*;
use crate::rules::SpellCategory;

/// An Awakened human with Magic 4, some skills at 3 and this gear.
fn awakened(kind: &str, gear: &str) -> Character {
    let skills = [
        "skill/spellcasting",
        "skill/counterspelling",
        "skill/summoning",
        "skill/astral-combat",
        "skill/ritual-spellcasting",
        "skill/blades",
    ];
    let skills = skills.map(|id| format!("[[skill]]\nid = \"{id}\"\nrating = 3\n"));
    Character::from_toml(&format!(
        "name = \"A\"\nmetatype = \"metatype/human\"\n[creation]\nmethod = \"point-buy\"\n\
        [rules]\nbooks = [\"book/rf\", \"book/sg\"]\n[magic]\ntype = \"{kind}\"\n\
        [attributes]\nbody = 3\nagility = 3\nreaction = 3\nstrength = 3\nwillpower = 3\n\
        logic = 3\nintuition = 3\ncharisma = 3\nedge = 2\nmagic = 4\n{}{gear}",
        skills.concat()
    ))
    .unwrap()
}

fn focus(id: &str, force: u8, more: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\nrating = {force}\nbonded = true\n{more}\n")
}

const COMBAT: &str = "spells = \"combat\"";

fn weapon_focus(force: u8, quantity: u8) -> String {
    format!(
        "[[gear]]\nid = \"weapon/katana\"\nquantity = {quantity}\n\
        [[gear.with]]\nid = \"focus/weapon\"\nrating = {force}\nbonded = true\n"
    )
}

fn total(pool: Option<DicePool>) -> i32 {
    pool.unwrap().total()
}

#[test]
fn only_the_best_focus_adds_to_a_test() {
    let rules = rules();
    let casting = |c: &Character| {
        let on =
            |category| total(c.spell_pool(&rules, &SkillId::new("skill/spellcasting"), category));
        let all = total(c.dice_pool(&rules, &SkillId::new("skill/spellcasting"), None));
        [all, on(SpellCategory::Combat), on(SpellCategory::Health)]
    };
    let power = focus("focus/power", 1, "");
    let combat = |force| focus("focus/spellcasting", force, COMBAT);
    let of = |gear: String| casting(&awakened("magic-type/magician", &gear));
    assert_eq!(of(String::new()), [7, 7, 7]);
    assert_eq!(of(combat(3)), [7, 10, 7]);
    assert_eq!(of(power.clone() + &combat(3)), [8, 10, 8]);
    assert_eq!(of(combat(1) + &combat(3) + &power), [8, 10, 8]);
    assert_eq!(of(focus("focus/power", 3, "") + &combat(2)), [10, 10, 10]);

    // Beside the power focus the other one adds only the rest.
    let c = awakened("magic-type/magician", &(power + &combat(3)));
    let pool = c
        .dice_pool(&rules, &SkillId::new("skill/spellcasting"), None)
        .unwrap();
    let combat = Scope::Spell(SpellCategory::Combat);
    let more: Vec<_> = pool.bonuses.iter().filter(|b| b.scope == combat).collect();
    assert_eq!((more.len(), more[0].by), (1, 2));
    // It is no magical skill, but the focus is no help with other attributes either.
    assert_eq!(
        total(c.dice_pool(&rules, &SkillId::new("skill/astral-combat"), None)),
        6
    );
}

#[test]
fn a_focus_works_only_bonded_and_switched_on() {
    let rules = rules();
    let casting = |more: &str| {
        let gear = format!("[[gear]]\nid = \"focus/power\"\nrating = 2\n{more}");
        let c = awakened("magic-type/magician", &gear);
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        total(c.dice_pool(&rules, &SkillId::new("skill/spellcasting"), None))
    };
    assert_eq!(casting(""), 7);
    assert_eq!(casting("bonded = true"), 9);
    assert_eq!(casting("bonded = true\nstowed = true"), 7);
}

#[test]
fn foci_are_made_for_spells_or_spirits() {
    let rules = rules();
    let gear = focus("focus/summoning", 2, "spirit = \"spirit/fire\"")
        + &focus("focus/counterspelling", 1, COMBAT)
        + &focus("focus/counterspelling", 2, "spells = \"health\"");
    let c = awakened("magic-type/magician", &gear);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(
        total(c.spirit_pool(&rules, &SkillId::new("skill/summoning"), "spirit/fire")),
        9
    );
    assert_eq!(
        total(c.spirit_pool(&rules, &SkillId::new("skill/summoning"), "spirit/air")),
        7
    );
    let resisting = c.situational_dice(&rules);
    let mut resisting: Vec<_> = resisting.iter().map(|b| (b.scope, b.by)).collect();
    resisting.sort_by_key(|(_, by)| *by);
    let against = [(SpellCategory::Combat, 1), (SpellCategory::Health, 2)];
    assert_eq!(resisting, against.map(|(c, by)| (Scope::Spell(c), by)));

    for (gear, problem) in [
        (
            "id = \"focus/spellcasting\"\nrating = 1",
            "needs a spell category",
        ),
        (
            "id = \"focus/summoning\"\nrating = 1",
            "needs a spirit type",
        ),
        (
            "id = \"focus/binding\"\nrating = 1\nspirit = \"nope\"",
            "unknown spirit type `nope`",
        ),
        (
            "id = \"focus/power\"\nrating = 1\nspells = \"combat\"",
            "takes no spell category",
        ),
        (
            "id = \"device/trodes\"\nbonded = true",
            "is no focus to bond",
        ),
    ] {
        let problems = awakened("magic-type/magician", &format!("[[gear]]\n{gear}"))
            .check(&rules)
            .texts();
        assert!(problems[0].ends_with(problem), "{problems:?}");
    }
    // Plant spirits are from Street Grimoire.
    let mut c = awakened(
        "magic-type/magician",
        &focus("focus/binding", 1, "spirit = \"spirit/plant\""),
    );
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    c.rules.books = vec!["book/rf".into()];
    assert_eq!(c.check(&rules).texts().len(), 1);
}

#[test]
fn weapon_foci_help_with_their_weapon() {
    let rules = rules();
    let mut c = awakened(
        "magic-type/adept",
        &(weapon_focus(2, 1) + "[[gear]]\nid = \"weapon/knife\"\n"),
    );
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let dice = |c: &Character| -> Vec<i32> {
        let weapons = c.weapons(&rules);
        let attacks = weapons.map(|(p, g, host)| c.attack(&rules, p, host, &g.weapons[0]));
        attacks.map(|a| a.pool.unwrap().total()).collect()
    };
    assert_eq!(dice(&c), [8, 6]);
    let astral = c
        .dice_pool(&rules, &SkillId::new("skill/astral-combat"), None)
        .unwrap();
    assert_eq!(
        of(&astral, BonusKind::Dice),
        [(Some("condition/with-the-weapon-focus".to_owned()), 2)]
    );
    c.gear[0].with[0].stowed = true;
    assert_eq!(dice(&c), [6, 6]);
    assert!(
        c.dice_pool(&rules, &SkillId::new("skill/astral-combat"), None)
            .unwrap()
            .bonuses
            .is_empty()
    );

    let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    assert!(!gear("focus/weapon").goes_into(gear("weapon/ares-predator-v")));
    // A weapon focus opens Elemental Weapon.
    let power = rules
        .adept_powers
        .iter()
        .find(|p| p.id == "adept-power/elemental-weapon");
    let requires = power.unwrap().requires.as_ref();
    assert!(c.meets_requires(&rules, requires));
    c.gear.clear();
    assert!(!c.meets_requires(&rules, requires));
}

#[test]
fn bonding_costs_karma_by_kind_and_force() {
    let rules = rules();
    let karma = |c: &Character| c.karma(&rules).foci;
    let mut c = awakened(
        "magic-type/adept",
        &(weapon_focus(2, 2) + &focus("focus/power", 1, "")),
    );
    assert_eq!(karma(&c), 2 * 6 + 6);
    let spent = c.karma_budget(&rules).0;
    let way = "[[quality]]\nid = \"quality/warriors-way\"";
    let way = awakened("magic-type/adept", way).qualities.remove(0);
    c.qualities.push(way);
    assert_eq!(karma(&c), 2 * 4 + 6);
    assert_eq!(c.karma_budget(&rules).0, spent + 20 - 4);
    c.gear[1].bonded = false;
    assert_eq!(karma(&c), 2 * 4);
}

#[test]
fn creation_limits_bonded_foci() {
    let rules = rules();
    let errors = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts().into_iter();
        errors.filter(|e| e.starts_with("foci")).collect::<Vec<_>>()
    };
    let spells = |n: usize, force| focus("focus/spellcasting", force, COMBAT).repeat(n);
    let of = |gear: String| errors(&awakened("magic-type/magician", &gear));
    assert!(of(spells(4, 2)).is_empty());
    assert_eq!(of(spells(5, 1)), ["foci: 5 bonded, at most 4"]);
    assert_eq!(of(spells(3, 3)), ["foci: Force 9 bonded in all, at most 8"]);
    assert_eq!(of(weapon_focus(1, 5)).len(), 1);

    let mut c = awakened("magic-type/magician", &(spells(2, 3)));
    c.gear[0].stowed = true;
    let foci = c.foci(&rules);
    assert_eq!((foci.force, foci.active_force, foci.force_max), (6, 3, 8));
    assert_eq!((foci.magic, foci.safe_force), (4, 4));
    let mastery = toml::from_str("id = \"quality/items-of-power\"").unwrap();
    c.qualities.push(mastery);
    let foci = c.foci(&rules);
    assert_eq!((foci.magic, foci.safe_force, foci.force_max), (4, 7, 8));
    c.magic = None;
    c.attributes.remove(&Attribute::Magic);
    assert_eq!(errors(&c), ["foci: only the Awakened can bond them"]);
    c.gear.iter_mut().for_each(|p| p.bonded = false);
    assert!(errors(&c).is_empty());
}

/// A qi focus at the Force for its power.
fn qi(rules: &Rules, power: &str) -> GearPick {
    let gear = rules.gear.iter().find(|g| g.id == "focus/qi").unwrap();
    let mut pick = crate::edit::gear::new_pick(gear);
    pick.bonded = true;
    crate::edit::gear::set_power(rules, &mut pick, toml::from_str(power).unwrap());
    pick
}

const BLADES: &str = "id = \"adept-power/improved-ability\"\nskill = \"skill/blades\"\nlevel = ";

#[test]
fn a_qi_focus_has_the_force_for_its_power() {
    let rules = rules();
    let force = |power: &str| qi(&rules, power).rating.unwrap();
    assert_eq!(force(&format!("{BLADES}1")), 2);
    assert_eq!(
        force("id = \"adept-power/improved-reflexes\"\nlevel = 1"),
        6
    );
    assert_eq!(force("id = \"adept-power/killing-hands\""), 2);
    // Every power has a whole Force.
    for power in &rules.adept_powers {
        for level in 1..=power.level_cap().unwrap_or(1) {
            let force = power.cost_at(Some(level)).unwrap() * 4.0;
            assert!(force >= 1.0 && force.fract() == 0.0, "{}", power.id);
        }
    }

    let problems = |pick: GearPick| {
        let mut c = awakened("magic-type/adept", "");
        c.gear = vec![pick];
        c.check(&rules).texts()
    };
    assert!(problems(qi(&rules, &format!("{BLADES}1"))).is_empty());
    let changed = |change: fn(&mut GearPick)| {
        let mut pick = qi(&rules, &format!("{BLADES}1"));
        change(&mut pick);
        problems(pick)
    };
    assert_eq!(changed(|p| p.rating = Some(1)).len(), 1);
    assert!(changed(|p| p.power = None)[0].ends_with("needs a power"));
    assert!(changed(|p| p.power.as_mut().unwrap().way = true)[0].contains("costs no Power Points"));
    assert!(changed(|p| p.power.as_mut().unwrap().skill = None)[0].contains("needs a `skill`"));
    assert!(changed(|p| p.id = "focus/power".into())[0].ends_with("takes no power"));
}

#[test]
fn a_qi_focus_raises_the_power_up_to_its_maximum() {
    let rules = rules();
    let own = format!("[[magic.power]]\n{BLADES}1\n");
    let mut c = awakened("magic-type/adept", &own);
    let blades = |c: &Character| total(c.dice_pool(&rules, &SkillId::new("skill/blades"), None));
    let warnings = |c: &Character| {
        let warnings = c.creation_report(&rules).warnings.texts().into_iter();
        warnings.filter(|w| w.contains("focus/qi")).count()
    };
    assert_eq!(blades(&c), 7);
    c.gear = vec![qi(&rules, &format!("{BLADES}1"))];
    assert_eq!((blades(&c), warnings(&c)), (8, 0));
    // At most half the rating of 3, rounded up.
    c.gear = vec![qi(&rules, &format!("{BLADES}3"))];
    assert_eq!((blades(&c), warnings(&c)), (8, 1));
    // The levels of its own cost the same as before.
    assert_eq!(c.power_points(&rules).0, 0.5);
    c.gear[0].stowed = true;
    assert_eq!((blades(&c), warnings(&c)), (7, 0));
    c.gear[0].stowed = false;
    c.gear[0].bonded = false;
    assert_eq!(blades(&c), 7);

    // A power without levels is no better twice.
    let accuracy = "id = \"adept-power/enhanced-accuracy\"\nskill = \"skill/blades\"";
    c.gear = vec![qi(&rules, accuracy), qi(&rules, accuracy)];
    assert_eq!(c.active_powers(&rules).len(), 2);
    assert_eq!(warnings(&c), 1);

    // It adds to the best other focus, as it isn't its Force that helps.
    c.gear = vec![qi(&rules, &format!("{BLADES}1"))];
    let katana = Character::from_toml(&format!("{}{}", c.to_toml().unwrap(), weapon_focus(2, 1)));
    let c = katana.unwrap();
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
    assert_eq!(total(attack.pool), 10);
}

#[test]
fn qi_foci_are_for_adepts_who_meet_the_requirements() {
    let rules = rules();
    let errors = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts().into_iter();
        let errors = errors.filter(|e| e.contains("focus/qi"));
        errors.collect::<Vec<_>>()
    };
    let mut c = awakened("magic-type/magician", "");
    c.gear = vec![qi(&rules, &format!("{BLADES}1"))];
    assert_eq!(
        total(c.dice_pool(&rules, &SkillId::new("skill/blades"), None)),
        6
    );
    assert!(errors(&c)[0].ends_with("only for adepts"));

    let strike = "id = \"adept-power/elemental-strike\"\nelement = \"element/fire\"";
    let mut c = awakened("magic-type/mystic-adept", "");
    let works = |c: &Character| {
        let powers = c.active_powers(&rules);
        let works = powers
            .iter()
            .any(|p| p.pick.id == "adept-power/elemental-strike");
        let warnings = c.creation_report(&rules).warnings.texts();
        let warned = warnings.iter().any(|w| w.contains("requirements not met"));
        assert!(works != warned && errors(c).is_empty());
        works
    };
    c.gear = vec![qi(&rules, strike)];
    assert!(!works(&c));
    // One focus may need another, wherever it is in the list.
    c.gear
        .push(qi(&rules, "id = \"adept-power/killing-hands\""));
    assert!(works(&c));
    c.gear[1].stowed = true;
    assert!(!works(&c));

    // Those bought with Power Points need the adept's own (ruling, user 2026-12-24).
    let own = format!("[[magic.power]]\n{strike}\n");
    let mut c = awakened("magic-type/adept", &own);
    let unmet = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts();
        errors.contains(&"power `adept-power/elemental-strike`: requirements not met".to_owned())
    };
    c.gear = vec![qi(&rules, "id = \"adept-power/killing-hands\"")];
    assert!(unmet(&c));
    let killing_hands = c.gear[0].power.clone().unwrap();
    c.magic.as_mut().unwrap().powers.push(killing_hands);
    assert!(!unmet(&c));
}

#[test]
fn ways_ease_bonding_qi_foci_for_their_skills() {
    let rules = rules();
    let karma = |way: &str, skill: &str| {
        let mut c = awakened("magic-type/adept", &format!("[[quality]]\nid = \"{way}\""));
        let power =
            format!("id = \"adept-power/improved-ability\"\nlevel = 1\nskill = \"{skill}\"");
        c.gear = vec![qi(&rules, &power)];
        c.karma(&rules).foci
    };
    for (way, skill) in [
        ("quality/artisans-way", "skill/first-aid"),
        ("quality/artists-way", "skill/artisan"),
        ("quality/speakers-way", "skill/con"),
        ("quality/invisible-way", "skill/sneaking"),
    ] {
        assert_eq!(
            (karma(way, skill), karma(way, "skill/blades")),
            (2, 4),
            "{way}"
        );
    }
    assert_eq!(karma("quality/warriors-way", "skill/blades"), 4);
}

#[test]
fn masteries_need_powers_that_are_no_foci() {
    let rules = rules();
    let meets = |c: &Character, id: &str| {
        let quality = rules.qualities.iter().find(|q| *q.id == *id).unwrap();
        let pick = QualityPick {
            id: id.into(),
            ..Default::default()
        };
        c.meets_quality(&rules, quality, &pick)
    };
    let powers = [
        "id = \"adept-power/killing-hands\"",
        "id = \"adept-power/elemental-strike\"\nelement = \"element/fire\"",
        "id = \"adept-power/elemental-body\"\nelement = \"element/fire\"",
    ];
    let mut c = awakened("magic-type/adept", "");
    c.gear = powers.map(|p| qi(&rules, p)).to_vec();
    assert_eq!(c.active_powers(&rules).len(), 3);
    assert!(!meets(&c, "quality/elemental-attunement"));
    let mut own: Vec<_> = c.gear.drain(..).filter_map(|p| p.power).collect();
    // A mentor's gift is as good as a bought one.
    own[0].mentor = true;
    c.magic.as_mut().unwrap().powers = own;
    assert!(meets(&c, "quality/elemental-attunement"));

    // What a quality excludes counts from a focus too.
    assert!(meets(&c, "quality/high-pain-tolerance"));
    c.gear = vec![qi(
        &rules,
        "id = \"adept-power/pain-resistance\"\nlevel = 1",
    )];
    assert!(!meets(&c, "quality/high-pain-tolerance"));
}

#[test]
fn more_active_force_than_magic_can_become_an_addiction() {
    let rules = rules();
    let foci = |force: u8| {
        let c = awakened("magic-type/magician", &focus("focus/power", force, ""));
        let habits = c.habits(&rules);
        habits
            .first()
            .map(|h| (h.of.to_owned(), h.rating, h.weeks()))
    };
    assert_eq!(foci(4), None);
    assert_eq!(foci(5), Some(("addiction/foci".into(), Some(5), Some(6))));
    // Without a focus in use there is no Rating.
    let none = awakened("magic-type/magician", "").habit(&rules, "addiction/foci");
    assert_eq!((none.rating, none.weeks()), (None, None));
}

#[test]
fn every_focus_says_what_it_does() {
    let rules = rules();
    let does = |lang: &str, id: &str| rules.texts[lang][&Category::Gear][id].does.as_deref();
    for gear in &rules.gear {
        for lang in ["en", "de"] {
            let does = does(lang, &gear.id);
            assert_eq!(does.is_some(), gear.is_focus(), "{lang}: {}", gear.id);
            let of = does.is_some_and(|d| d.contains("{of}"));
            let chosen = gear.is_focus() && gear.choice.is_some();
            assert_eq!(of, chosen, "{lang}: {}", gear.id);
        }
    }
    let text = |id: &str, force, more: &str| {
        let c = awakened("magic-type/magician", &focus(id, force, more));
        crate::names::focus_text(&rules, &c.gear[0])
    };
    let casting = |force| text("focus/spellcasting", force, COMBAT).unwrap();
    assert_eq!(casting(4), "+4 dice to cast Combat spells");
    assert_eq!(casting(1), "+1 die to cast Combat spells");
    assert_eq!(text("focus/spellcasting", 4, ""), None);
    assert_eq!(
        text("focus/banishing", 2, "spirit = \"spirit/fire\"").unwrap(),
        "+2 dice to banish Spirits of Fire"
    );
    let holding = text("focus/sustaining", 3, COMBAT).unwrap();
    assert!(holding.contains("your Combat spells cast through it, up to Force 3"));
    let power = "power = { id = \"adept-power/danger-sense\", level = 3 }";
    assert_eq!(
        text("focus/qi", 3, power).unwrap(),
        "Gives you Danger Sense 3 while it is active"
    );
    assert_eq!(text("weapon/katana", 1, ""), None);
}
