use super::*;

const NO_JACK: &str = "needs a skilljack in use";

fn pick(id: &str, rating: u8, more: &str) -> GearPick {
    toml::from_str(&format!("id = \"{id}\"\nrating = {rating}\n{more}")).unwrap()
}

fn activesoft(skill: &str, rating: u8) -> GearPick {
    pick(
        "software/activesoft",
        rating,
        &format!("skill = \"{skill}\""),
    )
}

/// Without skills, so that every one is by a soft or untrained.
fn with(rules: &Rules, gear: Vec<GearPick>) -> Character {
    let mut c = Character::from_toml(BRICK).unwrap();
    c.gear.clear();
    c.skills.clear();
    c.skill_groups.clear();
    for pick in gear {
        c.add_gear(rules, pick);
    }
    assert_eq!(c.check(rules).texts(), Vec::<String>::new());
    c
}

fn wired(rules: &Rules, softs: Vec<GearPick>) -> Character {
    let mut gear = vec![
        pick("cyber/skilljack", 4, ""),
        pick("cyber/skillwires", 3, ""),
    ];
    gear.extend(softs);
    with(rules, gear)
}

fn soft_used(c: &Character, rules: &Rules, skill: &str) -> Option<i32> {
    c.dice_pool(rules, &skill.into(), None)?.skillsoft()
}

fn problems(c: &Character, rules: &Rules) -> Vec<String> {
    let errors = c.creation_report(rules).errors.texts().into_iter();
    let soft = |e: &String| e.contains("soft`") || e.contains("cyber/skilljack`");
    errors
        .filter(|e| soft(e) && !e.contains("availability"))
        .collect()
}

#[test]
fn the_skilljack_limits_what_runs() {
    let rules = rules();
    let soft = |rating| {
        pick(
            "software/linguasoft",
            rating,
            "detail = \"knowledge-skill/orzet\"",
        )
    };
    // Nothing to run it yet.
    let mut c = with(&rules, vec![soft(2)]);
    assert!(c.gear[0].stowed);
    assert_eq!(c.skillsoft_load(&rules), None);
    let stopped = |c: &Character, pick| c.skillsoft_stopped_by(&rules, &pick);
    assert_eq!(stopped(&c, soft(2)).unwrap(), NO_JACK);
    c.gear[0].stowed = false;
    assert_eq!(
        problems(&c, &rules),
        [format!("gear `software/linguasoft`: {NO_JACK}")]
    );

    let mut c = with(
        &rules,
        vec![pick("cyber/skilljack", 2, ""), soft(2), soft(2)],
    );
    assert_eq!(c.skillsoft_load(&rules), Some((4, 6)));
    assert_eq!(
        stopped(&c, soft(3)).unwrap(),
        "Rating 3, the skilljack runs at most 2"
    );
    assert_eq!(stopped(&c, soft(2)), None);
    c.switch_wifi(&rules, 0, false);
    assert_eq!(c.skillsoft_load(&rules), Some((4, 4)));
    assert_eq!(problems(&c, &rules), Vec::<String>::new());
    assert_eq!(
        stopped(&c, soft(1)).unwrap(),
        "Rating 1, 0 of 4 left on the skilljack"
    );
    c.add_gear(&rules, soft(1));
    assert!(c.gear[3].stowed);
    assert_eq!(c.skillsoft_knowledge(&rules).len(), 2);
    c.gear[3].stowed = false;
    assert_eq!(
        problems(&c, &rules),
        ["gear `software/linguasoft`: skillsofts run at 5 in all, the skilljack at most 4"]
    );
    // Inert in dracoform, but nothing is wrong with them.
    c.gear.pop();
    c.shifted = true;
    assert!(c.skillsoft_knowledge(&rules).is_empty());
    assert_eq!(problems(&c, &rules), Vec::<String>::new());
}

#[test]
fn one_of_several_skilljacks_works() {
    let rules = rules();
    let mut c = with(
        &rules,
        vec![
            pick("cyber/skilljack", 2, ""),
            pick("cyber/skilljack", 5, ""),
        ],
    );
    let on = |c: &Character| [0, 1].map(|i| !c.gear[i].stowed);
    assert_eq!(on(&c), [true, false]);
    assert_eq!(c.skillsoft_load(&rules), Some((0, 6)));
    c.switch_gear(&rules, 1, true);
    assert_eq!(on(&c), [false, true]);
    assert_eq!(c.skillsoft_load(&rules), Some((0, 15)));
    c.gear[0].stowed = false;
    assert_eq!(
        problems(&c, &rules),
        ["gear `cyber/skilljack`: does not work with `cyber/skilljack`"]
    );
}

