use super::*;

/// A titled part of an entry's details: what it affects and how much, empty where the
/// label says it all.
#[derive(Debug, PartialEq)]
struct Section {
    title: &'static str,
    lines: Vec<(String, String)>,
}

fn section(title: &'static str, lines: Vec<(String, String)>) -> Section {
    Section { title, lines }
}

/// What a details pane shows about an entry.
struct Entry<'a> {
    category: &'static str,
    id: &'a str,
    sections: Vec<Section>,
    unmodelled: bool,
}

/// An offer whose details `entry` gathers once it is selected.
fn offer(
    rules: &Rules,
    category: &'static str,
    id: &str,
    set: impl Fn(&Rules, &mut Character, &str) + 'static,
    entry: impl for<'a> Fn(&'a Rules, &Character, &str) -> Option<Entry<'a>> + 'static,
) -> Offer {
    let (chosen, shown) = (id.to_owned(), id.to_owned());
    let action = rules_action(move |r, c| set(r, c, &chosen));
    Offer::new(
        display_name(rules, category, id),
        Pick::Show {
            select: Rc::new(|_, _, _| ()),
            details: Rc::new(move |this, _, cx| {
                let (rules, character) = (this.rules.as_ref().ok()?, this.character.as_ref()?);
                let entry = entry(rules, character, &shown)?;
                Some(Details {
                    body: entry_body(rules, entry, cx).into_any_element(),
                    button: "Choose",
                    action: Ok(action.clone()),
                })
            }),
        },
    )
}

fn entry_body(rules: &Rules, entry: Entry, cx: &App) -> Div {
    let name = display_name(rules, entry.category, entry.id);
    let sections = entry.sections.into_iter().filter(|s| !s.lines.is_empty());
    let sections = sections.map(|section| {
        let lines = section.lines.into_iter();
        div()
            .v_flex()
            .pt_2()
            .child(div().font_semibold().child(section.title))
            .children(lines.map(|(label, value)| long_line(label, value, cx)))
    });
    let more = entry
        .unmodelled
        .then(|| muted("Does more, not calculated by the app", cx).pt_2());
    let source = source_text(rules, entry.category, entry.id);
    div()
        .v_flex()
        .child(heading(name, cx).text_base())
        .children(sections)
        .children(more)
        .children(source.map(|(label, s)| line(label.into(), s, false, cx).pt_2()))
}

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
        let drain = casts.then(|| format!("{:?}", t.drain[1]));
        Offer {
            note: drain.clone().unwrap_or_default(),
            group: drain,
            ..offer(rules, "traditions", &t.id, set, tradition_entry)
        }
    });
    let chosen = current.map(|id| display_name(rules, "traditions", id));
    let clear = rules_action(|r, c| set_tradition(r, c, None));
    chooser("tradition", chosen, offers.collect(), clear, cx)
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
    let clear = rules_action(move |r, c| set_mentor(r, c, &quality, None));
    chooser("mentor", chosen, offers.collect(), clear, cx)
}

pub(super) fn way_chooser(
    rules: &Rules,
    ways: Vec<&Quality>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let set = |r: &Rules, c: &mut Character, id: &str| set_way(r, c, Some(id));
    let offers = ways.into_iter().map(|q| Offer {
        note: q.karma.map_or(String::new(), |k| format!("{k} Karma")),
        ..offer(rules, "qualities", &q.id, set, way_entry)
    });
    let chosen = current.map(|id| display_name(rules, "qualities", id));
    let clear = rules_action(|r, c| set_way(r, c, None));
    chooser("way", chosen, offers.collect(), clear, cx)
}

