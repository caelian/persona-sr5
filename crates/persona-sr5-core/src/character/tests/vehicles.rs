use super::*;
use crate::edit::gear::{buy, misfit, new_pick, pick_at};
use crate::rules::Gear;

/// Reaction 4, with only this gear and Pilot Ground Craft 3.
fn driver(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c.qualities.clear();
    c.skill_groups.clear();
    c.attributes.insert(Attribute::Reaction, 4);
    let skill = "id = \"skill/pilot-ground-craft\"\nrating = 3\n\
        specializations = [\"bike\", \"remote-operation\", \"wheeled\"]";
    c.skills = vec![toml::from_str(skill).unwrap()];
    c
}

fn vehicle(id: &str, parts: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\n{parts}")
}

fn part(id: &str) -> String {
    format!("[[gear.with]]\nid = \"{id}\"\n")
}

#[test]
fn monitors_and_soak_go_by_body() {
    let rules = rules();
    let of = |id: &str| {
        let gear = rules.gear.iter().find(|g| g.id == id).unwrap();
        let v = gear.vehicle.as_ref().unwrap();
        (v.is_drone(), v.monitor(), v.soak())
    };
    // Rounded up: 12 + 5 / 2 and 6 + 5 / 2.
    assert_eq!(of("vehicle/yamaha-growler"), (false, 15, 10));
    assert_eq!(of("drone/cyberspace-designs-dalmatian"), (true, 9, 10));
    assert_eq!(of("drone/shiawase-kanmushi"), (true, 6, 0));
}

#[test]
fn a_specialization_covers_the_vehicles_it_names() {
    let rules = rules();
    let c = driver("");
    let dice = |id: &str| {
        let gear = rules.gear.iter().find(|g| g.id == id).unwrap();
        let pool = c.vehicle_pool(&rules, &new_pick(gear))?;
        let named = pool.bonuses.iter().filter_map(|b| match b.scope {
            Scope::Specialization { name, .. } => Some(name),
            _ => None,
        });
        Some((pool.total(), named.collect::<Vec<_>>()))
    };
    assert_eq!(dice("vehicle/suzuki-mirage"), Some((9, vec!["bike"])));
    // A drone on tracks is no wheeled one, but may be operated remotely.
    let tracked = dice("drone/gm-nissan-doberman");
    assert_eq!(tracked, Some((7, vec!["remote-operation"])));
    assert_eq!(dice("vehicle/cessna-c750"), None);
}

#[test]
fn weapon_mounts_are_limited_by_body() {
    let rules = rules();
    let (standard, heavy) = (
        part("vehicle-mod/standard-weapon-mount"),
        part("vehicle-mod/heavy-weapon-mount"),
    );
    let of = |id: &str, parts: &str| {
        let mut c = driver("");
        let bought = driver(&vehicle(id, parts)).gear.remove(0);
        buy(&rules, &mut c, &vec![], bought);
        (
            c.gear[0].weapon_mounts(&rules).unwrap(),
            c.check(&rules).texts(),
        )
    };
    let fine = Vec::<String>::new();
    // Its Body of 4 counts as 7.
    assert_eq!(
        of("drone/mct-nissan-roto-drone", &heavy),
        ((2, 2), fine.clone())
    );
    // Its swords leave the usual mount free.
    assert_eq!(of("drone/ares-duelist", &standard), ((1, 1), fine.clone()));
    assert_eq!(of("vehicle/nissan-hound", &heavy), ((4, 5), fine));
    let full = "gear `drone/steel-lynx`: has 3 weapon mounts, 2 fit".to_owned();
    assert_eq!(of("drone/steel-lynx", &standard), ((3, 2), vec![full]));

    let c = driver(&vehicle("drone/steel-lynx", ""));
    let mount = rules
        .gear
        .iter()
        .find(|g| g.id == "vehicle-mod/standard-weapon-mount");
    let why = misfit(&rules, &c, &[0], mount.unwrap(), None);
    assert_eq!(why.unwrap(), "Needs 1 weapon mount, 0 left");
}

