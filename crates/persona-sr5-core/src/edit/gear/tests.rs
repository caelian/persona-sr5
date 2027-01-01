use super::*;

fn pick(rules: &Rules, id: &str) -> GearPick {
    new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
}

#[test]
fn parts_are_bought_into_their_item_once_they_fit() {
    let (rules, mut c) = rules_and_human();
    let mut eyes = pick(&rules, "cyber/cybereyes");
    eyes.grade = Grade::Alphaware;
    c.gear = vec![eyes];
    let smartlink = rules.gear.iter().find(|g| g.id == "cyber/smartlink");
    let smartlink = smartlink.unwrap();
    let part = new_part(&rules, smartlink, &c.gear[0]).in_grade(Grade::Alphaware);
    assert_eq!(misfit(&rules, &c, &[0], smartlink, part.rating), None);
    buy(&rules, &mut c, &vec![0], part);
    // The grade stays with the implant.
    assert_eq!(c.gear[0].with[0].grade, Grade::Standard);
    let full = misfit(&rules, &c, &[0], smartlink, None).unwrap();
    assert_eq!(full, "Needs 3 Capacity, 1 left");
}

#[test]
fn cyberguns_take_only_what_fits_them_and_their_limb() {
    let (rules, mut c) = rules_and_human();
    let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    let into = |part: &str, host: &str| gear(part).goes_into(gear(host));
    assert!(
        into("cyber/hold-out", "cyber/obvious-foot")
            && into("cyber/hold-out", "cyber/obvious-torso")
    );
    assert!(
        !into("cyber/hold-out", "cyber/obvious-skull")
            && !into("cyber/spurs", "cyber/obvious-foot")
    );
    assert!(into("cyber/silencer", "cyber/heavy-pistol"));
    assert!(!into("cyber/silencer", "cyber/shotgun"));
    assert!(!into("cyber/silencer", "weapon/ares-predator-v"));
    assert!(
        !into("accessory/silencer", "cyber/heavy-pistol")
            && !into("accessory/laser-sight", "cyber/shotgun")
    );

    c.gear = vec![pick(&rules, "cyber/synthetic-lower-arm")];
    buy(&rules, &mut c, &vec![0], pick(&rules, "cyber/light-pistol"));
    let misfit = |c: &Character, id: &str| misfit(&rules, c, &[0, 0], gear(id), None);
    let full = misfit(&c, "cyber/silencer").unwrap();
    assert_eq!(full, "Needs 2 Capacity, 1 left");
    assert_eq!(misfit(&c, "cyber/external-clip-port"), None);
    // In the body there is no Capacity to run out of.
    c.gear.push(pick(&rules, "cyber/light-pistol"));
    buy(
        &rules,
        &mut c,
        &vec![1],
        pick(&rules, "cyber/external-clip-port"),
    );
    assert_eq!(room(&rules, &c.gear, &[1]), None);
    let again = super::misfit(&rules, &c, &[1], gear("cyber/external-clip-port"), None);
    assert_eq!(again.unwrap(), "Only one goes in");
    let weapons = |c: &Character| c.weapons(&rules).count();
    assert_eq!(weapons(&c), 2);
    // Implants are inert in dracoform.
    c.shifted = true;
    assert_eq!(weapons(&c), 0);
}

#[test]
fn a_part_replaces_nothing_with_parts_of_its_own() {
    let (rules, _) = rules_and_human();
    // `buy` doesn't ask before it drops what the part includes.
    let parts = || rules.gear.iter().filter(|g| g.fits.is_some());
    for part in parts() {
        // Only another part of the same host can be replaced.
        let beside = |g: &&Gear| {
            let mut hosts = rules.gear.iter();
            hosts.any(|host| part.goes_into(host) && g.goes_into(host))
        };
        let replaced = parts().filter(|g| part.includes.contains(&g.id));
        for host in replaced.filter(beside) {
            assert!(!rules.gear.iter().any(|g| g.goes_into(host)), "{}", host.id);
        }
    }
}

#[test]
fn licences_keep_to_the_rating_of_their_sin() {
    let (rules, _) = rules_and_human();
    let licence = rules
        .gear
        .iter()
        .find(|g| g.id == "identity/fake-license")
        .unwrap();
    let mut sin = pick(&rules, "identity/fake-sin");
    sin.rating = Some(4);
    sin.with = vec![
        new_part(&rules, licence, &sin),
        pick(&rules, "identity/fake-license"),
    ];
    let ratings = |sin: &GearPick| [sin.rating, sin.with[0].rating, sin.with[1].rating];
    assert_eq!(ratings(&sin), [Some(4), Some(4), Some(1)]);
    set_rating(&rules, &mut sin, 3);
    assert_eq!(ratings(&sin), [Some(3), Some(3), Some(1)]);
}

#[test]
fn sensor_functions_keep_to_the_rating_of_their_sensor() {
    let (rules, _) = rules_and_human();
    let function = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    let mut sensor = pick(&rules, "sensor/single");
    sensor.with = vec![new_part(&rules, function("sensor/camera"), &sensor)];
    assert_eq!(sensor.with[0].rating, Some(2));
    set_rating(&rules, &mut sensor, 4);
    assert_eq!(sensor.with[0].rating, Some(4));
    assert_eq!(
        new_part(&rules, function("sensor/ultrasound"), &sensor).rating,
        None
    );
}