#[test]
fn activesofts_replace_skills_with_skillwires() {
    let rules = rules();
    let mut c = wired(&rules, vec![activesoft("skill/pistols", 3)]);
    let agility = i32::from(c.attribute(&rules, Attribute::Agility));
    let pool = skill_dice(&c, &rules, "skill/pistols");
    assert_eq!((pool.skillsoft(), pool.base()), (Some(3), 3 + agility));
    assert_eq!(of(&pool, BonusKind::Limit), [(None, 1)]);
    assert!(c.skillsoft_knowledge(&rules).is_empty());
    // It is not learned.
    assert_eq!(
        c.skill_rating(&rules, &SkillId::new("skill/pistols"), None),
        0
    );
    c.switch_wifi(&rules, 1, false);
    let pool = skill_dice(&c, &rules, "skill/pistols");
    assert_eq!(of(&pool, BonusKind::Limit), []);

    // Beyond the wires, or without them, it is knowledge only.
    let above = wired(&rules, vec![activesoft("skill/pistols", 4)]);
    c.gear[1].stowed = true;
    for c in [&above, &c] {
        assert_eq!(soft_used(c, &rules, "skill/pistols"), None);
        assert_eq!(c.skillsoft_knowledge(&rules).len(), 1);
    }

    // The better one counts, on a tie the one with Edge.
    c.gear[1].stowed = false;
    for (learned, soft) in [(2, Some(3)), (3, None)] {
        c.skills = vec![SkillPick {
            id: "skill/pistols".into(),
            rating: learned,
            ..Default::default()
        }];
        assert_eq!(soft_used(&c, &rules, "skill/pistols"), soft, "{learned}");
    }

    // The specialization makes up for up to two ranks, on the tests it covers.
    for (learned, instead) in [
        (1, Some((true, 0))),
        (2, Some((true, 1))),
        (3, Some((false, 2))),
    ] {
        c.skills[0].rating = learned;
        c.skills[0].specializations = vec!["semi-automatics".into()];
        let pool = skill_dice(&c, &rules, "skill/pistols");
        let special = pool.bonuses.iter().find_map(|b| match b.scope {
            Scope::Specialization { covers, .. } => {
                Some((covers == Specialized::LearnedInstead, b.by))
            }
            _ => None,
        });
        assert_eq!(special, instead, "{learned}");
    }
    c.skills[0].specializations.clear();

    let magical = activesoft("skill/spellcasting", 1);
    c.gear.push(magical);
    assert_eq!(
        c.check(&rules).texts(),
        ["gear `software/activesoft`: not for the skill `skill/spellcasting`"]
    );
}

#[test]
fn exotic_activesofts_are_listed_with_their_detail() {
    let rules = rules();
    let mut whip = activesoft("skill/exotic-melee-weapon", 2);
    let detail = Picked::listed("weapon/monofilament-whip");
    whip.detail = Some(detail.clone());
    let c = wired(&rules, vec![whip]);
    let skill = rules
        .skills
        .iter()
        .find(|s| s.id == SkillId::new("skill/exotic-melee-weapon"));
    let details = c.skill_details(&rules, skill.unwrap());
    assert_eq!(details, [Some(detail.clone())]);
    let pool = c.dice_pool(
        &rules,
        &SkillId::new("skill/exotic-melee-weapon"),
        Some(&detail),
    );
    assert_eq!(pool.unwrap().skillsoft(), Some(2));
    assert_eq!(soft_used(&c, &rules, "skill/exotic-melee-weapon"), None);
}

#[test]
fn improved_ability_and_incompetent_leave_softs_alone() {
    let rules = rules();
    let powers = "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/improved-ability\", skill = \"skill/pistols\", level = 2 }]";
    let mut c = Character::from_toml(&magical(BRICK, powers, "magic = 6\n")).unwrap();
    c.gear = wired(&rules, vec![activesoft("skill/pistols", 3)]).gear;
    c.skills.retain(|p| p.id != SkillId::new("skill/pistols"));
    c.skill_groups.clear();
    let mut learn = |rating| {
        c.skills.retain(|p| p.id != SkillId::new("skill/pistols"));
        c.skills.push(SkillPick {
            id: "skill/pistols".into(),
            rating,
            ..Default::default()
        });
        let pool = skill_dice(&c, &rules, "skill/pistols");
        (pool.skillsoft(), pool.modifier())
    };
    // 1 + 2 is as good as the soft, whose test the power doesn't help.
    assert_eq!(learn(1), (None, 2));
    c.magic.as_mut().unwrap().powers[0].level = Some(1);
    assert_eq!(soft_used(&c, &rules, "skill/pistols"), Some(3));
    let pool = skill_dice(&c, &rules, "skill/pistols");
    assert_eq!(pool.modifier(), 0);

    let mut c = wired(&rules, vec![activesoft("skill/sneaking", 3)]);
    c.qualities.push(QualityPick {
        id: "quality/incompetent".into(),
        group: Some("skill-group/stealth".into()),
        ..Default::default()
    });
    assert_eq!(soft_used(&c, &rules, "skill/sneaking"), None);
    assert_eq!(
        problems(&c, &rules),
        ["gear `software/activesoft`: no benefit with Incompetent"]
    );
}