#[test]
fn only_vehicles_have_mounts_operated_by_hand() {
    let rules = rules();
    let manual = "[[gear.with.with]]\nid = \"vehicle-mod/manual-operation\"\n";
    let mount = part("vehicle-mod/standard-weapon-mount") + manual;
    let car = driver(&vehicle("vehicle/ford-americar", &mount));
    assert_eq!(car.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(car.gear[0].cost(&rules), 16_000 + 2_500 + 500);
    let mount = pick_at(&car.gear, &[0, 0]).unwrap();
    assert_eq!(mount.availability(&rules).number, 9);

    let drone = driver(&vehicle(
        "drone/mct-nissan-roto-drone",
        &(part("vehicle-mod/standard-weapon-mount") + manual),
    ));
    let problem = "gear `vehicle-mod/standard-weapon-mount`: `vehicle-mod/manual-operation` is not for drones";
    assert_eq!(drone.check(&rules).texts(), [problem]);
    let mut drone = drone;
    drone.gear[0].with[0].with.clear();
    let manual = rules
        .gear
        .iter()
        .find(|g| g.id == "vehicle-mod/manual-operation");
    let why = misfit(&rules, &drone, &[0, 0], manual.unwrap(), None);
    assert_eq!(why.unwrap(), "Not for drones");
}

#[test]
fn a_sensor_array_replaces_the_sensor_value() {
    let rules = rules();
    let array = |rating| format!("{}rating = {rating}\n", part("sensor/array"));
    let of = |id: &str, parts: &str| {
        let c = driver(&vehicle(id, parts));
        (
            c.gear[0].sensor(&rules).unwrap(),
            c.check(&rules).texts().len(),
        )
    };
    assert_eq!(of("drone/cyberspace-designs-dalmatian", ""), (3, 0));
    assert_eq!(of("drone/cyberspace-designs-dalmatian", &array(5)), (5, 0));
    // Too good for a medium drone.
    assert_eq!(of("drone/mct-nissan-roto-drone", &array(5)).1, 1);
    assert_eq!(of("vehicle/suzuki-mirage", &array(6)), (6, 0));
}

#[test]
fn drones_have_the_rigger_interface() {
    let rules = rules();
    let interface = part("vehicle-mod/rigger-interface");
    let of = |id: &str, parts: &str| driver(&vehicle(id, parts)).check(&rules).texts().len();
    assert_eq!(of("vehicle/ford-americar", &interface), 0);
    assert_eq!(of("vehicle/ford-americar", &interface.repeat(2)), 1);
    assert!(of("drone/steel-lynx", &interface) > 0);
}

/// The table names no vehicle above the limits of its size.
#[test]
fn factory_sensors_are_within_their_maximum() {
    let rules = rules();
    let vehicles = rules.gear.iter().filter(|g| g.vehicle.is_some());
    let mut count = 0;
    for gear in vehicles {
        let pick = new_pick(gear);
        assert!(pick.sensor(&rules) <= gear.sensor_max, "{}", gear.id);
        assert_eq!(
            gear.device_rating_at(None),
            gear.vehicle.as_ref().map(|v| v.pilot)
        );
        count += 1;
    }
    assert_eq!(count, 29 + 12);
}

pub(super) fn gear<'a>(rules: &'a Rules, id: &str) -> &'a Gear {
    rules.gear.iter().find(|g| g.id == id).unwrap()
}

/// Agility 4, Logic 5 and Gunnery 3, with this vehicle and what is bought into it.
pub(super) fn gunner(vehicle: &str, parts: &[(&[usize], &str)]) -> Character {
    let rules = rules();
    let mut c = driver("");
    c.attributes.insert(Attribute::Agility, 4);
    c.attributes.insert(Attribute::Logic, 5);
    let skill = "id = \"skill/gunnery\"\nrating = 3\nspecializations = [\"ballistic\"]";
    c.skills.push(toml::from_str(skill).unwrap());
    buy(&rules, &mut c, &vec![], new_pick(gear(&rules, vehicle)));
    for (place, id) in parts {
        let part = gear(&rules, id);
        assert!(
            part.goes_into(pick_at(&c.gear, place).unwrap().gear(&rules).unwrap()),
            "{id}"
        );
        assert_eq!(misfit(&rules, &c, place, part, None), None);
        buy(&rules, &mut c, &place.to_vec(), new_pick(part));
    }
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    c
}