#[test]
fn removing_an_item_names_its_parts() {
    let (rules, mut c) = rules_and_human();
    let mut link = pick(&rules, "device/meta-link");
    link.with.push(pick(&rules, "device/sim-module"));
    c.gear = vec![link.clone(), link];
    let lost = |place| {
        let mut after = c.clone();
        remove(&mut after, &place);
        losses(&rules, &c, &after)
    };
    assert_eq!(lost(vec![0]), ["Sim module"]);
    assert!(lost(vec![1, 0]).is_empty());

    let mut helmet = pick(&rules, "armor/full-helmet");
    helmet.with.push(pick(&rules, "device/trodes"));
    let mut suit = pick(&rules, "armor/full-body-armor");
    suit.with = vec![pick(&rules, "armor/insulation"), helmet];
    c.gear.push(suit);
    let lost = |place| {
        let mut after = c.clone();
        remove(&mut after, &place);
        losses(&rules, &c, &after)
    };
    assert_eq!(lost(vec![2]), ["Insulation", "Full helmet", "Trodes"]);
    assert_eq!(lost(vec![2, 1]), ["Trodes"]);
    assert!(lost(vec![2, 1, 0]).is_empty());
}

#[test]
fn limbs_are_customized_from_their_usual_values() {
    let (rules, c) = rules_and_human();
    assert_eq!(limb_range(&rules, &c, Attribute::Agility), 3..=6);
    let mut arm = pick(&rules, "cyber/obvious-full-arm");
    customize_limb(&mut arm, Attribute::Agility, 5);
    customize_limb(&mut arm, Attribute::Strength, 4);
    assert_eq!((arm.strength, arm.agility), (Some(4), Some(5)));
    assert_eq!(arm.cost(&rules), 30_000);
    customize_limb(&mut arm, Attribute::Strength, 3);
    assert_eq!((arm.strength, arm.agility), (None, Some(5)));
}

#[test]
fn limbs_trade_sides() {
    let (rules, mut c) = rules_and_human();
    for id in [
        "cyber/obvious-hand",
        "cyber/synthetic-lower-arm",
        "cyber/obvious-foot",
    ] {
        let mut limb = pick(&rules, id);
        limb.side = c.side_for(&rules, limb.gear(&rules).unwrap());
        assert_eq!(barred(&rules, &c, &limb), None);
        c.gear.push(limb);
    }
    let sides = |c: &Character| c.gear.iter().map(|p| p.side.unwrap()).collect::<Vec<_>>();
    use Side::{Left, Right};
    assert_eq!(sides(&c), [Left, Right, Left]);
    let taken = barred(&rules, &c, &c.gear[0]);
    assert_eq!(taken.unwrap(), "The left arm is replaced already");
    set_side(&rules, &mut c, 0, Right);
    assert_eq!(sides(&c), [Right, Left, Left]);
    set_side(&rules, &mut c, 2, Right);
    assert_eq!(sides(&c), [Right, Left, Right]);
    // Also for one that has none yet.
    c.gear[0].side = None;
    set_side(&rules, &mut c, 0, Left);
    assert_eq!(sides(&c), [Left, Right, Right]);
    assert!(!c.check(&rules).iter().any(|p| p.contains("gear")));
}

#[test]
fn prices_stay_within_what_the_item_costs() {
    let (rules, mut c) = rules_and_human();
    c.gear = vec![pick(&rules, "clothing/clothing")];
    for (typed, price) in [(1500, Some(1500)), (999_999, Some(100_000)), (5, None)] {
        set_price(&rules, &mut c, &vec![0], typed);
        assert_eq!(c.gear[0].price, price, "{typed}");
    }
}

#[test]
fn included_items_are_free_and_go_unasked() {
    let (rules, mut c) = rules_and_human();
    let hot_sim = |g: &&Gear| g.includes == ["device/hot-sim-module"];
    let with_hot_sim = rules.gear.iter().filter(hot_sim).map(|g| g.category);
    let (decks, consoles): (Vec<_>, Vec<_>) =
        with_hot_sim.partition(|c| *c == GearCategory::Cyberdecks);
    assert_eq!((decks.len(), consoles.len()), (9, 11));
    let deck = pick(&rules, "device/erika-mcd-1");
    assert_eq!(
        deck.gear(&rules).unwrap().includes,
        ["device/hot-sim-module"]
    );
    assert_eq!(
        (deck.cost(&rules), deck.availability(&rules).number),
        (49_500, 3)
    );
    assert!(!deck.gear(&rules).unwrap().features.is_empty());
    c.gear = vec![deck];
    let mut after = c.clone();
    remove(&mut after, &vec![0]);
    assert!(losses(&rules, &c, &after).is_empty());

    let mut link = pick(&rules, "device/meta-link");
    link.with.push(pick(&rules, "device/sim-module"));
    let hot = pick(&rules, "device/hot-sim-module");
    let includes = &hot.gear(&rules).unwrap().includes;
    fit_part(&mut link, hot.clone(), includes);
    assert_eq!(link.with, [hot]);
    assert_eq!(link.cost(&rules), 350);
}

#[test]
fn point_buy_pays_the_gear_with_karma() {
    let (rules, mut c) = rules_and_human();
    set_method(&rules, &mut c, CreationMethod::Priority);
    c.gear = vec![pick(&rules, "device/erika-mcd-1")];
    set_method(&rules, &mut c, CreationMethod::PointBuy);
    assert_eq!((c.gear_karma, c.nuyen(&rules)), (25, 50_000));
}
