use super::*;
use crate::edit::gear::{arrange, run_persona};

const BRUTE_FORCE: &str = "matrix-action/brute-force";
const PERCEPTION: &str = "matrix-action/matrix-perception";

fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c
}

fn device(id: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\n")
}

/// The Device Rating and Attack, Sleaze, Data Processing and Firewall.
fn values(rules: &Rules, c: &Character) -> (u8, [Option<u8>; 4]) {
    let persona = c.persona(rules).unwrap();
    let values = MatrixAttribute::ALL.map(|a| persona.attribute(a));
    (persona.device_rating, values)
}

#[test]
fn devices_bring_their_matrix_attributes() {
    let rules = rules();
    let of = |gear: &str| values(&rules, &with(gear));
    assert!(with("").persona(&rules).is_none());
    let link = device("device/hermes-ikon");
    assert_eq!(of(&link), (5, [None, None, Some(5), Some(5)]));
    let console = device("device/vulcan-liegelord");
    assert_eq!(of(&console), (5, [None, None, Some(5), Some(6)]));
    let deck = device("device/hermes-chariot");
    let array = (2, [Some(5), Some(4), Some(4), Some(2)]);
    assert_eq!(of(&deck), array);
    // Only it has all four, so it goes first.
    assert_eq!(of(&format!("{link}{console}{deck}")), array);
    let implant = "[[gear]]\nid = \"cyber/cyberdeck\"\n\
        [[gear.with]]\nid = \"device/hermes-chariot\"\n";
    assert_eq!(of(&format!("{link}{implant}")), array);
}

#[test]
fn a_deck_is_arranged_by_trading_values() {
    let rules = rules();
    let mut c = with(&device("device/hermes-chariot"));
    arrange(&mut c, &vec![0], MatrixAttribute::Firewall, 0);
    let all = |c: &Character| values(&rules, c).1.map(Option::unwrap);
    assert_eq!(all(&c), [2, 4, 4, 5]);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let saved = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(all(&saved), [2, 4, 4, 5]);
    arrange(&mut c, &vec![0], MatrixAttribute::Attack, 0);
    assert_eq!(c.gear[0].arrangement, None);

    let ends = |c: &Character, problem: &str| c.check(&rules).iter().any(|e| e.ends_with(problem));
    c.gear[0].arrangement = Some([MatrixAttribute::Attack; 4]);
    assert!(ends(&c, "needs each Matrix attribute once"));
    c = with(&device("device/hermes-ikon"));
    c.gear[0].arrangement = Some(MatrixAttribute::ALL);
    assert!(ends(&c, "has no Matrix attributes to arrange"));
}

#[test]
fn the_persona_runs_on_the_chosen_device() {
    let rules = rules();
    let gear = ["device/hermes-ikon", "device/hermes-chariot"].map(device);
    let mut c = with(&gear.concat());
    assert_eq!(values(&rules, &c).0, 2);
    run_persona(&mut c, Some(&vec![0]));
    assert_eq!(values(&rules, &c).0, 5);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    // Nothing to attack with.
    assert_eq!(c.matrix_limit(&rules, BRUTE_FORCE), None);
    run_persona(&mut c, None);
    assert_eq!(c.matrix_limit(&rules, BRUTE_FORCE).unwrap().total(), 5);

    c = with(&device("device/trodes"));
    c.gear[0].persona = true;
    assert!(c.check(&rules)[0].ends_with("runs no persona"));
}

#[test]
fn technomancers_are_their_own_device() {
    let rules = rules();
    let techno = magical(
        BRICK,
        "type = \"magic-type/technomancer\"",
        "resonance = 3\n",
    );
    let mut c = Character::from_toml(&techno).unwrap();
    c.gear = with(&device("device/hermes-ikon")).gear;
    let mental = [
        Attribute::Charisma,
        Attribute::Intuition,
        Attribute::Logic,
        Attribute::Willpower,
    ];
    let mental = mental.map(|a| Some(c.attribute(&rules, a)));
    assert_eq!(values(&rules, &c), (3, mental));
    let dice = |c: &Character| c.matrix_pool(&rules, PERCEPTION).unwrap().total();
    let living = dice(&c);
    run_persona(&mut c, Some(&vec![0]));
    assert_eq!(values(&rules, &c).0, 5);
    // Only the living persona has the +2.
    assert_eq!(dice(&c), living - 2);
}

#[test]
fn what_changes_every_limit_changes_matrix_limits() {
    let rules = rules();
    let taken = "[[gear]]\nid = \"drug/bliss\"\ntaken = \"in-effect\"\n";
    let c = with(&format!("{}{taken}", device("device/hermes-chariot")));
    let limit = c.matrix_limit(&rules, BRUTE_FORCE).unwrap();
    assert_eq!((limit.base.value(), limit.total()), (5, 4));
}
