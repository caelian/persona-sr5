use super::*;

/// The packs of an item, each one holding a dose.
fn holding(id: &str, quantity: u8, dose: &str) -> String {
    format!(
        "[[gear]]\nid = \"{id}\"\nquantity = {quantity}\n[[gear.with]]\nid = \"toxin/{dose}\"\n"
    )
}

fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(&format!("{BRICK}\n{gear}")).unwrap();
    c.qualities.clear();
    c
}

fn problems(gear: &str) -> Vec<String> {
    with(gear).check(&rules()).texts()
}

#[test]
fn each_carrier_takes_what_it_can_deliver() {
    let fits = |id: &str, dose: &str| problems(&holding(id, 1, dose)).is_empty();
    for id in [
        "ammo/injection-darts",
        "weapon/injection-bolt",
        "medical/disposable-syringe",
    ] {
        assert!(fits(id, "narcoject") && !fits(id, "seven-7"), "{id}");
    }
    let grenade = "explosive/gas-grenade";
    assert!(fits(grenade, "nausea-gas") && !fits(grenade, "narcoject"));
    for id in ["ammo/dmso-gel-packs", "medical/chem-patch"] {
        assert!(fits(id, "narcoject") && fits(id, "nausea-gas"), "{id}");
    }
    assert!(!fits("explosive/smoke-grenade", "nausea-gas"));
    let twice = holding(grenade, 1, "pepper-punch") + "[[gear.with]]\nid = \"toxin/seven-7\"\n";
    let expected = "gear `explosive/gas-grenade`: holds only one dose each";
    assert_eq!(problems(&twice), [expected]);
}

#[test]
fn doses_are_paid_for_every_one_in_a_pack() {
    let rules = rules();
    let first = |gear: &str| {
        let pick = with(gear).gear.remove(0);
        (pick.cost(&rules), pick.availability(&rules).number)
    };
    // 75 for ten darts, 50 for each dose.
    let darts = holding("ammo/injection-darts", 2, "narcoject");
    assert_eq!(first(&darts), (2 * (75 + 10 * 50), 4));
    // The grenade is sold filled (Core p.435, GRW p.438).
    let grenades = holding("explosive/gas-grenade", 3, "seven-7");
    assert_eq!(first(&grenades), (3 * (40 + 1000), 22));
    let pick = with(&grenades).gear.remove(0);
    let legality = pick.availability(&rules).legality;
    assert_eq!(legality, Some(crate::rules::Legality::Forbidden));
}

#[test]
fn toxins_do_their_power_as_damage() {
    let rules = rules();
    let shot = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let toxin = attack.toxin.map(|t| (t.gear.id.clone(), t.power));
        (attack.dealt().map(|d| d.to_string()), toxin)
    };
    let shown = |damage: Option<&str>, toxin: Option<(&str, u8)>| {
        let toxin = toxin.map(|(id, power)| (format!("toxin/{id}"), power));
        (damage.map(str::to_owned), toxin)
    };
    let pistol = |dose: &str| {
        format!(
            "[[gear]]\nid = \"weapon/parashield-dart-pistol\"\n[[gear.loaded]]\n\
                id = \"ammo/injection-darts\"\ndose = \"toxin/{dose}\"\n"
        )
    };
    let both = holding("ammo/injection-darts", 1, "gamma-scopolamine")
        + &holding("ammo/injection-darts", 1, "narcoject");
    let mut c = with(&(pistol("narcoject") + &both));
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(shot(&c), shown(Some("15S"), Some(("narcoject", 15))));
    c.qualities
        .push(toml::from_str("id = \"quality/poisoner\"").unwrap());
    assert_eq!(shot(&c), shown(Some("16S"), Some(("narcoject", 16))));
    // Without any of these left the others are in it, which do no damage.
    c.gear.truncate(2);
    assert_eq!(shot(&c), shown(None, Some(("gamma-scopolamine", 13))));

    let grenade = with(&holding("explosive/gas-grenade", 1, "seven-7"));
    assert_eq!(shot(&grenade), shown(Some("12P"), Some(("seven-7", 12))));
    // What it is shot with does its own damage as well.
    let bolt = "[[gear]]\nid = \"weapon/light-crossbow\"\n[[gear.loaded]]\n\
        id = \"weapon/injection-bolt\"\n"
        .to_owned();
    let bow = with(&(bolt + &holding("weapon/injection-bolt", 1, "narcoject")));
    assert_eq!(shot(&bow), shown(Some("5P"), Some(("narcoject", 15))));
}