/// What the effects of `source` add and grant. `skills` are those a skill still to be
/// chosen may be.
fn effect_lines(
    rules: &Rules,
    effects: &[Effect],
    source: Source,
    skills: &[SkillSet],
) -> Vec<(String, String)> {
    let mut lines: Vec<_> = effects
        .iter()
        .filter_map(|effect| {
            if let Effect::Grant { quality, parts } = effect {
                let parts = parts.values();
                let parts: Vec<_> = parts
                    .map(|p| choice_name(rules, "qualities", quality, p).to_lowercase())
                    .collect();
                let name = display_name(rules, "qualities", quality);
                return Some((with_choice(name, &parts.join(", ")), "granted".into()));
            }
            let bonus = SourceBonus::of(effect, source)?;
            let (label, by) = bonus_text(rules, &bonus);
            let open = BonusTo::Pool(&PoolTarget::Skill(SkillRef::Chosen));
            let label = match bonus.to == open {
                true => skills_text(rules, skills),
                false => label,
            };
            Some((label, by))
        })
        .collect();
    // One condition may cover several skills.
    lines.dedup();
    lines
}

/// "Artisan or Engineering group".
fn skills_text(rules: &Rules, sets: &[SkillSet]) -> String {
    let names: Vec<_> = sets
        .iter()
        .map(|set| match set {
            SkillSet::Skill(id) => display_name(rules, "skills", id),
            SkillSet::Group(SkillRef::Id(id)) => {
                format!("{} group", display_name(rules, "skill-groups", id))
            }
            SkillSet::Category(category) => format!("{category:?} skills"),
            set => format!("{set:?}"),
        })
        .collect();
    names.join(" or ")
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
        let attribute = entry.attribute.map(|a| format!("{a:?}"));
        let choice = attribute.unwrap_or_else(|| skills_text(rules, &entry.skills));
        let amount = match (entry.points, entry.level) {
            (Some(points), _) => format!("free for {points} PP"),
            (None, Some(level)) => format!("free, level {level}"),
            (None, None) => "free".into(),
        };
        (with_choice(names.join(" or "), &choice), amount)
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
    if character.follows_tradition(rules) {
        let mut with = character.clone();
        set_tradition(rules, &mut with, Some(id.into()));
        let dice = with.test_pool(rules, Test::Drain).total();
        values.push(("Dice to resist Drain".into(), dice.to_string()));
        let lines = tradition_lines(rules, tradition).into_iter();
        values.extend(lines.map(|(label, value)| (label.to_owned(), value)));
        if tradition.possession {
            values.push((
                "Spirits possess instead of materializing".into(),
                String::new(),
            ));
        }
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
        free.push((format!("One mastery of up to {max} Karma"), String::new()));
    }
    Some(Entry {
        category: "traditions",
        id: &tradition.id,
        sections: vec![
            section("Drain and spirits", values),
            section("Effects", effects),
            section("Qualities open to you for no Karma", free),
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
    let mut sections = vec![section("Every follower", lines(&mentor.all))];
    if magician {
        sections.push(section("Magician advantage", lines(&mentor.magician)));
        let choices = mentor.magician_choice.values();
        let choices = choices.flat_map(|effects| lines(effects)).collect();
        sections.push(section("Magician advantage, one of", choices));
    }
    let powers = free_power_lines(rules, &after);
    sections.push(section("Adept advantage", powers));
    let mut against = lines(&mentor.disadvantage);
    if let Some(test) = &mentor.test {
        let [a, b] = test.attributes;
        let threshold = test.threshold.map_or(String::new(), |n| format!(" ({n})"));
        let dice = after.test_pool(rules, Test::Mentor).total();
        against.push((
            format!("{a:?} + {b:?}{threshold} test"),
            format!("{dice} dice"),
        ));
        let when = test.when.iter();
        against.extend(when.map(|id| (display_name(rules, "conditions", id), String::new())));
    }
    sections.push(section("Disadvantage", against));
    Some(Entry {
        category: "mentor-spirits",
        id: &mentor.id,
        sections,
        unmodelled: mentor.unmodelled,
    })
}

fn way_entry<'a>(rules: &'a Rules, character: &Character, id: &str) -> Option<Entry<'a>> {
    let quality = rules.qualities.iter().find(|q| q.id == id)?;
    let way = quality.way.as_ref()?;
    let power = |id: &str| display_name(rules, "adept-powers", id);
    let mut discounts: Vec<_> = way
        .powers
        .iter()
        .map(|p| {
            let limits: Vec<_> = p.limits.iter().map(|l| format!("{l:?} limit")).collect();
            let only = [skills_text(rules, &p.skills), limits.join(" or ")].concat();
            (with_choice(power(&p.id), &only), String::new())
        })
        .collect();
    if !way.except.is_empty() {
        let except: Vec<_> = way.except.iter().map(|id| power(id)).collect();
        discounts.push((
            format!("Every power but {}", except.join(", ")),
            String::new(),
        ));
    }
    if way.other_way {
        discounts.push(("One power from another Way's list".into(), String::new()));
    }
    if !discounts.is_empty() {
        let max = character.way_discount_max(rules).to_string();
        discounts.insert(0, ("Most at once, one per 2 Magic".into(), max));
    }
    let pick = QualityPick {
        id: id.into(),
        ..Default::default()
    };
    let mut effects = effect_lines(rules, &quality.effects, Source::Quality(&pick), &[]);
    let mentor = quality.mentor.map(|kind| match kind {
        MentorKind::Any => "Brings a mentor spirit",
        MentorKind::Animal => "Brings an animal mentor spirit",
    });
    let alphaware = way
        .standard_as_alphaware
        .then_some("Standard implants cost the Essence of alphaware");
    let texts = mentor.into_iter().chain(alphaware);
    effects.extend(texts.map(|text| (text.to_owned(), String::new())));
    let karma = character.quality_karma(quality, &pick).to_string();
    Some(Entry {
        category: "qualities",
        id: &quality.id,
        sections: vec![
            section("Cost", vec![("Karma".into(), karma)]),
            section("Effects", effects),
            section("Powers it can discount", discounts),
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

    fn lines(entry: &Entry, title: &str) -> Vec<String> {
        let sections = entry.sections.iter().filter(|s| s.title == title);
        let lines = sections.flat_map(|s| &s.lines);
        lines.map(|(label, by)| format!("{label}: {by}")).collect()
    }

    #[test]
    fn a_mentor_tells_its_advantages_for_the_magic_type() {
        let (rules, adept) = awakened(ADEPT);
        let (_, mystic) = awakened(MYSTIC_ADEPT);
        let (_, magician) = awakened("magician");
        let cat = |c| mentor_entry(&rules, c, MENTOR_SPIRIT, "cat").unwrap();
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
        let raven = |quality| mentor_entry(&rules, &adept, quality, "raven").unwrap();
        let count = |quality| lines(&raven(quality), "Adept advantage").len();
        assert_eq!([MENTOR_SPIRIT, "spiritual-way"].map(count), [1, 2]);
        let eagle = mentor_entry(&rules, &adept, MENTOR_SPIRIT, "eagle").unwrap();
        assert_eq!(
            lines(&eagle, "Disadvantage"),
            ["Allergy (common, mild): granted"]
        );
    }

    #[test]
    fn a_tradition_tells_its_drain_only_to_casters() {
        let (rules, mut magician) = awakened("magician");
        magician.attributes.insert(Attribute::Logic, 5);
        let hermetic = tradition_entry(&rules, &magician, "hermetic").unwrap();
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
        set_tradition(&rules, &mut adept, Some("norse-berserker".into()));
        adept.magic.as_mut().unwrap().powers.push(PowerPick {
            id: "berserk".into(),
            mentor: true,
            ..Default::default()
        });
        let berserker = tradition_entry(&rules, &adept, "norse-berserker").unwrap();
        assert!(lines(&berserker, "Drain and spirits").is_empty());
        assert_eq!(lines(&berserker, "Effects"), ["Berserk: free"]);
    }

    #[test]
    fn a_way_tells_its_powers() {
        let (rules, adept) = awakened(ADEPT);
        let way = |id| way_entry(&rules, &adept, id).unwrap();
        let powers = lines(&way("warriors-way"), "Powers it can discount");
        assert_eq!(powers[0], "Most at once, one per 2 Magic: 3");
        assert!(powers.contains(&"Improved Ability (Combat skills): ".into()));
        assert!(powers.contains(&"Improved Potential (Physical limit): ".into()));
        let powers = lines(&way("magicians-way"), "Powers it can discount");
        assert_eq!(powers[1], "Every power but Improved Reflexes: ");
        let burnout = way("burnouts-way");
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
