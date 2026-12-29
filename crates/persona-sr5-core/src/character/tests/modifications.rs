use super::*;
use crate::edit::{gear, qualities};

const MODIFIED: &str = "quality/special-modifications";

fn quality(id: &str, more: &str) -> QualityPick {
    toml::from_str(&format!("id = \"{id}\"\n{more}")).unwrap()
}

/// Agility 4 and Strength 5, with only this gear and two levels of the quality.
fn owner(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    c.rules.books = vec!["book/btb".into(), "book/ht".into(), "book/sg".into()];
    c.qualities = vec![quality(MODIFIED, "rating = 2")];
    c.attributes.insert(Attribute::Agility, 4);
    c.attributes.insert(Attribute::Strength, 5);
    c
}

fn weapon(id: &str, modifications: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\nmodifications = [{modifications}]\n")
}

fn problems(c: &Character) -> Vec<String> {
    let report = c.creation_report(&rules());
    let mut problems = report.errors.texts();
    problems.extend(c.check(&rules()).texts());
    problems.retain(|p| p.contains("modif"));
    problems
}

#[test]
fn modifications_improve_the_weapon() {
    let rules = rules();
    let first = |c: &Character| {
        let (pick, gear, host) = c.weapons(&rules).next().unwrap();
        let weapon = &gear.weapons[0];
        let attack = c.attack(&rules, pick, host, weapon);
        let rounds = weapon.ammo.first().map(|m| pick.capacity_of(m.rounds));
        let conceal = pick.concealability(&rules);
        let damage = attack.damage.unwrap().to_string();
        let values = (damage, attack.ap, attack.accuracy, attack.reach);
        (values, attack.recoil, rounds, conceal)
    };
    // 8P, AP -1, RC 1 + Strength 5 / 3, 15 (c).
    let plain = first(&owner(&weapon("weapon/ares-predator-v", "")));
    let expected = (("8P".into(), -1, 0, 0), Some([3, 3]), Some(15), Some(0));
    assert_eq!(plain, expected);
    let all = r#""damage", "armor-penetration", "armor-penetration""#;
    let c = owner(&weapon("weapon/ares-predator-v", all));
    assert_eq!(problems(&c), Vec::<String>::new());
    assert_eq!(first(&c).0, ("9P".into(), -3, 0, 0));
    let all = r#""accuracy", "recoil-compensation", "ammunition", "concealability""#;
    let c = owner(&weapon("weapon/ares-predator-v", all));
    assert_eq!(problems(&c), Vec::<String>::new());
    let expected = (("8P".into(), -1, 1, 0), Some([4, 4]), Some(23), Some(-1));
    assert_eq!(first(&c), expected);
    let c = owner(&weapon("weapon/katana", r#""reach", "reach""#));
    assert_eq!(first(&c).0.3, 3);
}

#[test]
fn a_pilot_does_not_profit_from_modifications() {
    let rules = rules();
    let mount = "[[gear]]\nid = \"drone/steel-lynx\"\n[[gear.with]]\n\
        id = \"vehicle-mod/heavy-weapon-mount\"\nfactory = true\n[[gear.with.with]]\n\
        id = \"weapon/ak-97\"\nmodifications = [\"damage\"]\n[[gear.with]]\n\
        id = \"software/targeting-autosoft\"\nrating = 3\nmodel = \"weapon/ak-97\"\n";
    let c = owner(mount);
    let (pick, gear, host) = c.weapons(&rules).next().unwrap();
    let weapon = &gear.weapons[0];
    let damage = |attack: AttackValues| attack.damage.unwrap().to_string();
    assert_eq!(damage(c.attack(&rules, pick, host, weapon)), "11P");
    let itself = c.attack_by_itself(&rules, pick, host, weapon).unwrap();
    assert_eq!(damage(itself), "10P");
}

#[test]
fn one_weapon_has_as_many_modifications_as_the_quality_gives() {
    let over = owner(&weapon(
        "weapon/katana",
        r#""damage", "damage", "accuracy""#,
    ));
    let expected = "gear `weapon/katana`: special modifications for 5 points, 4 available";
    assert_eq!(problems(&over), [expected]);
    let two = [
        weapon("weapon/katana", "\"damage\""),
        weapon("weapon/knife", "\"damage\""),
    ];
    let expected = "gear `weapon/knife`: only one weapon can have special modifications";
    assert_eq!(problems(&owner(&two.concat())), [expected]);
    let pair = weapon("weapon/knife", "\"damage\"") + "quantity = 2\n";
    let expected = "gear `weapon/knife`: only one of them can be modified";
    assert_eq!(problems(&owner(&pair)), [expected]);
    // A blade holds no ammunition, armor is no weapon.
    for id in ["weapon/katana", "armor/lined-coat"] {
        let expected = format!("gear `{id}`: has nothing for the modification Ammunition");
        assert_eq!(problems(&owner(&weapon(id, "\"ammunition\""))), [expected]);
    }
}

#[test]
fn modifications_are_stopped_where_they_would_be_a_problem() {
    let rules = rules();
    let gear = [weapon("weapon/katana", ""), weapon("weapon/knife", "")];
    let mut c = owner(&gear.concat());
    let stopped = |c: &Character, i: usize, wanted: &[WeaponModification]| {
        gear::modifications_stopped_by(&rules, c, &[i], wanted)
    };
    let damage = WeaponModification::Damage;
    assert_eq!(stopped(&c, 0, &[damage, damage]), None);
    let points = Some("Needs 6 of 4 points".to_owned());
    assert_eq!(stopped(&c, 0, &[damage; 3]), points);
    assert!(stopped(&c, 0, &[WeaponModification::Ammunition]).is_some());
    gear::set_modifications(&mut c, &vec![0], vec![damage]);
    assert_eq!(stopped(&c, 0, &[damage, damage]), None);
    assert!(stopped(&c, 1, &[damage]).is_some());
    c.gear.swap(0, 1);
    c.gear.pop();
    c.gear[0].quantity = 2;
    assert!(stopped(&c, 0, &[damage]).is_some());
}

#[test]
fn a_dead_sin_comes_with_the_quality() {
    let rules = rules();
    let mut c = owner("");
    let pick = quality("quality/dead-sin", "");
    let paid = c.nuyen_spent(&rules);
    qualities::add(&rules, &mut c, pick.clone(), Repeatable::Never);
    let [sin] = &c.gear[..] else { panic!() };
    assert_eq!((sin.rating, sin.with.len()), (Some(3), 4));
    assert!(sin.with.iter().all(|p| p.rating == Some(3)));
    assert_eq!(c.nuyen_spent(&rules), paid);
    assert_eq!(sin.availability(&rules).number, 0);
    // Only the names are missing.
    let problems = c.check(&rules).texts();
    assert_eq!(problems.len(), 5);
    assert!(problems.iter().all(|p| p.ends_with("needs a detail")));
    c.gear[0].detail = Some(Picked::custom("Jane Doe"));
    for part in &mut c.gear[0].with {
        part.detail = Some(Picked::listed("firearms"));
    }
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());

    // Bought licences don't change what it is, less than it came with does.
    let mut bought = c.gear[0].with[0].clone();
    bought.factory = false;
    c.gear[0].with.push(bought);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert!(c.nuyen_spent(&rules) > paid);
    let mut less = c.clone();
    less.gear[0].with.remove(0);
    assert_eq!(less.check(&rules).texts().len(), 2);

    let i = c.qualities.iter().position(|q| q.id == pick.id).unwrap();
    let mut orphan = c.clone();
    orphan.qualities.remove(i);
    let expected = "gear `identity/fake-sin`: does not come with anything";
    assert_eq!(orphan.check(&rules).texts(), [expected]);
    let before = c.clone();
    qualities::remove(&rules, &mut c, i);
    assert_eq!(c.gear, []);
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    // The licence that was paid for goes along.
    let lost = crate::edit::losses(&rules, &before, &c);
    assert_eq!(lost, ["Fake license"]);
}

#[test]
fn missile_mastery_throws_everyday_items() {
    let rules = rules();
    let mut c = owner("");
    c.skills = vec![toml::from_str("id = \"skill/throwing-weapons\"\nrating = 3").unwrap()];
    assert_eq!(c.power_attacks(&rules).count(), 0);
    let magic = "type = \"magic-type/adept\"\n[[power]]\nid = \"adept-power/missile-mastery\"";
    c.magic = Some(toml::from_str(magic).unwrap());
    let attacks: Vec<_> = c.power_attacks(&rules).collect();
    let [(_, _, attack)] = &attacks[..] else {
        panic!()
    };
    // Strength 5 and Agility 4 + 3, with the +1 for throwing weapons on both.
    assert_eq!(attack.damage.unwrap().to_string(), "6P or S");
    assert_eq!((attack.ap, attack.range), (0, None));
    let pool = attack.pool.as_ref().unwrap();
    assert_eq!((pool.base(), pool.total()), (7, 8));
    assert_eq!(attack.accuracy, 0);
    // What changes all limits changes that of an improvised weapon too.
    let bliss = "id = \"drug/bliss\"\nquantity = 1\ntaken = \"in-effect\"";
    c.gear.push(toml::from_str(bliss).unwrap());
    let (_, _, attack) = c.power_attacks(&rules).next().unwrap();
    assert_eq!(attack.accuracy, -1);
}

#[test]
fn slum_rats_hide_things_better() {
    let rules = rules();
    let mut c = owner("");
    assert_eq!(c.hiding(&rules), None);
    c.qualities.push(quality("quality/barrens-rat", ""));
    assert_eq!(c.hiding(&rules), Some((-1, 2)));
    c.attributes.insert(Attribute::Agility, 5);
    assert_eq!(c.hiding(&rules), Some((-1, 3)));
}
