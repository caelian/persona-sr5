use super::vehicles::{gear, gunner};
use super::*;
use crate::edit::gear::{
    asks_model, buy, edit_at, new_part, new_pick, pick_at, remove, set_rating, slaving_stopped_by,
    stopped_by, switch, use_console,
};
use crate::rules::{Autosoft, MatrixAttribute};

const LYNX: &str = "drone/steel-lynx";

/// Buys the autosoft of the kind into the item at `place`, at the Rating.
fn run(rules: &Rules, c: &mut Character, place: &[usize], kind: &str, rating: u8) -> Vec<usize> {
    let soft = gear(rules, &format!("software/{kind}-autosoft"));
    let host = pick_at(&c.gear, place).unwrap();
    let mut pick = new_part(rules, soft, host);
    set_rating(rules, &mut pick, rating);
    let at = [place, &[host.with.len()]].concat();
    buy(rules, c, &place.to_vec(), pick);
    at
}

fn slaves(rules: &Rules, c: &Character) -> Option<(u32, u32)> {
    c.slaves(rules, c.console(rules)?)
}

fn set_model(c: &mut Character, place: &[usize], model: &str) {
    edit_at(c, &place.to_vec(), |p| p.model = Some(model.into()));
}

/// The dice of each test that `gear[i]` can try, and whether it has the autosoft.
fn tests(rules: &Rules, c: &Character, i: usize) -> Vec<(Autosoft, i32, bool)> {
    let auto = c.autopilot(rules, &c.gear[i]).unwrap();
    let tests = auto.tests.into_iter();
    tests
        .filter_map(|t| Some((t.kind, t.dice?, t.trained)))
        .collect()
}

#[test]
fn drones_act_with_pilot_and_autosofts() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    let auto = c.autopilot(&rules, &c.gear[0]).unwrap();
    assert_eq!(auto.initiative, Some((6, 4)));
    // Pilot 3; Electronic Warfare can't be tried untrained.
    let untrained = [
        (Autosoft::Clearsight, 2, false),
        (Autosoft::Maneuvering, 2, false),
        (Autosoft::Evasion, 3, false),
        (Autosoft::Stealth, 2, false),
    ];
    assert_eq!(tests(&rules, &c, 0), untrained);
    run(&rules, &mut c, &[0], "clearsight", 4);
    run(&rules, &mut c, &[0], "electronic-warfare", 2);
    let now = tests(&rules, &c, 0);
    assert_eq!(now[0], (Autosoft::Clearsight, 7, true));
    assert_eq!(now[4], (Autosoft::ElectronicWarfare, 5, true));
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    // Nobody at the wheel of a car either, but it has no Initiative of its own.
    let car = gunner("vehicle/ford-americar", &[]);
    let auto = car.autopilot(&rules, &car.gear[0]).unwrap();
    assert!(auto.initiative.is_none() && !auto.runs_autosofts());
}

#[test]
fn half_the_device_rating_of_autosofts_run_at_once() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    run(&rules, &mut c, &[0], "clearsight", 1);
    let evasion = run(&rules, &mut c, &[0], "evasion", 1);
    let third = run(&rules, &mut c, &[0], "stealth", 1);
    // Bought switched off, as both slots are taken.
    assert_eq!(c.gear[0].program_slots(&rules), Some((2, 2)));
    assert!(stopped_by(&rules, &c, &third).is_some());
    switch(&rules, &mut c, &evasion, false);
    assert_eq!(stopped_by(&rules, &c, &third), None);
    switch(&rules, &mut c, &third, true);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    switch(&rules, &mut c, &evasion, true);
    let problem = format!("gear `{LYNX}`: runs 3 programs, at most 2");
    assert!(c.creation_report(&rules).errors.texts().contains(&problem));
}

/// Buys the program into the item at `place`.
fn load(rules: &Rules, c: &mut Character, place: &[usize], program: &str) {
    let program = gear(rules, &format!("software/{program}"));
    let host = pick_at(&c.gear, place).unwrap().gear(rules).unwrap();
    assert!(program.goes_into(host));
    buy(rules, c, &place.to_vec(), new_pick(program));
}

