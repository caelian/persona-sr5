use super::*;
use crate::rules_and_human;
use persona_sr5_core::character::{ADEPT, Loaded, NATURAL, PowerPick, Side};
use persona_sr5_core::edit::gear::new_pick;
use persona_sr5_core::edit::set_magic_type;
use persona_sr5_core::rules::{Attribute, GearCategory, SkillId};

fn lines(texts: Vec<AttackText>) -> Vec<Vec<String>> {
    texts.into_iter().map(|t| t.lines).collect()
}

#[test]
fn weapons_read_like_the_book_tables() {
    let (rules, mut human) = rules_and_human();
    human.attributes = NATURAL.map(|a| (a, 4)).into();
    let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
    // Lines without a smartlink, and with one after this.
    let unlinked = |id: &str| lines(weapon_texts(&rules, &human, &pick(id), None))[0][0].clone();
    assert_eq!(
        unlinked("weapon/ares-predator-v"),
        "Pistols · Accuracy 5 (7 with a smartlink)"
    );
    assert_eq!(unlinked("weapon/steyr-tmp"), "Automatics · Accuracy 4 (5)");
    human.gear.push(pick("cyber/smartlink"));
    let weapon_texts = |pick: &GearPick| lines(weapon_texts(&rules, &human, pick, None));
    let texts = |id: &str| weapon_texts(&pick(id));
    assert_eq!(
        texts("weapon/ares-predator-v"),
        [[
            "Pistols · Accuracy 5 (7)",
            "DV 8P · AP -1 · SA · RC 3 · 15 (c) · Range 5/20/40/60 m"
        ]]
    );
    assert_eq!(
        texts("weapon/ares-alpha"),
        [
            vec![
                "Automatics · Accuracy 5 (7)",
                "DV 11P · AP -2 · SA/BF/FA · RC 5 · 42 (c) · Range 25/150/350/550 m"
            ],
            vec![
                "Grenade launcher",
                "Heavy Weapons · Accuracy 4 (6)",
                "DV as loaded · SS · RC 3 · 6 (c) · Range 5-50/100/150/500 m"
            ]
        ]
    );
    assert_eq!(
        texts("weapon/katana"),
        [["Blades · Accuracy 7", "DV 7P · AP -3 · Reach 1"]]
    );
    assert_eq!(
        texts("cyber/submachine-gun"),
        [[
            "Automatics · Accuracy 4 (6)",
            "DV 7P · SA/BF · RC 5 · 18 (m) or 32 (c) · Range 10/40/80/150 m"
        ]]
    );
    assert_eq!(
        texts("cyber/spurs"),
        [["Unarmed Combat · Accuracy Physical limit", "DV 7P · AP -2"]]
    );
    assert_eq!(
        texts("weapon/ingram-valiant"),
        [[
            "Heavy Weapons · Accuracy 5 (6)",
            "DV 9P · AP -2 · BF/FA · RC 5 (6) · 50 (c) or 100 (belt) · Range 25/200/400/800 m"
        ]]
    );
    assert_eq!(
        texts("explosive/fragmentation-grenade"),
        [[
            "Throwing Weapons · Accuracy Physical limit",
            "DV 18P(f) · AP +5 · Blast -1/m · Range 8/16/24/40 m"
        ]]
    );
    assert_eq!(
        texts("ammo/stick-n-shock"),
        [["DV -2S(e) · AP -5 in place of the weapon's"]]
    );
    assert_eq!(texts("ammo/gel-rounds"), [["DV +0S · AP +1"]]);
    assert_eq!(
        texts("accessory/smartgun-system-external"),
        [["Accuracy +2 with a smartlink"]]
    );
    assert!(texts("ammo/regular-ammo").is_empty() && texts("vision/goggles").is_empty());
    // Rating / 4, rounded up. Strength 4 is all there is for damage and range.
    let mut bow = pick("weapon/bow");
    bow.rating = Some(5);
    assert_eq!(
        weapon_texts(&bow),
        [[
            "Archery · Accuracy 6",
            "DV 6P · AP -2 · Range 4/40/120/240 m"
        ]]
    );
    // A sight bought for it counts like a built-in one, and smartgun and laser never add up.
    let mut ak = pick("weapon/ak-97");
    ak.with.push(pick("accessory/laser-sight"));
    assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (6)"));
    ak.with.push(pick("accessory/smartgun-system-internal"));
    assert!(weapon_texts(&ak)[0][0].contains("Accuracy 5 (7)"));
}

#[test]
fn mounted_weapons_show_how_they_are_fired() {
    let (rules, mut c) = rules_and_human();
    let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
    let boat = pick("vehicle/morgan-cutlass");
    persona_sr5_core::edit::gear::buy(&rules, &mut c, &vec![], boat);
    c.gear[0].with[0].with.push(pick("weapon/stoner-ares-m202"));
    let mount = &c.gear[0].with[0];
    assert_eq!(
        lines(weapon_texts(&rules, &c, &mount.with[0], Some(mount))),
        [
            vec![
                "Gunnery · Accuracy 5 · Sensor 5 with passive targeting",
                "DV 10P · AP -3 · FA · RC 16 · 50 (c) or 100 (belt) · Range 40/250/750/1200 m"
            ],
            vec!["Gunnery · By hand · Accuracy 5"]
        ]
    );
}

