use super::*;

fn awakened(kind: &str) -> (Rules, Character) {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    set_magic_type(&rules, &mut c, Some(kind.into()));
    c.attributes.insert(Attribute::Magic, 6);
    (rules, c)
}

#[test]
fn a_mentor_tells_its_advantages_for_the_magic_type() {
    let (rules, adept) = awakened(ADEPT);
    let (_, mystic) = awakened(MYSTIC_ADEPT);
    let (_, magician) = awakened("magic-type/magician");
    let cat = |c| mentor_entry(&rules, c, &MENTOR_SPIRIT, "mentor/cat").unwrap();
    let magical = ["Illusion spells: +2 dice"];
    let physical = ["Light Body: free, level 2"];
    for (c, sides) in [
        (&adept, [&[][..], &physical]),
        (&mystic, [&magical, &physical]),
        (&magician, [&magical, &[]]),
    ] {
        let cat = cat(c);
        let both = ["Magician advantage", "Adept advantage"].map(|t| lines(&cat, t));
        assert_eq!(both[0], sides[0]);
        assert_eq!(both[1], sides[1]);
    }
    let cat = cat(&adept);
    assert_eq!(
        lines(&cat, "Every follower"),
        ["Gymnastics or Sneaking: +2 dice"]
    );
    assert_eq!(
        lines(&cat, "Disadvantage")[0],
        "Charisma + Willpower (3) test: 6 dice"
    );
    // A Way gives an adept each alternative (SG-DE p.208 errata).
    let raven =
        |quality: &QualityId| mentor_entry(&rules, &adept, quality, "mentor/raven").unwrap();
    let count = |quality: QualityId| lines(&raven(&quality), "Adept advantage").len();
    assert_eq!(
        [
            MENTOR_SPIRIT.clone(),
            QualityId::new("quality/spiritual-way")
        ]
        .map(count),
        [1, 2]
    );
    let eagle = mentor_entry(&rules, &adept, &MENTOR_SPIRIT, "mentor/eagle").unwrap();
    assert_eq!(
        lines(&eagle, "Disadvantage"),
        ["Allergy (pollutants, common, mild): granted"]
    );
}

#[test]
fn a_tradition_tells_its_drain_dice_only_to_casters() {
    let (rules, mut magician) = awakened("magic-type/magician");
    magician.attributes.insert(Attribute::Logic, 5);
    let hermetic = tradition_entry(&rules, &magician, "tradition/hermetic").unwrap();
    let values = lines(&hermetic, "Drain and spirits");
    assert_eq!(
        values[..3],
        [
            "Dice to resist Drain: 8",
            "Drain: Willpower + Logic",
            "Combat: Spirits of Fire"
        ]
    );
    let (_, mut adept) = awakened(ADEPT);
    // Taking its free power leaves it listed.
    set_tradition(&rules, &mut adept, Some("tradition/norse-berserker".into()));
    adept.magic.as_mut().unwrap().powers.push(PowerPick {
        id: "adept-power/berserk".into(),
        mentor: true,
        ..Default::default()
    });
    let berserker = tradition_entry(&rules, &adept, "tradition/norse-berserker").unwrap();
    let values = lines(&berserker, "Drain and spirits, for spellcasters");
    assert_eq!(values[0], "Drain: Willpower + Charisma");
    assert_eq!(lines(&berserker, "Effects"), ["Berserk: free"]);
}

#[test]
fn a_way_tells_its_powers() {
    let (rules, adept) = awakened(ADEPT);
    let way = |id| way_entry(&rules, &adept, id).unwrap();
    let powers = lines(&way("quality/warriors-way"), "Powers it can discount");
    assert_eq!(powers[0], "Most at once, one per 2 Magic: 3");
    assert!(powers.contains(&"Improved Ability (Combat skills): ".into()));
    assert!(powers.contains(&"Improved Potential (Physical limit): ".into()));
    let powers = lines(&way("quality/magicians-way"), "Powers it can discount");
    assert_eq!(powers[1], "Every power but Improved Reflexes: ");
    let burnout = way("quality/burnouts-way");
    assert!(lines(&burnout, "Powers it can discount").is_empty());
    assert_eq!(lines(&burnout, "Effects").len(), 2);
}

/// The picker finds an entry by its name, and no effect is left out or shown by its
/// name in the code, such as `Category(Social)`.
#[test]
fn every_entry_is_worded() {
    let (rules, mystic) = awakened(MYSTIC_ADEPT);
    let entries = |category| -> Vec<Entry> {
        match category {
            Category::Traditions => rules
                .traditions
                .iter()
                .filter_map(|t| tradition_entry(&rules, &mystic, &t.id))
                .collect(),
            Category::MentorSpirits => rules
                .mentor_spirits
                .iter()
                .filter_map(|m| mentor_entry(&rules, &mystic, &MENTOR_SPIRIT, &m.id))
                .collect(),
            _ => rules
                .qualities
                .iter()
                .filter_map(|q| way_entry(&rules, &mystic, &q.id))
                .collect(),
        }
    };
    for category in [
        Category::Traditions,
        Category::MentorSpirits,
        Category::Qualities,
    ] {
        let entries = entries(category);
        assert!(entries.len() >= 10);
        let names = entries.iter().map(|e| display_name(&rules, category, e.id));
        let names: std::collections::BTreeSet<_> = names.collect();
        assert_eq!(names.len(), entries.len());
        for entry in &entries {
            for (label, _) in entry.sections.iter().flat_map(|s| &s.lines) {
                let code = ["\"", "{", "Chosen", "Id(", "::"];
                let coded = code.iter().any(|c| label.contains(c));
                assert!(!coded && !label.is_empty(), "{}: {label}", entry.id);
            }
        }
    }
    let mentors = rules.mentor_spirits.iter().flat_map(|m| {
        let choices = m.all_choice.values().chain(m.magician_choice.values());
        let choices = choices.flatten();
        let fixed = m.all.iter().chain(&m.magician).chain(&m.disadvantage);
        fixed.chain(choices)
    });
    let traditions = rules.traditions.iter().flat_map(|t| &t.effects);
    let ways = rules.qualities.iter().filter(|q| q.way.is_some());
    for effect in mentors
        .chain(traditions)
        .chain(ways.flat_map(|q| &q.effects))
    {
        let lines = effect_lines(
            &rules,
            std::slice::from_ref(effect),
            Source::entry(Category::Traditions, ""),
            &[],
        );
        assert_eq!(lines.len(), 1, "{effect:?}");
    }
}
