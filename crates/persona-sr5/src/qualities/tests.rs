use super::*;
use persona_sr5_core::character::{KnowledgePick, Picked};

fn offer(rules: &Rules, c: &Character, id: &str) -> Option<QualityPick> {
    picks(rules, c, id).into_iter().next()
}

fn picks(rules: &Rules, c: &Character, id: &str) -> Vec<QualityPick> {
    [QualityKind::Positive, QualityKind::Negative]
        .into_iter()
        .flat_map(|kind| offered(rules, c, kind))
        .find_map(|o| (*o.quality.id == *id).then_some(o.picks))
        .unwrap_or_default()
}

#[test]
fn automatic_qualities_are_listed() {
    let (rules, mut c) = rules_and_human();
    let names = |c: &Character, kind| -> Vec<_> {
        let rows = automatic(&rules, c, kind).into_iter();
        rows.map(|(name, _, origin)| format!("{name}; {origin}"))
            .collect()
    };
    assert!(names(&c, QualityKind::Positive).is_empty());
    c.metatype = "metatype/elf".into();
    set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));
    assert_eq!(
        names(&c, QualityKind::Positive),
        [
            "Magician; Magic type, set on the Creation tab",
            "Low-Light Vision; From Elf"
        ]
    );
    assert!(names(&c, QualityKind::Negative).is_empty());
    c.qualities.push(QualityPick {
        id: MENTOR_SPIRIT.clone(),
        mentor: Some("mentor/eagle".into()),
        ..Default::default()
    });
    assert_eq!(
        names(&c, QualityKind::Negative),
        ["Allergy; From Eagle, allergen: pollutants, prevalence: common, severity: mild"]
    );
}

#[test]
fn every_offer_is_valid() {
    let (rules, mut human) = rules_and_human();
    human.rules.books = rules
        .books
        .iter()
        .filter(|b| b.id != CORE_BOOK && b.translation_of.is_none())
        .map(|b| b.id.clone())
        .collect();
    human.attributes = NATURAL.map(|a| (a, 3)).into();
    rate_skills(&mut human);
    let mut mage = human.clone();
    set_magic_type(&rules, &mut mage, Some("magic-type/magician".into()));
    for c in [human, mage] {
        let before = c.check(&rules);
        for kind in [QualityKind::Positive, QualityKind::Negative] {
            let offered: Vec<_> = offered(&rules, &c, kind).collect();
            assert!(!offered.is_empty());
            for Offered { quality, picks, .. } in offered {
                for mut pick in picks {
                    // The text says nothing about the kind of an addiction.
                    pick.dependency =
                        chooses_dependency(&quality.effects).then_some(Dependency::Psychological);
                    while pick.choices.len() < c.choice_count(&rules, &pick) {
                        let place = pick.choices.len();
                        let options = c.choice_options(&rules, &pick, None, place);
                        pick.choices.push(options[0].to_owned());
                    }
                    let pick = finished(&rules, &c, quality, &pick, "x").unwrap();
                    let mut c = c.clone();
                    add(&rules, &mut c, pick, quality.repeatable);
                    // What comes with it is named afterwards.
                    let mut problems = c.check(&rules);
                    problems.retain(|p| !(p.starts_with("gear") && p.ends_with("needs a detail")));
                    assert_eq!(problems, before);
                }
            }
        }
    }
}

/// An exotic skill and a knowledge skill to choose, both rated 4.
fn rate_skills(c: &mut Character) {
    c.skills.push(SkillPick {
        id: "skill/exotic-melee-weapon".into(),
        detail: Some(Picked::listed("weapon/monofilament-whip")),
        rating: 4,
        ..Default::default()
    });
    c.knowledge.push(KnowledgePick {
        name: Picked::listed("knowledge-skill/law"),
        kind: KnowledgeKind::Academic,
        rating: Some(4),
        ..Default::default()
    });
}