/// That of the first item.
fn matrix<'a>(rules: &'a Rules, c: &'a Character) -> VehicleMatrix<'a> {
    c.autopilot(rules, &c.gear[0]).unwrap().matrix.unwrap()
}

#[test]
fn drones_run_programs_beside_autosofts() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    let will = i32::from(c.attribute(&rules, Attribute::Willpower));
    // Everything is the Pilot rating of 3.
    let plain = matrix(&rules, &c);
    assert_eq!(plain.attributes, [3; 4]);
    assert_eq!(
        (plain.defense.damage_resistance.total(), plain.trace_defense),
        (6, will + 3)
    );
    assert!(!gear(&rules, "software/hammer").goes_into(gear(&rules, LYNX)));

    run(&rules, &mut c, &[0], "clearsight", 1);
    load(&rules, &mut c, &[0], "encryption");
    load(&rules, &mut c, &[0], "armor");
    assert_eq!(c.gear[0].program_slots(&rules), Some((2, 2)));
    assert!(c.gear[0].with.last().unwrap().stowed);
    // Its slots are for autosofts too.
    load(&rules, &mut c, &[0], "virtual-machine");
    let evasion = run(&rules, &mut c, &[0], "evasion", 1);
    assert!(!pick_at(&c.gear, &evasion).unwrap().stowed);
    assert_eq!(c.gear[0].program_slots(&rules), Some((4, 4)));
    let now = matrix(&rules, &c);
    assert_eq!(now.attributes[MatrixAttribute::Firewall as usize], 4);
    assert_eq!(now.defense.damage_resistance.total(), 3 + 4);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert!(
        !c.creation_report(&rules)
            .errors
            .texts()
            .iter()
            .any(|e| e.contains("programs"))
    );
}

#[test]
fn slaves_use_the_programs_of_the_console() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    let console = gear(&rules, "device/maersk-spider");
    buy(&rules, &mut c, &vec![], new_pick(console));
    run(&rules, &mut c, &[1], "clearsight", 4);
    load(&rules, &mut c, &[1], "armor");
    load(&rules, &mut c, &[1], "sneak");
    let values = |c: &Character| {
        let auto = c.autopilot(&rules, &c.gear[0]).unwrap();
        let matrix = auto.matrix.unwrap();
        let dice = (
            matrix.defense.damage_resistance.total(),
            matrix.trace_defense,
        );
        (auto.shared, matrix.programs, dice)
    };
    let will = i32::from(c.attribute(&rules, Attribute::Willpower));
    // As a slave it defends with the better of the owner's Willpower and its own rating.
    assert_eq!(values(&c), (true, true, (6 + 2, will.max(3) + 3 + 2)));
    // One program of its own keeps out the autosofts of the console as well.
    load(&rules, &mut c, &[0], "toolbox");
    assert_eq!(values(&c), (false, true, (6, will.max(3) + 3)));
    assert_eq!(tests(&rules, &c, 0)[0], (Autosoft::Clearsight, 2, false));
    c.gear[0].slaved = false;
    assert_eq!(values(&c).2.1, will + 3);
}

#[test]
fn slaves_defend_with_the_better_firewall() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    let firewalls = |c: &Character| {
        let auto = c.autopilot(&rules, &c.gear[0]).unwrap();
        let matrix = auto.matrix.unwrap();
        let own = matrix.attributes[MatrixAttribute::Firewall as usize];
        (
            own,
            matrix.defense.defense_firewall,
            matrix.defense.damage_resistance.total(),
        )
    };
    // Firewall 5.
    let console = gear(&rules, "device/maersk-spider");
    buy(&rules, &mut c, &vec![], new_pick(console));
    assert_eq!(firewalls(&c), (3, 5, 6));
    // A program of its own doesn't change whose slave it is.
    load(&rules, &mut c, &[0], "toolbox");
    load(&rules, &mut c, &[1], "encryption");
    assert_eq!(firewalls(&c), (3, 6, 6));
    c.gear[0].slaved = false;
    assert_eq!(firewalls(&c), (3, 3, 6));
    // Its own is better than the 2 of this one.
    c.gear[0].slaved = true;
    c.gear[1] = new_pick(gear(&rules, "device/scratch-built-junk"));
    assert_eq!(firewalls(&c), (3, 3, 6));
}

