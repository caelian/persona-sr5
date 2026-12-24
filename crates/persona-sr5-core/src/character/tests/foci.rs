use super::*;
use crate::rules::SpellCategory;

/// An Awakened human with Magic 4, some skills at 3 and this gear.
fn awakened(kind: &str, gear: &str) -> Character {
    let skills = [
        "spellcasting",
        "counterspelling",
        "summoning",
        "astral-combat",
        "ritual-spellcasting",
        "blades",
    ];
    let skills = skills.map(|id| format!("[[skill]]\nid = \"{id}\"\nrating = 3\n"));
    Character::from_toml(&format!(
        "name = \"A\"\nmetatype = \"human\"\n[creation]\nmethod = \"point-buy\"\n\
        [rules]\nbooks = [\"rf\", \"sg\"]\n[magic]\ntype = \"{kind}\"\n\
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
        "[[gear]]\nid = \"katana\"\nquantity = {quantity}\n\
        [[gear.with]]\nid = \"weapon-focus\"\nrating = {force}\nbonded = true\n"
    )
}

fn total(pool: Option<DicePool>) -> i32 {
    pool.unwrap().total()
}

#[test]
fn only_the_best_focus_adds_to_a_test() {
    let rules = rules();
    let casting = |c: &Character| {
        let on = |category| total(c.spell_pool(&rules, "spellcasting", category));
        let all = total(c.dice_pool(&rules, "spellcasting", None));
        [all, on(SpellCategory::Combat), on(SpellCategory::Health)]
    };
    let power = focus("power-focus", 1, "");
    let combat = |force| focus("spellcasting-focus", force, COMBAT);
    let of = |gear: String| casting(&awakened("magician", &gear));
    assert_eq!(of(String::new()), [7, 7, 7]);
    assert_eq!(of(combat(3)), [7, 10, 7]);
    assert_eq!(of(power.clone() + &combat(3)), [8, 10, 8]);
    assert_eq!(of(combat(1) + &combat(3) + &power), [8, 10, 8]);
    assert_eq!(of(focus("power-focus", 3, "") + &combat(2)), [10, 10, 10]);

    // Beside the power focus the other one adds only the rest.
    let c = awakened("magician", &(power + &combat(3)));
    let pool = c.dice_pool(&rules, "spellcasting", None).unwrap();
    let combat = Scope::Spell(SpellCategory::Combat);
    let more: Vec<_> = pool.bonuses.iter().filter(|b| b.scope == combat).collect();
    assert_eq!((more.len(), more[0].by), (1, 2));
    // It is no magical skill, but the focus is no help with other attributes either.
    assert_eq!(total(c.dice_pool(&rules, "astral-combat", None)), 6);
}

#[test]
fn a_focus_works_only_bonded_and_switched_on() {
    let rules = rules();
    let casting = |more: &str| {
        let gear = format!("[[gear]]\nid = \"power-focus\"\nrating = 2\n{more}");
        let c = awakened("magician", &gear);
        assert_eq!(c.check(&rules), Vec::<String>::new());
        total(c.dice_pool(&rules, "spellcasting", None))
    };
    assert_eq!(casting(""), 7);
    assert_eq!(casting("bonded = true"), 9);
    assert_eq!(casting("bonded = true\nstowed = true"), 7);
}

#[test]
fn foci_are_made_for_spells_or_spirits() {
    let rules = rules();
    let gear = focus("summoning-focus", 2, "spirit = \"fire\"")
        + &focus("counterspelling-focus", 1, COMBAT)
        + &focus("counterspelling-focus", 2, "spells = \"health\"");
    let c = awakened("magician", &gear);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(total(c.spirit_pool(&rules, "summoning", "fire")), 9);
    assert_eq!(total(c.spirit_pool(&rules, "summoning", "air")), 7);
    let resisting = c.situational_dice(&rules);
    let mut resisting: Vec<_> = resisting.iter().map(|b| (b.scope, b.by)).collect();
    resisting.sort_by_key(|(_, by)| *by);
    let against = [(SpellCategory::Combat, 1), (SpellCategory::Health, 2)];
    assert_eq!(resisting, against.map(|(c, by)| (Scope::Spell(c), by)));

    for (gear, problem) in [
        (
            "id = \"spellcasting-focus\"\nrating = 1",
            "needs a spell category",
        ),
        (
            "id = \"summoning-focus\"\nrating = 1",
            "needs a spirit type",
        ),
        (
            "id = \"binding-focus\"\nrating = 1\nspirit = \"nope\"",
            "unknown spirit type `nope`",
        ),
        (
            "id = \"power-focus\"\nrating = 1\nspells = \"combat\"",
            "takes no spell category",
        ),
        ("id = \"trodes\"\nbonded = true", "is no focus to bond"),
    ] {
        let problems = awakened("magician", &format!("[[gear]]\n{gear}")).check(&rules);
        assert!(problems[0].ends_with(problem), "{problems:?}");
    }
    // Plant spirits are from Street Grimoire.
    let mut c = awakened("magician", &focus("binding-focus", 1, "spirit = \"plant\""));
    assert_eq!(c.check(&rules), Vec::<String>::new());
    c.rules.books = vec!["rf".into()];
    assert_eq!(c.check(&rules).len(), 1);
}

#[test]
fn weapon_foci_help_with_their_weapon() {
    let rules = rules();
    let mut c = awakened(
        "adept",
        &(weapon_focus(2, 1) + "[[gear]]\nid = \"knife\"\n"),
    );
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let dice = |c: &Character| -> Vec<i32> {
        let weapons = c.weapons(&rules);
        let attacks = weapons.map(|(p, g, host)| c.attack(&rules, p, host, &g.weapons[0]));
        attacks.map(|a| a.pool.unwrap().total()).collect()
    };
    assert_eq!(dice(&c), [8, 6]);
    let astral = c.dice_pool(&rules, "astral-combat", None).unwrap();
    assert_eq!(
        of(&astral, BonusKind::Dice),
        [(Some("with-the-weapon-focus".to_owned()), 2)]
    );
    c.gear[0].with[0].stowed = true;
    assert_eq!(dice(&c), [6, 6]);
    assert!(
        c.dice_pool(&rules, "astral-combat", None)
            .unwrap()
            .bonuses
            .is_empty()
    );

    let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    assert!(!gear("weapon-focus").goes_into(gear("ares-predator-v")));
    // A weapon focus opens Elemental Weapon.
    let power = rules
        .adept_powers
        .iter()
        .find(|p| p.id == "elemental-weapon");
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
        "adept",
        &(weapon_focus(2, 2) + &focus("power-focus", 1, "")),
    );
    assert_eq!(karma(&c), 2 * 6 + 6);
    let spent = c.karma_budget(&rules).0;
    let way = "[[quality]]\nid = \"warriors-way\"";
    let way = awakened("adept", way).qualities.remove(0);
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
        let errors = c.creation_report(&rules).errors.into_iter();
        errors.filter(|e| e.starts_with("foci")).collect::<Vec<_>>()
    };
    let spells = |n: usize, force| focus("spellcasting-focus", force, COMBAT).repeat(n);
    let of = |gear: String| errors(&awakened("magician", &gear));
    assert!(of(spells(4, 2)).is_empty());
    assert_eq!(of(spells(5, 1)), ["foci: 5 bonded, at most 4"]);
    assert_eq!(of(spells(3, 3)), ["foci: Force 9 bonded in all, at most 8"]);
    assert_eq!(of(weapon_focus(1, 5)).len(), 1);

    let mut c = awakened("magician", &(spells(2, 3)));
    c.gear[0].stowed = true;
    let foci = c.foci(&rules);
    assert_eq!((foci.force, foci.active_force, foci.force_max), (6, 3, 8));
    c.magic = None;
    c.attributes.remove(&Attribute::Magic);
    assert_eq!(errors(&c), ["foci: only the Awakened can bond them"]);
    c.gear.iter_mut().for_each(|p| p.bonded = false);
    assert!(errors(&c).is_empty());
}