#[test]
fn typed_choices() {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    let count = |c: &Character, id: &str| picks(&rules, c, id).len();
    // The eight attributes of a mundane; no skill is rated 4 yet.
    assert_eq!(count(&c, "quality/exceptional-attribute"), 8);
    assert_eq!(count(&c, "quality/loss-of-confidence"), 0);
    rate_skills(&mut c);
    let names: Vec<_> = picks(&rules, &c, "quality/loss-of-confidence")
        .iter()
        .filter_map(|p| chosen(&rules, p))
        .collect();
    assert_eq!(names, ["Exotic Melee Weapon (Monofilament whip)", "Law"]);
    // Neither a group nor a Matrix action the character can't use.
    let has = |c: &Character, id: &str, value: &str| {
        let picks = picks(&rules, c, id);
        picks
            .iter()
            .any(|p| [&p.group, &p.matrix_action, &p.spirit].contains(&&Some(value.to_string())))
    };
    assert!(has(&c, "quality/incompetent", "skill-group/firearms"));
    assert!(!has(&c, "quality/incompetent", "skill-group/sorcery"));
    assert!(has(&c, "quality/codeslinger", "matrix-action/hide"));
    assert!(!has(&c, "quality/codeslinger", "matrix-action/grid-hop"));
    // Spirit Bane leaves out the type of Spirit Affinity.
    set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));
    assert!(has(&c, "quality/spirit-bane", "spirit/air"));
    let affinity = offer(&rules, &c, "quality/spirit-affinity").unwrap();
    assert_eq!(affinity.spirit.as_deref(), Some("spirit/air"));
    add(&rules, &mut c, affinity, Repeatable::Never);
    assert!(!has(&c, "quality/spirit-bane", "spirit/air"));
    // Another choice replaces the exotic skill with its detail.
    let exotic = offer(&rules, &c, "quality/loss-of-confidence").unwrap();
    let quality = rules.qualities.iter().find(|q| q.id == exotic.id).unwrap();
    let options = typed_picks(&rules, &c, quality, &exotic).unwrap();
    let law = options.last().unwrap();
    assert_eq!((&law.skill, &law.detail), (&None, &None));
    assert_eq!(law.knowledge, Some(Picked::listed("knowledge-skill/law")));
    // Indomitable starts with one level.
    let limits: Vec<_> = picks(&rules, &c, "quality/indomitable");
    assert_eq!(limits.len(), 3);
    assert_eq!(limits[1].limits, BTreeMap::from([(Limit::Mental, 1)]));
    let mut broken = limits[1].clone();
    broken.limits = LIMITS.map(|l| (l, 200)).into();
    assert_eq!(limit_levels(&broken), 255);
}

#[test]
fn offers_and_edits() {
    let (rules, mut c) = rules_and_human();
    // Granted only, picked elsewhere, not in Core, requirement not met.
    for id in [
        "quality/reach",
        &MENTOR_SPIRIT,
        "quality/faceless",
        "quality/astral-chameleon",
    ] {
        assert_eq!(offer(&rules, &c, id), None, "{id}");
    }
    // A rated quality is offered once.
    let guard = offer(&rules, &c, "quality/magic-resistance").unwrap();
    assert_eq!(guard.rating, Some(1));
    add(&rules, &mut c, guard, Repeatable::Never);
    assert_eq!(offer(&rules, &c, "quality/magic-resistance"), None);
    let before = c.check(&rules);
    // Home Ground is offered until each category is taken, never one twice.
    let ground = |c: &Character| offer(&rules, c, "quality/home-ground");
    while let Some(mut pick) = ground(&c) {
        pick.detail = Some(Picked::custom("Redmond"));
        add(&rules, &mut c, pick, Repeatable::PerPart);
    }
    assert_eq!(c.qualities.len(), 1 + 6);
    let taken = c.qualities[1].parts.clone();
    edit_at(&mut c, 2, Repeatable::PerPart, |p| p.parts = taken.clone());
    assert_ne!(c.qualities[2].parts, taken);
    assert_eq!(c.check(&rules), before);
    remove(&rules, &mut c, 1);
    assert_eq!(ground(&c).map(|p| p.parts), Some(taken));
}