#[test]
fn vehicles_come_with_their_mounts() {
    let rules = rules();
    let mut c = gunner("vehicle/morgan-cutlass", &[]);
    let boat = &c.gear[0];
    assert_eq!(boat.with.iter().filter(|p| p.factory).count(), 2);
    // Paid with the boat, and not beyond the limits by themselves.
    assert_eq!(boat.cost(&rules), 96_000);
    assert_eq!(boat.with[0].availability(&rules).number, 0);
    assert_eq!(boat.weapon_mounts(&rules), Some((4, 5)));
    let manual = gear(&rules, "vehicle-mod/manual-operation");
    let why = misfit(&rules, &c, &[0, 0], manual, None);
    assert_eq!(why.unwrap(), "Built in already");

    c.gear[0].with.remove(0);
    let problem = "gear `vehicle/morgan-cutlass`: has other built-in parts than it is sold with";
    assert_eq!(c.check(&rules).texts(), [problem]);
    // None of the others is.
    let mut other = driver(&vehicle("vehicle/ford-americar", &part("sensor/array")));
    other.gear[0].with[0].rating = Some(2);
    other.gear[0].with[0].factory = true;
    assert_eq!(other.check(&rules).texts().len(), 1);
}

#[test]
fn mounts_take_one_weapon_of_their_size() {
    let rules = rules();
    let into = |weapon: &str, mount: &str| {
        let mount = format!("vehicle-mod/{mount}-weapon-mount");
        gear(&rules, weapon).goes_into(gear(&rules, &mount))
    };
    for fits in [
        "weapon/ares-alpha",
        "weapon/enfield-as-7",
        "weapon/ruger-101",
    ] {
        assert!(into(fits, "standard") && into(fits, "heavy"), "{fits}");
    }
    for large in [
        "weapon/ares-desert-strike",
        "weapon/ingram-valiant",
        "weapon/ares-antioch-2",
    ] {
        assert!(!into(large, "standard") && into(large, "heavy"), "{large}");
    }
    assert!(!into("weapon/katana", "heavy") && !into("cyber/heavy-pistol", "heavy"));

    let mut c = gunner("drone/gm-nissan-doberman", &[(&[0, 0], "weapon/ak-97")]);
    let another = gear(&rules, "weapon/colt-m23");
    let why = misfit(&rules, &c, &[0, 0], another, None);
    assert_eq!(why.unwrap(), "Holds a weapon already");
    c.gear[0].with[0].with.push(new_pick(another));
    let problem = "gear `vehicle-mod/standard-weapon-mount`: holds more than one weapon";
    assert_eq!(c.check(&rules).texts(), [problem]);

    let mount = "vehicle-mod/standard-weapon-mount";
    let mut crawler = gunner("drone/aztechnology-crawler", &[(&[0], mount)]);
    let why = |id| misfit(&rules, &crawler, &[0, 0], gear(&rules, id), None);
    assert_eq!(why("weapon/ares-predator-v"), None);
    assert_eq!(why("weapon/ak-97").unwrap(), "Too large for it");
    let rifle = new_pick(gear(&rules, "weapon/ak-97"));
    crawler.gear[0].with[0].with.push(rifle);
    assert_eq!(crawler.check(&rules).texts().len(), 1);
}