#[test]
fn a_console_shares_with_slaves_that_run_none_of_their_own() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    let console = gear(&rules, "device/radio-shack-remote-controller");
    buy(&rules, &mut c, &vec![], new_pick(console));
    assert!(c.gear[0].slaved);
    let device = u32::from(console.device_rating.unwrap());
    assert_eq!(slaves(&rules, &c), Some((1, 3 * device)));
    let evasion = run(&rules, &mut c, &[1], "evasion", 5);
    let without = "gear `software/evasion-autosoft`: needs a model";
    assert!(c.check(&rules).texts().iter().any(|p| p == without));
    set_model(&mut c, &evasion, "drone/gm-nissan-doberman");
    assert!(!c.autopilot(&rules, &c.gear[0]).unwrap().runs_autosofts());
    set_model(&mut c, &evasion, LYNX);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(tests(&rules, &c, 0)[2], (Autosoft::Evasion, 8, true));
    // One of its own keeps out all of the console's.
    let own = run(&rules, &mut c, &[0], "clearsight", 1);
    assert_eq!(tests(&rules, &c, 0)[2], (Autosoft::Evasion, 3, false));
    remove(&mut c, &own);
    c.gear[0].slaved = false;
    // Another console leaves it like that.
    buy(&rules, &mut c, &vec![], new_pick(console));
    assert!(!c.gear[0].slaved);
    assert_eq!(tests(&rules, &c, 0)[2], (Autosoft::Evasion, 3, false));

    c.gear[0].quantity = u8::try_from(3 * device + 1).unwrap();
    assert!(slaving_stopped_by(&rules, &c, 0).is_some());
    c.gear[0].slaved = true;
    let slaves = format!("has {} slaves, at most {}", 3 * device + 1, 3 * device);
    let errors = c.creation_report(&rules).errors.texts();
    assert!(errors.iter().any(|e| e.ends_with(&slaves)), "{errors:?}");
}

#[test]
fn slaves_go_by_the_console_in_use() {
    let rules = rules();
    let mut c = gunner(LYNX, &[]);
    for id in ["radio-shack-remote-controller", "proteus-poseidon"] {
        let console = gear(&rules, &format!("device/{id}"));
        buy(&rules, &mut c, &vec![], new_pick(console));
    }
    let evasion = run(&rules, &mut c, &[1], "evasion", 5);
    set_model(&mut c, &evasion, LYNX);
    // The better one, which shares nothing.
    assert_eq!(slaves(&rules, &c), Some((1, 15)));
    assert_eq!(tests(&rules, &c, 0)[2], (Autosoft::Evasion, 3, false));
    use_console(&mut c, 1);
    assert_eq!(slaves(&rules, &c), Some((1, 6)));
    assert_eq!(tests(&rules, &c, 0)[2], (Autosoft::Evasion, 8, true));
    use_console(&mut c, 2);
    assert_eq!(slaves(&rules, &c), Some((1, 15)));
    use_console(&mut c, 1);
    remove(&mut c, &vec![1]);
    assert_eq!(slaves(&rules, &c), Some((1, 15)));
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    c.gear[0].chosen = true;
    assert_eq!(c.check(&rules).texts().len(), 1);
}

#[test]
fn autosofts_are_for_what_they_name() {
    let rules = rules();
    let evasion = gear(&rules, "software/evasion-autosoft");
    let targeting = gear(&rules, "software/targeting-autosoft");
    let console = gear(&rules, "device/radio-shack-remote-controller");
    let platform = gear(&rules, "accessory/smart-firing-platform");
    let lynx = gear(&rules, LYNX);
    assert!(asks_model(evasion, Some(console)) && !asks_model(evasion, Some(lynx)));
    assert!(asks_model(targeting, Some(lynx)) && !asks_model(targeting, Some(platform)));
    assert!(targeting.goes_into(platform) && !evasion.goes_into(platform));
    let allows = |id| targeting.allows_model(gear(&rules, id));
    assert!(allows("weapon/ak-97") && allows("drone/ares-duelist"));
    assert!(!allows("weapon/katana") && !allows(LYNX));

    let mut c = gunner(LYNX, &[]);
    let own = run(&rules, &mut c, &[0], "evasion", 1);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    set_model(&mut c, &own, "drone/gm-nissan-doberman");
    assert_eq!(c.check(&rules).texts().len(), 1);
}

