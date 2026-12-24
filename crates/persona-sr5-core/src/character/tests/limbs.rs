use super::*;

/// Brick, a troll (Body 7, Strength 5), with only this gear, the limbs on the free side.
fn with(gear: &str) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear = Character::from_toml(&format!("{BRICK}\n{gear}"))
        .unwrap()
        .gear;
    let rules = rules();
    for i in 0..c.gear.len() {
        let side = c.gear[i].gear(&rules).and_then(|g| c.side_for(&rules, g));
        c.gear[i].side = side;
    }
    c
}

/// A limb with parts of a Rating each.
fn limb(id: &str, parts: &[(&str, u8)]) -> String {
    let mut text = format!("[[gear]]\nid = \"{id}\"\n");
    for (part, rating) in parts {
        text += &format!("[[gear.with]]\nid = \"{part}\"\nrating = {rating}\n");
    }
    text
}

/// What is wrong with the gear at creation, besides price and availability.
fn errors(c: &Character, rules: &Rules) -> Vec<String> {
    let errors = c.creation_report(rules).errors.into_iter();
    let errors = errors.filter(|e| e.starts_with("gear"));
    errors
        .filter(|e| !e.contains("availability") && !e.contains("nuyen"))
        .collect()
}

#[test]
fn limbs_add_boxes_to_the_physical_monitor() {
    let rules = rules();
    let more = |ids: &[&str]| {
        let gear: String = ids.iter().map(|id| limb(id, &[])).collect();
        let (c, bare) = (with(&gear), with(""));
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let (d, bare) = (c.derived(&rules), bare.derived(&rules));
        assert_eq!(d.stun_monitor, bare.stun_monitor);
        d.physical_monitor - bare.physical_monitor
    };
    assert_eq!(more(&["obvious-hand", "synthetic-foot"]), 0);
    assert_eq!(more(&["obvious-lower-arm"]), 1);
    assert_eq!(more(&["obvious-lower-arm", "synthetic-lower-leg"]), 1);
    assert_eq!(more(&["obvious-full-arm", "obvious-lower-arm"]), 2);
    assert_eq!(more(&["obvious-torso", "synthetic-skull"]), 2);
    let mut shifted = with(&limb("obvious-full-arm", &[]));
    shifted.shifted = true;
    assert_eq!(shifted.limb_boxes(&rules), 0);
}

#[test]
fn a_limb_has_strength_and_agility_of_its_own() {
    let rules = rules();
    let gear = "[[gear]]\nid = \"obvious-full-arm\"\nstrength = 9\ngrade = \"alphaware\"\n\
        [[gear.with]]\nid = \"limb-strength\"\nrating = 3\n";
    let c = with(gear);
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(errors(&c, &rules), Vec::<String>::new());
    let arm = &c.gear[0];
    // Beyond the usual +4, and nothing to the body's.
    assert_eq!(arm.limb_attribute(&rules, Attribute::Strength), Some(12));
    assert_eq!(arm.limb_attribute(&rules, Attribute::Agility), Some(3));
    assert_eq!(arm.limb_attribute(&rules, Attribute::Body), None);
    let bare = with("");
    let strength = |c: &Character| c.attribute(&rules, Attribute::Strength);
    assert_eq!(strength(&c), strength(&bare));
    assert_eq!(
        c.derived(&rules).physical_limit,
        bare.derived(&rules).physical_limit
    );
    // 15,000 + 6 x 5,000 + 3 x 6,500, all of it alphaware.
    assert_eq!(arm.cost(&rules), (45_000 + 19_500) * 6 / 5);
    assert_eq!(arm.availability(&rules).number, 4 + 6 + 2);
    assert_eq!(c.essence(&rules).to_string(), "5.2");
    let back = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(back.gear, c.gear);
}

#[test]
fn customizing_stays_within_the_natural_maximum() {
    let rules = rules();
    let arm = |more: &str| with(&format!("[[gear]]\nid = \"obvious-hand\"\n{more}"));
    assert_eq!(
        errors(&arm("agility = 6"), &rules),
        ["gear `obvious-hand`: agility 6, at most 5"]
    );
    assert_eq!(
        arm("strength = 3").check(&rules),
        ["gear `obvious-hand`: needs no strength up to 3"]
    );
    assert_eq!(
        with("[[gear]]\nid = \"datajack\"\nagility = 4").check(&rules),
        ["gear `datajack`: takes no agility"]
    );
}

#[test]
fn a_limb_replaces_one_place() {
    let rules = rules();
    let mut c = with(&(limb("obvious-full-arm", &[]) + &limb("obvious-hand", &[])));
    assert_eq!(c.check(&rules), Vec::<String>::new());
    let hand = c.gear[1].clone();
    assert_eq!(c.place_taken(&rules, &hand), Some("right arm".to_owned()));
    let foot = with(&limb("obvious-foot", &[])).gear.remove(0);
    assert_eq!(c.place_taken(&rules, &foot), None);
    c.gear.push(hand);
    c.gear.push(GearPick {
        quantity: 2,
        ..foot
    });
    assert_eq!(
        c.check(&rules),
        [
            "gear `obvious-hand`: the right arm is replaced already",
            "gear `obvious-foot`: one entry for each limb"
        ]
    );
    let mut c = with(&(limb("obvious-hand", &[]) + &limb("obvious-skull", &[])));
    c.gear[1].side = c.gear[0].side.take();
    assert_eq!(
        c.check(&rules),
        [
            "gear `obvious-hand`: needs a side",
            "gear `obvious-skull`: takes no side"
        ]
    );
}

