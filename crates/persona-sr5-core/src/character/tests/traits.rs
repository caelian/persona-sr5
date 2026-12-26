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

const AMBIDEXTROUS: &str = "[[quality]]\nid = \"quality/ambidextrous\"\n";

/// What goes off the dice with each weapon for the off hand, and the Strength used.
fn off_hand(c: &Character) -> Vec<(i32, i32)> {
    let rules = rules();
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let attacks = c.weapons(&rules).map(|(pick, gear, host)| {
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let base = attack.pool.unwrap().base;
        let less = base.iter().find(|(part, _)| *part == BasePart::OffHand);
        (less.map_or(0, |(_, n)| *n), attack.strength)
    });
    attacks.collect()
}

fn held(id: &str, hand: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\nhand = \"{hand}\"\n")
}

#[test]
fn each_ambidextrous_adds_a_main_hand_to_four_arms() {
    let rules = rules();
    let hands = [
        "right",
        "left",
        "both",
        "second-left",
        "second-right",
        "second-both",
    ];
    let weapons = hands
        .map(|hand| held("weapon/ares-predator-v", hand))
        .concat();
    let penalties = |c: &Character| -> Vec<_> { off_hand(c).iter().map(|(n, _)| *n).collect() };
    let mut c = born("nartaki", &weapons);
    assert_eq!(penalties(&c), [0, -2, 0, -2, -2, -2]);
    let named = |hand: &str| format!("{AMBIDEXTROUS}hand = \"{hand}\"\n");
    let twice = named("second-left") + &named("left");
    c.qualities = born("nartaki", &twice).qualities;
    assert_eq!(penalties(&c), [0, 0, 0, 0, -2, 0]);
    assert_eq!(c.off_hands(&rules), [Side::SecondRight]);
    // Without the arms their weapons are held as usual.
    c.qualities.truncate(1);
    c.metatype = "metatype/human".to_owned();
    assert_eq!(penalties(&c), [0; 6]);
    c.main_hand = Side::SecondLeft;
    c.qualities.clear();
    assert_eq!(penalties(&c), [-2, 0, 0, 0, 0, 0]);
}

#[test]
fn ambidextrous_names_its_hand_only_with_four_arms() {
    let rules = rules();
    let problems = |metatype, hands: &[&str]| -> Vec<_> {
        let picks = hands.iter().map(|hand| match *hand {
            "" => AMBIDEXTROUS.to_owned(),
            hand => format!("{AMBIDEXTROUS}hand = \"{hand}\"\n"),
        });
        let errors = born(metatype, &picks.collect::<String>())
            .creation_report(&rules)
            .errors;
        let own = errors
            .iter()
            .filter_map(|e| e.strip_prefix("quality `quality/ambidextrous`: "));
        own.map(str::to_owned).collect()
    };
    let none = Vec::<String>::new();
    assert_eq!(problems("human", &[""]), none);
    assert_eq!(
        problems("human", &["", "left"]),
        ["only once without a second pair of arms"]
    );
    assert_eq!(
        problems("nartaki", &["left", "second-left", "second-right"]),
        none
    );
    assert_eq!(problems("nartaki", &[""]), ["needs a hand"]);
    assert_eq!(problems("nartaki", &["right"]), ["names the main hand"]);
    let twice = AMBIDEXTROUS.repeat(2);
    assert_eq!(
        born("nartaki", &twice).check(&rules),
        ["quality `quality/ambidextrous`: listed twice"]
    );
    let mut c = born("nartaki", &(AMBIDEXTROUS.to_owned() + "hand = \"left\""));
    crate::edit::set_main_hand(&rules, &mut c, Side::Left);
    assert_eq!(c.qualities[0].hand, Some(Side::Right));
}

#[test]
fn cyberarms_replace_the_second_pair_too() {
    let rules = rules();
    let arm = "[[gear]]\nid = \"cyber/obvious-full-arm\"\nstrength = 7\nside = \"second-left\"\n";
    let blades = ["both", "second-both"]
        .map(|hand| held("weapon/katana", hand))
        .concat();
    let c = born("nartaki", &(arm.to_owned() + &blades));
    // (4 + 7) / 2, rounded up.
    assert_eq!(off_hand(&c), [(0, 4), (-2, 6)]);
    let missing = |c: &Character| {
        let errors = c.creation_report(&rules).errors;
        errors
            .iter()
            .any(|e| e.contains("there is no second left arm"))
    };
    assert!(!missing(&c) && missing(&born("human", arm)));
    let mut c = born("nartaki", "");
    let limb = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    for id in ["cyber/obvious-full-arm", "cyber/obvious-full-leg"].repeat(4) {
        let side = c.side_for(&rules, limb(id));
        c.gear.push(GearPick {
            side,
            ..crate::edit::gear::new_pick(limb(id))
        });
    }
    let arms: Vec<_> = c.gear.iter().step_by(2).filter_map(|p| p.side).collect();
    assert_eq!(arms, Side::ALL);
    // A third leg has no place.
    assert_eq!(c.gear[5].side, Some(Side::Left));
}
