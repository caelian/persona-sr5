use super::*;
use crate::edit::gear::{misfit, new_pick, pick_at};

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
        let pool = c.vehicle_pool(&rules, gear.vehicle.as_ref().unwrap())?;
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
        let c = driver(&vehicle(id, parts));
        (c.gear[0].weapon_mounts(&rules).unwrap(), c.check(&rules))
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
    assert_eq!(car.check(&rules), Vec::<String>::new());
    assert_eq!(car.gear[0].cost(&rules), 16_000 + 2_500 + 500);
    let mount = pick_at(&car.gear, &[0, 0]).unwrap();
    assert_eq!(mount.availability(&rules).number, 9);

    let drone = driver(&vehicle(
        "drone/mct-nissan-roto-drone",
        &(part("vehicle-mod/standard-weapon-mount") + manual),
    ));
    let problem = "gear `vehicle-mod/standard-weapon-mount`: `vehicle-mod/manual-operation` is not for drones";
    assert_eq!(drone.check(&rules), [problem]);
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
        (c.gear[0].sensor(&rules).unwrap(), c.check(&rules).len())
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
    let of = |id: &str, parts: &str| driver(&vehicle(id, parts)).check(&rules).len();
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
