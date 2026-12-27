use super::*;

pub(super) fn tradition_chooser<'a>(
    rules: &Rules,
    character: &Character,
    traditions: impl Iterator<Item = &'a Tradition>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let casts = character.follows_tradition(rules);
    let set = |r: &Rules, c: &mut Character, id: &str| set_tradition(r, c, Some(id.into()));
    let offers = traditions.map(|t| {
        // All resist Drain with Willpower and the second one.
        let drain = casts.then(|| attribute_name(t.drain[1]).to_owned());
        Offer {
            note: drain.clone().unwrap_or_default(),
            group: drain,
            ..offer(rules, "traditions", &t.id, set, tradition_entry)
        }
    });
    let chosen = current.map(|id| display_name(rules, "traditions", id));
    let clear = rules_action(|r, c| set_tradition(r, c, None));
    chooser("tradition", chosen, offers.collect(), Some(clear), cx)
}

pub(super) fn mentor_chooser<'a>(
    rules: &Rules,
    quality: &str,
    mentors: impl Iterator<Item = &'a MentorSpirit>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let offers = mentors.map(|m| {
        let (set, shown) = (quality.to_owned(), quality.to_owned());
        offer(
            rules,
            "mentor-spirits",
            &m.id,
            move |r, c, id| set_mentor(r, c, &set, Some(id.into())),
            move |r, c, id| mentor_entry(r, c, &shown, id),
        )
    });
    let chosen = current.map(|id| display_name(rules, "mentor-spirits", id));
    let quality = quality.to_owned();
    let clear = played_action(true, move |r, c| set_mentor(r, c, &quality, None));
    chooser("mentor", chosen, offers.collect(), Some(clear), cx)
}

pub(super) fn way_chooser(
    rules: &Rules,
    character: &Character,
    ways: Vec<&Quality>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let set = |r: &Rules, c: &mut Character, id: &str| set_way(r, c, Some(id));
    let offers = ways.into_iter().map(|q| Offer {
        note: tr!("{karma} Karma", karma = way_karma(rules, character, q)),
        ..offer(rules, "qualities", &q.id, set, way_entry)
    });
    let chosen = current.map(|id| display_name(rules, "qualities", id));
    let clear = played_action(true, |r, c| set_way(r, c, None));
    chooser("way", chosen, offers.collect(), Some(clear), cx)
}

/// The free adept powers `character` can still pick.
fn free_power_lines(rules: &Rules, character: &Character) -> Vec<(String, String)> {
    let free = character.mentor_powers(rules).1;
    let lines = free.iter().map(|free| {
        let entry = free.entry;
        let names: Vec<_> = free
            .powers
            .iter()
            .map(|id| display_name(rules, "adept-powers", id))
            .collect();
        let attribute = entry.attribute.map(|a| attribute_name(a).to_owned());
        let choice = attribute.unwrap_or_else(|| skills_text(rules, &entry.skills));
        let amount = match (entry.points, entry.level) {
            (Some(points), _) => tr!("free for {points} PP", points = decimal(points)),
            (None, Some(level)) => tr!("free, level {level}", level),
            (None, None) => tr!("free").into(),
        };
        (with_choice(names.join(tr!(" or ")), &choice), amount)
    });
    lines.collect()
}