#[test]
fn what_is_loaded_shows() {
    let (rules, mut human) = rules_and_human();
    let pick = |id: &str, class| {
        let gear = rules.gear.iter().find(|g| g.id == id).unwrap();
        let pick = new_pick(gear);
        GearPick { class, ..pick }
    };
    let rifles = Some(GearCategory::AssaultRifles);
    human.gear = vec![
        pick("ammo/tracer-rounds", rifles),
        pick("explosive/fragmentation-grenade", None),
    ];
    let mut alpha = pick("weapon/ares-alpha", None);
    alpha.loaded = human.gear.iter().map(|a| Loaded::with(&rules, a)).collect();
    let texts = lines(weapon_texts(&rules, &human, &alpha, None)).concat();
    assert!(texts[0].ends_with(" · +1 for more than one bullet"));
    assert!(texts[1].starts_with("DV 11P · AP -2 · "));
    assert!(texts[1].ends_with(" · Loaded: Tracer rounds"));
    assert!(texts[4].starts_with("DV 18P(f) · AP +5 · Blast -1/m · SS"));
    assert!(texts[4].ends_with(" · Loaded: Fragmentation grenade"));
}

#[test]
fn toxins_show_what_they_do() {
    let (rules, human) = rules_and_human();
    let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
    let holding = |id: &str, dose: &str| GearPick {
        with: vec![pick(dose)],
        ..pick(id)
    };
    let texts = |pick: &GearPick| lines(weapon_texts(&rules, &human, pick, None)).concat();
    let seven = "Power 12 · Penetration -2 · Physical damage · Contact, inhalation · \
        After 1 Combat Turn";
    assert_eq!(texts(&pick("toxin/seven-7")), [seven]);
    let patch = holding("medical/chem-patch", "toxin/seven-7");
    assert!(texts(&patch).is_empty());
    let effects = [
        "Disorientation: -2 dice for 10 minutes",
        "Nausea: no actions for 3 Combat Turns if more Power is left than Willpower; \
            wound modifiers doubled for 10 minutes",
        "Inert after 10 minutes in air",
    ];
    let notes = toxin_notes(&rules, &human, &patch);
    assert_eq!(notes[0], format!("Seven-7: {seven}"));
    assert_eq!(notes[1..], effects);
    let grenade = texts(&holding("explosive/gas-grenade", "toxin/seven-7"));
    assert!(grenade[1].starts_with("DV 12P · Blast 10 m radius"));
    assert_eq!(grenade[2..], notes[..1]);
    // Without a dose it is only the grenade.
    assert_eq!(texts(&pick("explosive/gas-grenade")).len(), 2);
}

#[test]
fn powers_change_the_attacks_with_their_skill() {
    let (rules, mut adept) = rules_and_human();
    adept.attributes = NATURAL.map(|a| (a, 4)).into();
    assert_eq!(
        lines(unarmed_texts(&rules, &adept)),
        [["Accuracy Physical limit · DV 4S"]]
    );
    adept.rules.books = vec!["book/sg".to_owned()];
    set_magic_type(&rules, &mut adept, Some(ADEPT.into()));
    adept.attributes.insert(Attribute::Magic, 6);
    let power = |id: &str, skill: Option<&str>, level| PowerPick {
        id: id.into(),
        skill: skill.map(SkillId::from),
        level,
        ..Default::default()
    };
    adept.magic.as_mut().unwrap().powers = vec![
        power("adept-power/enhanced-accuracy", Some("skill/pistols"), None),
        power(
            "adept-power/enhanced-accuracy",
            Some("skill/throwing-weapons"),
            None,
        ),
        power("adept-power/critical-strike", Some("skill/blades"), None),
        power(
            "adept-power/critical-strike",
            Some("skill/unarmed-combat"),
            None,
        ),
        power("adept-power/killing-hands", None, None),
        power("adept-power/penetrating-strike", None, Some(2)),
        power("adept-power/missile-mastery", None, None),
    ];
    assert_eq!(adept.check(&rules), Vec::new());
    let pick = |id: &str| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
    let texts = |id: &str| {
        let pick = pick(id);
        let texts = weapon_texts(&rules, &adept, &pick, None);
        lines(texts).concat().join(" / ")
    };
    assert!(
        texts("weapon/ares-predator-v")
            .starts_with("Pistols · Accuracy 6 (8 with a smartlink) / DV 8P")
    );
    assert!(
        texts("weapon/ares-alpha")
            .starts_with("Automatics · Accuracy 5 (7 with a smartlink) / DV 11P")
    );
    assert!(texts("weapon/katana").contains("Accuracy 7 / DV 8P"));
    // Its skill is Unarmed Combat, but it is a weapon with an AP of its own.
    assert!(texts("weapon/shock-gloves").contains("DV 9S(e) · AP -5"));
    // Missile Mastery leaves explosives alone, Enhanced Accuracy doesn't.
    let grenade = texts("explosive/fragmentation-grenade");
    assert!(grenade.contains("Accuracy Physical limit +1 / DV 18P"));
    assert!(texts("weapon/throwing-knife").contains("DV 6P"));
    assert_eq!(
        lines(unarmed_texts(&rules, &adept)),
        [["Accuracy Physical limit · DV 5P or S · AP -2"]]
    );
    let mut arm = pick("cyber/obvious-full-arm");
    (arm.side, arm.strength) = (Some(Side::Left), Some(6));
    adept.gear.push(arm);
    assert_eq!(
        lines(unarmed_texts(&rules, &adept))[1..],
        [["Left arm · DV 7P or S · AP -2"]]
    );
}