#[test]
fn an_addiction_needs_something_and_its_kind() {
    let (rules, c) = rules_and_human();
    let mut qualities = rules.qualities.iter();
    let quality = qualities
        .find(|q| q.id == QualityId::new("quality/addiction"))
        .unwrap();
    let draft = offer(&rules, &c, &quality.id).unwrap();
    let finish = |pick: &QualityPick, text| finished(&rules, &c, quality, pick, text);
    assert_eq!(
        finish(&draft, "").unwrap_err(),
        "Choose what the addiction is to"
    );
    let typed = finish(&draft, "Gambling").unwrap_err();
    assert_eq!(typed, "Choose the dependency");
    let jazz = QualityPick {
        detail: Some(Picked::listed("drug/jazz")),
        ..draft
    };
    // What was typed before choosing counts no more.
    let pick = finish(&jazz, "Gambling").unwrap();
    assert_eq!(pick.detail, Some(Picked::listed("drug/jazz")));
    assert_eq!(
        source_label(&rules, Source::Quality(&pick)),
        "Addiction (Jazz)"
    );
}

#[test]
fn a_draft_names_what_is_missing() {
    let (mut rules, mut c) = rules_and_human();
    set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));
    c.rules.books = vec!["book/ht".into()];
    let finish = |c: &Character, id: &str, text: &str| {
        let quality = rules.qualities.iter().find(|q| *q.id == *id).unwrap();
        let base = new_pick(&rules, c, quality).unwrap();
        finished(&rules, c, quality, &base, text)
    };
    let missing = |result: Result<QualityPick, String>| result.unwrap_err();
    assert_eq!(
        missing(finish(&c, "quality/aptitude", "")),
        "Choose the skill"
    );
    let focus = "quality/elemental-focus";
    assert_eq!(missing(finish(&c, focus, " ")), "Enter the element");
    let fire = finish(&c, focus, " Fire ").unwrap();
    assert_eq!(fire.detail, Some(Picked::custom("Fire")));
    add(&rules, &mut c, fire, Repeatable::PerDetail);
    assert_eq!(missing(finish(&c, focus, "Fire")), "Already listed");
    assert!(finish(&c, focus, "Water").is_ok());
    let quality = rules.qualities.iter().find(|q| *q.id == *focus).unwrap();
    let listed = |c: &Character| -> Vec<String> {
        let options = quality_options(&rules, c, &new_pick(&rules, c, quality).unwrap());
        options.into_iter().map(|(name, _)| name).collect()
    };
    assert_eq!(listed(&c), ["Acid", "Cold", "Electricity", "Fire"]);
    // Its other two are toxic.
    c.rules.books.push("book/sg".into());
    assert_eq!(listed(&c), ["Acid", "Cold", "Electricity", "Fire", "Water"]);
    assert_eq!(
        missing(finish(&c, "quality/allergy", "")),
        "Enter the allergen"
    );
    // Only the protected group has a name.
    let honor = "quality/code-of-honor";
    assert_eq!(missing(finish(&c, honor, "")), "Enter the group");
    let quality = rules.qualities.iter().find(|q| *q.id == *honor).unwrap();
    let mut creed = new_pick(&rules, &c, quality).unwrap();
    creed.parts = BTreeMap::from([("code".into(), "assassins-creed".into())]);
    let creed = finished(&rules, &c, quality, &creed, "").unwrap();
    assert_eq!(creed.detail, None);
    // Not kept for a quality that names nothing.
    assert_eq!(finish(&c, "quality/catlike", "x").unwrap().detail, None);
    // Never begins with an option of a book that is not allowed.
    let quality = rules
        .qualities
        .iter_mut()
        .find(|q| *q.id == *honor)
        .unwrap();
    quality.karma_parts.get_mut("code").unwrap()[0].book = Some("book/rf".into());
    let quality = rules.qualities.iter().find(|q| *q.id == *honor).unwrap();
    let code = |c: &Character| new_pick(&rules, c, quality).unwrap().parts["code"].clone();
    assert_ne!(code(&c), "protected-group");
    c.rules.books.push("book/rf".into());
    assert_eq!(code(&c), "protected-group");
}