#[test]
fn knowledge_pools_use_the_attribute_of_the_kind() {
    let rules = rules();
    let mut c = with(
        &rules,
        vec![
            pick("cyber/skilljack", 4, ""),
            pick(
                "software/linguasoft",
                2,
                "detail = \"knowledge-skill/orzet\"",
            ),
            pick("software/knowsoft", 3, "detail = \"knowledge-skill/law\""),
            pick(
                "software/knowsoft",
                1,
                "detail = { custom = \"My own street\" }",
            ),
        ],
    );
    c.attributes.insert(Attribute::Logic, 5);
    c.attributes.insert(Attribute::Intuition, 2);
    let know = |more: &str| -> KnowledgePick {
        toml::from_str(&format!("name = {{ custom = \"My own street\" }}\n{more}")).unwrap()
    };
    let total = |c: &Character, kind: &str| {
        let k = know(&format!("kind = \"{kind}\"\nrating = 3"));
        c.knowledge_pool(&rules, &k).unwrap().total()
    };
    let kinds = ["academic", "professional", "street", "interest", "language"];
    assert_eq!(kinds.map(|kind| total(&c, kind)), [8, 8, 5, 5, 5]);

    let native = know("kind = \"language\"\nnative = true");
    assert!(c.knowledge_pool(&rules, &native).is_none());
    let special = know("kind = \"street\"\nrating = 3\ncustom-specializations = [\"Bars\"]");
    let pool = c.knowledge_pool(&rules, &special).unwrap();
    assert_eq!((pool.total(), pool.bonuses[0].by), (5, 2));

    let softs = |c: &Character| -> Vec<_> {
        let softs = c.skillsoft_knowledge(&rules).into_iter();
        let pools = softs.map(|s| Some(c.knowledge_soft_pool(&rules, s)?.total()));
        pools.collect()
    };
    // Neither listed nor the character's own: its kind is unknown.
    assert_eq!(softs(&c), [Some(4), Some(8), None]);
    c.knowledge.push(special.clone());
    assert_eq!(softs(&c), [Some(4), Some(8), Some(3)]);

    // The character's own, with what a quality gives it.
    let mut own = c.clone();
    own.knowledge.push(KnowledgePick {
        name: Picked::listed("knowledge-skill/law"),
        kind: KnowledgeKind::Academic,
        rating: Some(1),
        ..Default::default()
    });
    own.qualities.push(QualityPick {
        id: "quality/loss-of-confidence".into(),
        knowledge: Some(Picked::listed("knowledge-skill/law")),
        ..Default::default()
    });
    assert_eq!(softs(&own), [Some(4), Some(6), Some(3)]);

    let before = situational_of(&c, &rules);
    c.add_gear(&rules, pick("bio/mnemonic-enhancer", 2, ""));
    assert_eq!(kinds.map(|kind| total(&c, kind)), [10, 10, 7, 7, 7]);
    assert_eq!(softs(&c), [Some(6), Some(10), Some(5)]);
    // In the pools, so not listed as a situation too.
    assert_eq!(situational_of(&c, &rules), before);
}

#[test]
fn skillwires_raise_no_accuracy_of_a_weapon() {
    let rules = rules();
    let softs = ["skill/pistols", "skill/throwing-weapons"].map(|skill| activesoft(skill, 2));
    let c = wired(&rules, softs.into());
    let accuracy = |id: &str| {
        let weapon = pick(id, 0, "");
        let gear = weapon.gear(&rules).unwrap();
        c.attack(&rules, &weapon, None, &gear.weapons[0]).accuracy
    };
    assert_eq!(accuracy("weapon/ares-predator-v"), 0);
    // Thrown by the Physical limit.
    assert_eq!(accuracy("explosive/fragmentation-grenade"), 1);
}