#[test]
fn limb_armor_adds_up_and_weighs_nothing() {
    let rules = rules();
    let bare = with("").derived(&rules);
    let c = with(
        &(limb("obvious-full-arm", &[("limb-armor", 3)])
            + &limb("obvious-full-leg", &[("limb-armor", 3)])),
    );
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(c.derived(&rules).armor, bare.armor + 6);
    assert_eq!(c.worn_armor(&rules).accessories, 0);
    let twice = with(&limb(
        "obvious-full-arm",
        &[("limb-armor", 1), ("limb-armor", 2)],
    ));
    assert_eq!(
        twice.check(&rules),
        ["gear `obvious-full-arm`: only one `limb-armor` goes in"]
    );
}

#[test]
fn jacks_work_as_a_pair() {
    let rules = rules();
    let legs = |ratings: &[u8]| {
        let legs = ratings.iter();
        let legs = legs.map(|r| limb("obvious-full-leg", &[("hydraulic-jacks", *r)]));
        with(&legs.collect::<String>())
    };
    let limits = |c: &Character| {
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let running = skill_dice(c, &rules, "running");
        of(&running, BonusKind::Limit)
    };
    let wrong = ["gear `hydraulic-jacks`: needs the same rating in both legs"];
    for alone in [&[4][..], &[4, 3]] {
        assert_eq!(errors(&legs(alone), &rules), wrong);
        assert!(limits(&legs(alone)).is_empty());
    }
    let pair = legs(&[4, 4]);
    assert_eq!(errors(&pair, &rules), Vec::<String>::new());
    assert_eq!(
        limits(&pair),
        [(Some("jumping-or-sprinting".to_owned()), 4)]
    );
    let dice = |c: &Character| {
        let dice = c.situational_dice(&rules).into_iter();
        let dice = dice.filter(|b| b.when == Some("jumping-sprinting-or-lifting"));
        dice.map(|b| b.by).collect::<Vec<_>>()
    };
    assert_eq!(dice(&pair), [1]);
    // The die needs WiFi in both legs.
    for leg in [0, 1] {
        let mut offline = pair.clone();
        offline.gear[leg].with[0].offline = true;
        assert_eq!(dice(&offline), [0; 0]);
        assert_eq!(limits(&offline), limits(&pair));
    }
}

#[test]
fn only_what_has_a_capacity_cost_goes_into_a_limb() {
    let rules = rules();
    let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    let (arm, leg, skull) = (
        gear("obvious-hand"),
        gear("obvious-foot"),
        gear("obvious-skull"),
    );
    for id in ["microbomb", "implanted-commlink", "internal-air-tank"] {
        assert!(gear(id).goes_into(arm) && gear(id).goes_into(skull), "{id}");
        assert!(gear(id).sold_alone(), "{id}");
    }
    for id in ["datajack", "orthoskin", "muscle-replacement"] {
        assert!(!gear(id).goes_into(arm), "{id}");
    }
    assert!(gear("cyberarm-slide").goes_into(arm) && !gear("cyberarm-slide").goes_into(leg));
    assert!(gear("hydraulic-jacks").goes_into(leg) && !gear("hydraulic-jacks").goes_into(skull));
    // A limb is no organ: what is sold beside it doesn't belong into it.
    let c = with(&(limb("obvious-full-arm", &[]) + &limb("obvious-lower-leg", &[])));
    assert_eq!(c.check(&rules), Vec::<String>::new());
    // The commlink inside keeps its price, the implant is a part without Essence.
    let c = with(
        "[[gear]]\nid = \"obvious-hand\"\n[[gear.with]]\nid = \"implanted-commlink\"\n\
         [[gear.with.with]]\nid = \"meta-link\"\n",
    );
    assert_eq!(c.check(&rules), Vec::<String>::new());
    assert_eq!(c.essence(&rules).to_string(), "5.75");
    assert_eq!(c.nuyen_spent(&rules), 5000 + 2000 + 100);
}

#[test]
fn unarmed_damage_goes_by_what_hits() {
    let rules = rules();
    let attacks = |gear: &str| {
        let c = with(gear);
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let attacks = c.unarmed(&rules).into_iter();
        let attacks = attacks.map(|a| (a.limb.unwrap_or_default(), a.damage, a.kind));
        attacks.collect::<Vec<_>>()
    };
    let body = |damage, kind| (String::new(), damage, kind);
    let physical = |limb: &str, damage| (limb.to_owned(), damage, UnarmedKind::Physical);
    let stun = body(5, UnarmedKind::Stun);
    assert_eq!(attacks(""), std::slice::from_ref(&stun));
    // A full limb has its own Strength, weaker or not; behind a hand is the body's.
    let gear = limb("obvious-full-arm", &[("limb-strength", 3)])
        + &limb("synthetic-full-leg", &[])
        + &limb("obvious-hand", &[("limb-strength", 1)])
        + &limb("obvious-skull", &[]);
    assert_eq!(
        attacks(&gear),
        [
            stun,
            physical("left arm", 6),
            physical("left leg", 3),
            physical("right arm", 5)
        ]
    );
    // Bones change the body's attacks alone.
    let density = |n| format!("[[gear]]\nid = \"bone-density-augmentation\"\nrating = {n}\n");
    let bones = |damage| body(damage, UnarmedKind::Physical);
    assert_eq!(attacks(&density(1)), [bones(5)]);
    assert_eq!(attacks(&density(4)), [bones(8)]);
    let laced = limb("bone-lacing-titanium", &[]) + &limb("obvious-full-arm", &[]);
    assert_eq!(attacks(&laced), [bones(8), physical("left arm", 3)]);
}