#[test]
fn a_drug_changes_the_limits_of_the_gunner() {
    let rules = rules();
    let limits = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        (attack.accuracy, attack.mounted.unwrap().sensor.unwrap())
    };
    let mut c = gunner("drone/gm-nissan-doberman", &[(&[0, 0], "weapon/ak-97")]);
    let (accuracy, sensor) = limits(&c);
    let mut bliss = new_pick(gear(&rules, "drug/bliss"));
    bliss.taken = Some(DrugPhase::InEffect);
    c.gear.push(bliss);
    assert_eq!(limits(&c), (accuracy - 1, sensor - 1));
}

#[test]
fn mounted_weapons_are_fired_with_gunnery() {
    let rules = rules();
    let shot = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let way = &gear.weapons[0];
        let remote = c.attack(&rules, pick, host, way);
        assert!(gear.grips(host.and_then(|h| h.gear(&rules))).is_empty());
        let by_hand = c.attack_by_hand(&rules, pick, host, way);
        let by_hand = by_hand.map(|a| {
            assert_eq!(a.mounted.unwrap().sensor, None);
            assert_eq!(a.recoil, remote.recoil);
            a.pool.unwrap().total()
        });
        let mounted = remote.mounted.unwrap();
        let recoil = remote.recoil.map(|[own, _]| own);
        let dice = remote.pool.unwrap().total();
        (dice, by_hand, recoil, mounted.sensor, mounted.jumped_in)
    };
    // Gunnery 3, Logic 5, the specialization and the gun's laser; Body 6 stands in for Strength, and nobody
    // puts the stock (2 -> 3) to a shoulder.
    let lynx = &[(&[0, 0][..], "weapon/ingram-valiant")];
    let mut c = gunner("drone/steel-lynx", lynx);
    assert_eq!(shot(&c), (11, None, Some(8), Some(3), 0));
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n";
    c.gear.extend(driver(rig).gear);
    assert_eq!(shot(&c), (11, None, Some(8), Some(3), 2));
    // No jumping into a car without the interface, but someone can hold the gun.
    let standard = "vehicle-mod/standard-weapon-mount";
    let car = [
        (&[0][..], standard),
        (&[0, 0], "vehicle-mod/manual-operation"),
        (&[0, 0], "weapon/ak-97"),
    ];
    let mut c = gunner("vehicle/ford-americar", &car);
    c.gear.extend(driver(rig).gear);
    assert_eq!(shot(&c), (10, Some(9), Some(11), Some(2), 0));
    let interface = new_pick(gear(&rules, "vehicle-mod/rigger-interface"));
    c.gear[0].with.push(interface);
    assert_eq!(shot(&c), (10, Some(9), Some(11), Some(2), 2));
    // The boat's own mounts are for both; what covers a launcher is open.
    let boat = &[(&[0, 1][..], "weapon/ares-antioch-2")];
    let c = gunner("vehicle/morgan-cutlass", boat);
    assert_eq!(shot(&c), (8, Some(7), Some(16), Some(5), 0));
}

#[test]
fn remote_control_is_limited_by_data_processing() {
    let rules = rules();
    let mut c = gunner(
        "vehicle/morgan-cutlass",
        &[(&[0, 1], "weapon/ares-antioch-2")],
    );
    let limits = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let way = &gear.weapons[0];
        let remote = c.attack(&rules, pick, host, way);
        let by_hand = c.attack_by_hand(&rules, pick, host, way).unwrap();
        [remote, by_hand].map(|a| a.mounted.unwrap().remote)
    };
    assert_eq!(limits(&c), [None, None]);
    c.gear.push(new_pick(gear(&rules, "device/erika-elite")));
    let rating = gear(&rules, "device/erika-elite").device_rating;
    assert_eq!(limits(&c), [rating, None]);
}

#[test]
fn jumping_in_takes_a_rigger_interface() {
    let rules = rules();
    let mut c = gunner("vehicle/ford-americar", &[]);
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n";
    c.gear.extend(driver(rig).gear);
    let jumps = |c: &Character| {
        let pool = c.vehicle_pool(&rules, &c.gear[0]).unwrap();
        let mut bonuses = pool.bonuses.iter();
        bonuses.any(|b| b.when == Some("condition/jumped-in"))
    };
    assert!(!jumps(&c));
    let interface = new_pick(gear(&rules, "vehicle-mod/rigger-interface"));
    c.gear[0].with.push(interface);
    assert!(jumps(&c));
}