/// Dice, limit bonus, recoil compensation and Sensor of the first weapon firing itself.
fn shot(rules: &Rules, c: &Character) -> Option<(i32, i32, Option<i32>, Option<u8>)> {
    let (pick, gear, host) = c.weapons(rules).next().unwrap();
    let attack = c.attack_by_itself(rules, pick, host, &gear.weapons[0])?;
    let mounted = attack.mounted.unwrap();
    assert_eq!(mounted.control, Control::Itself);
    let recoil = attack.recoil.map(|[own, _]| own);
    let limit = attack.accuracy + i32::from(attack.aim);
    Some((attack.pool.unwrap().total(), limit, recoil, mounted.sensor))
}

#[test]
fn nothing_fires_itself_without_targeting_for_its_weapon() {
    let rules = rules();
    let mut c = gunner(LYNX, &[(&[0, 0], "weapon/ingram-valiant")]);
    assert_eq!(shot(&rules, &c), None);
    let soft = run(&rules, &mut c, &[0], "targeting", 4);
    set_model(&mut c, &soft, "weapon/ak-97");
    assert_eq!(shot(&rules, &c), None);
    set_model(&mut c, &soft, "weapon/ingram-valiant");
    let (dice, _, recoil, sensor) = shot(&rules, &c).unwrap();
    assert_eq!((dice, recoil, sensor), (7, Some(8), Some(3)));
}

#[test]
fn the_duelist_and_the_platform_bring_targeting() {
    let rules = rules();
    let mut c = gunner("drone/ares-duelist", &[]);
    assert_eq!(c.gear[0].program_slots(&rules), Some((1, 2)));
    assert_eq!(c.gear[0].cost(&rules), 4_500);
    assert_eq!(shot(&rules, &c), Some((6, 0, None, None)));
    switch(&rules, &mut c, &vec![0, 0], false);
    assert_eq!(shot(&rules, &c), None);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    edit_at(&mut c, &vec![0, 0], |p| p.rating = Some(6));
    assert_eq!(c.check(&rules).texts().len(), 1);

    let mut c = gunner("vehicle/ford-americar", &[]);
    let platform = gear(&rules, "accessory/smart-firing-platform");
    c.gear = vec![new_pick(gear(&rules, "weapon/ares-alpha"))];
    buy(&rules, &mut c, &vec![0], new_pick(platform));
    // Pilot 3 + Targeting 3 and the smartgun's Accuracy, but not its dice.
    let (dice, limit, recoil, sensor) = shot(&rules, &c).unwrap();
    assert_eq!((dice, limit, sensor), (6, 2, None));
    let (pick, gun, _) = c.weapons(&rules).next().unwrap();
    let own = pick.recoil(&rules, &gun.weapons[0])[0] as i32;
    assert_eq!(recoil, Some(own + 5));
    let auto = c.autopilot(&rules, &c.gear[0].with[0]).unwrap();
    assert_eq!((auto.initiative, auto.tests.len()), (Some((6, 4)), 2));
    // It fires smartguns only.
    c.gear = vec![new_pick(gear(&rules, "weapon/ak-97"))];
    buy(&rules, &mut c, &vec![0], new_pick(platform));
    assert_eq!(shot(&rules, &c), None);
}

#[test]
fn a_gearhead_coaxes_vehicles() {
    let rules = rules();
    let mut c = gunner("vehicle/ford-americar", &[]);
    c.qualities.push(QualityPick {
        id: "quality/gearhead".into(),
        ..Default::default()
    });
    let vehicle = c.gear[0].vehicle(&rules).unwrap();
    let pool = c.vehicle_pool(&rules, vehicle).unwrap();
    let of = |when: &str| {
        let mut all = pool.bonuses.iter();
        let bonus = all.find(|b| b.when == Some(when)).unwrap();
        (bonus.kind, bonus.by)
    };
    assert_eq!(of("condition/coaxing-a-vehicle"), (BonusKind::Limit, 1));
    let stunts = of("condition/coaxed-vehicle-stunts");
    assert_eq!(stunts, (BonusKind::Dice, 2));
}
