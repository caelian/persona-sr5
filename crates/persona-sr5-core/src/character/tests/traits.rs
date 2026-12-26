use super::*;

/// A point-buy character with 4 in every attribute, and this in the file.
fn born(metatype: &str, picks: &str) -> Character {
    let head = format!(
        "name = \"A\"\nmetatype = \"metatype/{metatype}\"\ncreation.method = \"point-buy\"\nrules.books = [\"book/rf\"]\n"
    );
    let mut c = Character::from_toml(&(head + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 4)).into();
    c
}

#[test]
fn some_metavariants_are_faster() {
    let rules = rules();
    let moves = |metatype| {
        let d = born(metatype, "").derived(&rules);
        (d.walk, d.run, d.sprint_per_hit)
    };
    assert_eq!(moves("human"), (8, 16, 2));
    assert_eq!(moves("troll"), (8, 16, 1));
    assert_eq!(moves("wakyambi"), (12, 24, 3));
    assert_eq!(moves("satyr"), (8, 24, 3));
}

#[test]
fn natural_weapons_attack() {
    let rules = rules();
    let attacks = |c: &Character| -> Vec<_> {
        let attacks = c.natural_attacks(&rules).map(|(q, _, a)| {
            let dice = a.pool.map(|pool| pool.total());
            let damage = a.damage.unwrap().to_string();
            (q.id.clone(), dice, damage, a.ap, a.reach)
        });
        attacks.collect()
    };
    assert_eq!(attacks(&born("ork", "")), []);
    let fangs = |dice| {
        (
            "quality/fangs".to_owned(),
            Some(dice),
            "5P".to_owned(),
            0,
            -1,
        )
    };
    assert_eq!(attacks(&born("hobgoblin", "")), [fangs(3)]);
    let horns = |dice| {
        (
            "quality/goring-horns".to_owned(),
            dice,
            "6P".to_owned(),
            -1,
            0,
        )
    };
    assert_eq!(attacks(&born("minotaur", "")), [horns(None)]);
    let trained = |detail| {
        let skill = "[[skill]]\nid = \"skill/exotic-melee-weapon\"\nrating = 2\n";
        born("minotaur", &format!("{skill}detail = \"{detail}\""))
    };
    for detail in ["Horns", "hörner"] {
        assert_eq!(attacks(&trained(detail)), [horns(Some(6))], "{detail}");
    }
    assert_eq!(attacks(&trained("Whip")), [horns(None)]);
}

#[test]
fn satyrs_kick_harder() {
    let rules = rules();
    let attacks = |metatype| -> Vec<_> {
        let c = born(metatype, "");
        let attacks = c.unarmed(&rules).into_iter();
        attacks.map(|a| (a.limb, a.damage)).collect()
    };
    assert_eq!(attacks("ork"), [(None, 4)]);
    assert_eq!(attacks("satyr"), [(None, 4), (Some("kick".to_owned()), 6)]);
}

#[test]
fn traits_change_armor_monitor_and_dice() {
    let rules = rules();
    let derived = |metatype| born(metatype, "").derived(&rules);
    let human = derived("human");
    assert_eq!(derived("giant").armor, human.armor + 2);
    let gnome = derived("gnome");
    assert_eq!(gnome.physical_monitor, human.physical_monitor - 2);
    assert_eq!(gnome.stun_monitor, human.stun_monitor);
    let situational = situational_of(&born("gnome", ""), &rules);
    for when in ["resisting-spells", "unresisted-spells"] {
        assert!(situational.contains(&(format!("condition/{when}"), 4)));
    }
    let dice = |metatype, skill: &str| {
        let c = born(metatype, "");
        skill_dice(&c, &rules, skill).total()
    };
    for (skill, less) in [("pistols", 1), ("gunnery", 1), ("sneaking", 0)] {
        let skill = format!("skill/{skill}");
        assert_eq!(dice("cyclops", &skill), dice("human", &skill) - less);
    }
}

#[test]
fn long_limbs_need_dearer_clothes() {
    let rules = rules();
    let cost = |metatype, gear: &str| born(metatype, gear).nuyen_spent(&rules);
    // Only the jacket itself, not what is in it.
    let jacket = "[[gear]]\nid = \"armor/armor-jacket\"\nquantity = 2\n[[gear.with]]\nid = \"protection/nonconductivity\"\nrating = 2\n";
    let plain = cost("elf", jacket);
    assert_eq!(cost("wakyambi", jacket), plain + 200);
    let knife = "[[gear]]\nid = \"blade/knife\"\n";
    assert_eq!(cost("wakyambi", knife), cost("elf", knife));
}

#[test]
fn traits_rule_out_what_they_do_not_go_with() {
    let rules = rules();
    let unmet = |metatype, picks: &str, id: &str| {
        let report = born(metatype, picks).creation_report(&rules);
        let unmet = format!("quality `quality/{id}`: requirements not met");
        report.errors.contains(&unmet)
    };
    let gear = |id| format!("[[gear]]\nid = \"{id}\"\nrating = 1\n");
    assert!(!unmet("wakyambi", "", "celerity"));
    for id in ["bio/muscle-toner", "cyber/obvious-full-leg"] {
        assert!(unmet("wakyambi", &gear(id), "celerity"), "{id}");
    }
    assert!(unmet("giant", &gear("bio/orthoskin"), "bark-skin"));
    let resistance = "[[quality]]\nid = \"quality/magic-resistance\"\nrating = 1\n";
    assert!(!unmet("dwarf", resistance, "magic-resistance"));
    assert!(unmet("gnome", resistance, "magic-resistance"));
}