fn tradition_entry<'a>(rules: &'a Rules, character: &Character, id: &str) -> Option<Entry<'a>> {
    let tradition = rules.traditions.iter().find(|t| t.id == id)?;
    let mut after = character.clone();
    // Only the tradition's free powers, none taken yet.
    after.qualities.clear();
    if let Some(magic) = &mut after.magic {
        magic.powers.clear();
    }
    set_tradition(rules, &mut after, Some(id.into()));
    let mut values = Vec::new();
    let casts = character.follows_tradition(rules);
    if casts {
        let mut with = character.clone();
        set_tradition(rules, &mut with, Some(id.into()));
        let dice = with.test_pool(rules, Test::Drain).total();
        values.push((tr!("Dice to resist Drain").into(), dice.to_string()));
    }
    let lines = tradition_lines(rules, tradition).into_iter();
    values.extend(lines.map(|(label, value)| (label.to_owned(), value)));
    if tradition.possession {
        values.push((
            tr!("Spirits possess instead of materializing").into(),
            String::new(),
        ));
    }
    let source = Source::entry("traditions", &tradition.id);
    let mut effects = effect_lines(rules, &tradition.effects, source, &[]);
    effects.extend(free_power_lines(rules, &after));
    let mut free: Vec<_> = tradition
        .free_qualities
        .iter()
        .map(|id| (display_name(rules, "qualities", id), String::new()))
        .collect();
    if let Some(max) = tradition.free_mastery {
        free.push((tr!("One mastery of up to {max} Karma", max), String::new()));
    }
    Some(Entry {
        category: "traditions",
        id: &tradition.id,
        sections: vec![
            section(
                match casts {
                    true => tr!("Drain and spirits"),
                    false => tr!("Drain and spirits, for spellcasters"),
                },
                values,
            ),
            section(tr!("Effects"), effects),
            section(tr!("Qualities open to you for no Karma"), free),
        ],
        unmodelled: tradition.unmodelled,
    })
}

fn mentor_entry<'a>(
    rules: &'a Rules,
    character: &Character,
    quality: &str,
    id: &str,
) -> Option<Entry<'a>> {
    let mentor = rules.mentor_spirits.iter().find(|m| m.id == id)?;
    // Without the choices made for the current one.
    let pick = QualityPick {
        id: quality.into(),
        mentor: Some(id.into()),
        ..Default::default()
    };
    let mut after = character.clone();
    after.qualities.retain(|q| q.id != quality);
    after.qualities.push(pick.clone());
    if let Some(magic) = &mut after.magic {
        // Only the mentor's powers, none taken yet.
        magic.tradition = None;
        magic.powers.clear();
    }
    // A mystic adept without a Way picks one of the two later.
    let mystic = character
        .magic
        .as_ref()
        .is_some_and(|m| m.kind == MYSTIC_ADEPT);
    let magician = mystic
        || after
            .mentor_sides(rules, &pick)
            .contains(&MentorSide::Magician);
    set_mentor_side(rules, &mut after, quality, Some(MentorSide::Adept));

    let lines = |effects| effect_lines(rules, effects, Source::Mentor(&pick), &mentor.skill_choice);
    let mut sections = vec![section(tr!("Every follower"), lines(&mentor.all))];
    if magician {
        sections.push(section(tr!("Magician advantage"), lines(&mentor.magician)));
        let choices = mentor.magician_choice.values();
        let choices = choices.flat_map(|effects| lines(effects)).collect();
        sections.push(section(tr!("Magician advantage, one of"), choices));
    }
    let powers = free_power_lines(rules, &after);
    sections.push(section(tr!("Adept advantage"), powers));
    let mut against = lines(&mentor.disadvantage);
    if let Some(test) = &mentor.test {
        let dice = after.test_pool(rules, Test::Mentor).total();
        against.push((mentor_test_text(test), tr!("{dice} dice", dice)));
        let when = test.when.iter();
        against.extend(when.map(|id| (display_name(rules, "conditions", id), String::new())));
    }
    sections.push(section(tr!("Disadvantage"), against));
    Some(Entry {
        category: "mentor-spirits",
        id: &mentor.id,
        sections,
        unmodelled: mentor.unmodelled,
    })
}

/// "Charisma + Willpower (3) test"
pub(super) fn mentor_test_text(test: &MentorTest) -> String {
    let [a, b] = test.attributes;
    let threshold = test.threshold.map_or(String::new(), |n| format!(" ({n})"));
    tr!(
        "{a} + {b}{threshold} test",
        a = attribute_name(a),
        b = attribute_name(b),
        threshold
    )
}

/// What the Way costs now.
fn way_karma(rules: &Rules, character: &Character, way: &Quality) -> u32 {
    let pick = QualityPick {
        id: way.id.clone(),
        ..Default::default()
    };
    match character.career {
        Some(_) => character.quality_price(character, rules, None, Some(&pick)),
        None => character.quality_karma(way, &pick).into(),
    }
}

