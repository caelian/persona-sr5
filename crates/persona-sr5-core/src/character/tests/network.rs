use super::vehicles::gear;
use super::*;
use crate::edit::gear::{arrange, buy, new_part, new_pick, slaving_stopped_by};

const LINK: &str = "device/hermes-ikon";
const DECK: &str = "device/hermes-chariot";
const GUN: &str = "weapon/ares-predator-v";

/// Brick, whose mental attributes are all 1, with the items.
fn with(rules: &Rules, ids: &[&str]) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear.clear();
    for id in ids {
        buy(rules, &mut c, &vec![], new_pick(gear(rules, id)));
    }
    c
}

/// Its own Firewall, the one it defends with, the dice with Willpower and to resist damage.
fn defense(rules: &Rules, c: &Character, i: usize) -> [i32; 4] {
    let d = c.device_defense(rules, &c.gear[i]).unwrap();
    [
        d.firewall,
        d.defense_firewall,
        d.defense[0].1,
        d.damage_resistance.total(),
    ]
}

#[test]
fn slaves_defend_with_the_better_of_each_rating() {
    let rules = rules();
    let mut c = with(&rules, &[GUN, DECK]);
    arrange(&mut c, &vec![1], MatrixAttribute::Firewall, 0);
    // By itself with the owner's Willpower.
    assert_eq!(defense(&rules, &c, 0), [2, 2, 3, 4]);
    c.gear[0].slaved = true;
    // Its Device Rating 2 is above the Willpower, the 5 of the deck above its Firewall.
    assert_eq!(defense(&rules, &c, 0), [2, 5, 7, 4]);
    c.attributes.insert(Attribute::Willpower, 5);
    assert_eq!(defense(&rules, &c, 0), [2, 5, 10, 4]);
    let program = gear(&rules, "software/encryption");
    let part = new_part(&rules, program, &c.gear[1]);
    buy(&rules, &mut c, &vec![1], part);
    assert_eq!(defense(&rules, &c, 0), [2, 6, 11, 4]);
    // Against a direct connection no master helps.
    c.gear[0].offline = true;
    assert_eq!(defense(&rules, &c, 0), [2, 2, 7, 4]);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
}

#[test]
fn commlinks_and_decks_have_three_slaves_a_point() {
    let rules = rules();
    let mut c = with(&rules, &[GUN, LINK]);
    let slaves = |c: &Character| c.slaves(&rules, c.link(&rules)?);
    assert_eq!(slaves(&c), Some((0, 15)));
    c.gear[0].quantity = 16;
    assert!(slaving_stopped_by(&rules, &c, 0).is_some());
    c.gear[0].slaved = true;
    assert_eq!(slaves(&c), Some((16, 15)));
    let errors = c.creation_report(&rules).errors.texts();
    let problem = format!("gear `{LINK}`: has 16 slaves, at most 15");
    assert!(errors.contains(&problem), "{errors:?}");
    c.gear[0].offline = true;
    assert_eq!(slaves(&c), Some((0, 15)));
    // The better device takes over, and is nobody's slave itself.
    c.gear[0].offline = false;
    buy(&rules, &mut c, &vec![], new_pick(gear(&rules, DECK)));
    c.gear[2].slaved = true;
    assert_eq!(slaves(&c), Some((16, 6)));
}

#[test]
fn vehicles_are_slaves_of_the_link_without_a_console() {
    let rules = rules();
    let mut c = with(&rules, &["drone/steel-lynx", LINK]);
    c.gear[0].slaved = true;
    assert_eq!(defense(&rules, &c, 0), [3, 5, 8, 6]);
    // Only a console shares what it runs.
    assert!(!c.autopilot(&rules, &c.gear[0]).unwrap().shared);
    // Firewall 5 too, but for vehicles only.
    let console = gear(&rules, "device/maersk-spider");
    buy(&rules, &mut c, &vec![], new_pick(console));
    let master = |c: &Character, i: usize| {
        let master = c.possible_master(&rules, &c.gear[i]);
        master.map(|m| m.id.clone())
    };
    assert_eq!(master(&c, 0).as_deref(), Some("device/maersk-spider"));
    assert_eq!(master(&c, 2).as_deref(), Some(LINK));
    assert_eq!(master(&c, 1), None);
}

#[test]
fn device_ratings_follow_the_kind_of_device() {
    let rules = rules();
    let mut c = with(&rules, &["cyber/cybereyes", "cyber/cyberdeck", GUN]);
    let rating = |c: &Character, i: usize| {
        let defense = c.device_defense(&rules, &c.gear[i]);
        defense.map(|d| d.device_rating)
    };
    assert_eq!(rating(&c, 0), Some(2));
    c.gear[0].grade = Grade::Alphaware;
    assert_eq!(rating(&c, 0), Some(3));
    // An implanted deck is that deck, and the master is no slave of its own.
    let deck = new_part(&rules, gear(&rules, "device/shiawase-cyber-5"), &c.gear[1]);
    c.gear[1].with = vec![deck];
    assert_eq!(rating(&c, 1), Some(5));
    assert!(c.possible_master(&rules, &c.gear[1]).is_none());
    assert!(c.possible_master(&rules, &c.gear[2]).is_some());
    let plain = with(&rules, &["bio/cats-eyes", "weapon/club"]);
    assert_eq!([rating(&plain, 0), rating(&plain, 1)], [None, None]);
}

#[test]
fn without_its_electronics_an_item_is_no_slave() {
    let rules = rules();
    let mut c = with(&rules, &["armor/helmet", LINK]);
    let vision = gear(&rules, "vision/enhancement");
    let part = new_part(&rules, vision, &c.gear[0]);
    c.gear[0].with = vec![part];
    c.gear[0].slaved = true;
    assert!(c.master(&rules, &c.gear[0]).is_some());
    c.gear[0].with.clear();
    assert!(c.master(&rules, &c.gear[0]).is_none());
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
}

#[test]
fn a_condition_keeps_dice_out_of_the_resistance() {
    let rules = rules();
    let mut c = with(&rules, &[DECK]);
    let plain = defense(&rules, &c, 0);
    let program = gear(&rules, "software/defuse");
    let part = new_part(&rules, program, &c.gear[0]);
    buy(&rules, &mut c, &vec![0], part);
    assert_eq!(defense(&rules, &c, 0), plain);
    let pool = c.device_defense(&rules, &c.gear[0]).unwrap();
    let bonuses = pool.damage_resistance.bonuses;
    let listed: Vec<_> = bonuses.iter().map(|b| (b.when, b.by)).collect();
    assert_eq!(listed, [(Some("condition/hit-by-a-data-bomb"), 4)]);
}