#[test]
fn the_driver_defends_the_vehicle() {
    let rules = rules();
    let mut c = gunner("vehicle/ford-americar", &[]);
    c.attributes.insert(Attribute::Intuition, 3);
    let of = |c: &Character| {
        let pool = c.driver_defense(&rules, &c.gear[0]);
        let more = pool.bonuses.iter().filter(|b| !b.in_total());
        let more: Vec<_> = more
            .map(|b| (b.kind, b.when.map(str::to_owned), b.by))
            .collect();
        (pool.total(), more)
    };
    assert_eq!(of(&c), (7, Vec::new()));
    assert_eq!(c.evasive_driving(&rules), 3);
    // Combat Sense helps, parrying arrows does not.
    c.magic = Some(
        toml::from_str(
            "type = \"magic-type/adept\"\n[[power]]\nid = \"adept-power/combat-sense\"\nlevel = 2\n\
             [[power]]\nid = \"adept-power/missile-parry\"\nlevel = 1",
        )
        .unwrap(),
    );
    c.attributes.insert(Attribute::Magic, 4);
    assert_eq!(c.test_pool(&rules, Test::Defense).bonuses.len(), 2);
    assert_eq!(of(&c), (9, Vec::new()));
    // A control rig raises the limit where one can jump in.
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n";
    c.gear.extend(driver(rig).gear);
    assert_eq!(of(&c), (9, Vec::new()));
    let interface = new_pick(gear(&rules, "vehicle-mod/rigger-interface"));
    c.gear[0].with.push(interface);
    let jumped_in = (BonusKind::Limit, Some("condition/jumped-in".to_owned()), 2);
    assert_eq!(of(&c), (9, vec![jumped_in]));
}

#[test]
fn alike_drones_have_their_own_weapons() {
    let rules = rules();
    let mut c = gunner(
        "drone/steel-lynx",
        &[(&[0, 0][..], "weapon/ingram-valiant")],
    );
    buy(
        &rules,
        &mut c,
        &vec![],
        new_pick(gear(&rules, "drone/steel-lynx")),
    );
    let armed = |i: usize| c.mounted_weapons(&rules, &c.gear[i]).count();
    assert_eq!([armed(0), armed(1)], [1, 0]);
}

#[test]
fn a_smartgun_on_a_vehicle_helps_who_fires_it() {
    let rules = rules();
    let mut c = gunner(
        "drone/gm-nissan-doberman",
        &[(&[0, 0], "weapon/ares-alpha")],
    );
    let aimed = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        (attack.aim, attack.pool.unwrap().total())
    };
    assert_eq!(aimed(&c), (0, 10));
    c.gear.push(new_pick(gear(&rules, "cyber/smartlink")));
    assert_eq!(aimed(&c), (2, 12));
}

#[test]
fn the_duelist_has_swords_of_its_own() {
    let rules = rules();
    let c = gunner("drone/ares-duelist", &[]);
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
    assert_eq!(attack.damage.unwrap().to_string(), "7P");
    assert_eq!((attack.ap, attack.recoil), (-2, None));
    // Ballistic covers no sword.
    assert_eq!(attack.pool.unwrap().total(), 8);
    assert!(gear.grips(None).is_empty());
}

#[test]
fn factory_parts_are_built_in_until_they_are_bought() {
    let rules = rules();
    let built_in = |pick: &GearPick| pick.built_in(&rules).count();
    let boat = gear(&rules, "vehicle/morgan-cutlass");
    let included = boat.includes.len();
    assert_eq!(built_in(&new_pick(boat)), included + 2);
    let bought = gunner("vehicle/morgan-cutlass", &[]);
    assert_eq!(built_in(&bought.gear[0]), included);
}