fn way_entry<'a>(rules: &'a Rules, character: &Character, id: &str) -> Option<Entry<'a>> {
    let quality = rules.qualities.iter().find(|q| q.id == id)?;
    let way = quality.way.as_ref()?;
    let power = |id: &str| display_name(rules, "adept-powers", id);
    let mut discounts: Vec<_> = way
        .powers
        .iter()
        .map(|p| {
            let limits: Vec<_> = p
                .limits
                .iter()
                .map(|l| tr!("{limit} limit", limit = limit_name(*l)))
                .collect();
            let only = [skills_text(rules, &p.skills), limits.join(tr!(" or "))].concat();
            (with_choice(power(&p.id), &only), String::new())
        })
        .collect();
    if !way.except.is_empty() {
        let except: Vec<_> = way.except.iter().map(|id| power(id)).collect();
        discounts.push((
            tr!("Every power but {list}", list = except.join(", ")),
            String::new(),
        ));
    }
    if way.other_way {
        discounts.push((
            tr!("One power from another Way's list").into(),
            String::new(),
        ));
    }
    if !discounts.is_empty() {
        let max = character.way_discount_max(rules).to_string();
        discounts.insert(0, (tr!("Most at once, one per 2 Magic").into(), max));
    }
    let pick = QualityPick {
        id: id.into(),
        ..Default::default()
    };
    let mut effects = effect_lines(rules, &quality.effects, Source::Quality(&pick), &[]);
    let mentor = quality.mentor.map(|kind| match kind {
        MentorKind::Any => tr!("Brings a mentor spirit"),
        MentorKind::Animal => tr!("Brings an animal mentor spirit"),
    });
    let alphaware = way
        .standard_as_alphaware
        .then_some(tr!("Standard implants cost the Essence of alphaware"));
    let texts = mentor.into_iter().chain(alphaware);
    effects.extend(texts.map(|text| (text.to_owned(), String::new())));
    let karma = way_karma(rules, character, quality).to_string();
    Some(Entry {
        category: "qualities",
        id: &quality.id,
        sections: vec![
            section(tr!("Cost"), vec![(tr!("Karma").into(), karma)]),
            section(tr!("Effects"), effects),
            section(tr!("Powers it can discount"), discounts),
        ],
        unmodelled: quality.unmodelled,
    })
}

#[cfg(test)]
mod tests {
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
        let cat = |c| mentor_entry(&rules, c, MENTOR_SPIRIT, "mentor/cat").unwrap();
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
        let raven = |quality| mentor_entry(&rules, &adept, quality, "mentor/raven").unwrap();
        let count = |quality| lines(&raven(quality), "Adept advantage").len();
        assert_eq!([MENTOR_SPIRIT, "quality/spiritual-way"].map(count), [1, 2]);
        let eagle = mentor_entry(&rules, &adept, MENTOR_SPIRIT, "mentor/eagle").unwrap();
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
        assert_eq!(lines(&burnout, "Effects").len(), 1);
    }

    /// The picker finds an entry by its name, and no effect is left out or shown by its
    /// name in the code, such as `Category(Social)`.
    #[test]
    fn every_entry_is_worded() {
        let (rules, mystic) = awakened(MYSTIC_ADEPT);
        let entries = |category| -> Vec<Entry> {
            match category {
                "traditions" => rules
                    .traditions
                    .iter()
                    .filter_map(|t| tradition_entry(&rules, &mystic, &t.id))
                    .collect(),
                "mentor-spirits" => rules
                    .mentor_spirits
                    .iter()
                    .filter_map(|m| mentor_entry(&rules, &mystic, MENTOR_SPIRIT, &m.id))
                    .collect(),
                _ => rules
                    .qualities
                    .iter()
                    .filter_map(|q| way_entry(&rules, &mystic, &q.id))
                    .collect(),
            }
        };
        for category in ["traditions", "mentor-spirits", "qualities"] {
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
            let choices = m.magician_choice.values().flatten();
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
                Source::entry("", ""),
                &[],
            );
            assert_eq!(lines.len(), 1, "{effect:?}");
        }
    }
}
