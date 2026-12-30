use super::*;

/// The Karma an entry costs with point-buy, or what each letter of its priority `column`
/// gives for it, as a note for the list and a section for the details.
fn price(
    rules: &Rules,
    character: &Character,
    column: PriorityField,
    karma: Option<&u16>,
    gives: impl Fn(&PriorityRow) -> Option<String>,
) -> (String, Section) {
    let mut creation = character.creation.clone();
    let Some(priorities) = creation_parts(&mut creation).1 else {
        let karma = karma.copied().unwrap_or(0);
        let cost = vec![(tr!("Karma").into(), karma.to_string())];
        return (tr!("{karma} Karma", karma), section(tr!("Cost"), cost));
    };
    let current = *column(priorities);
    let note = gives(&rules.priority[&current]);
    let lines = LETTERS.into_iter().filter_map(|letter| {
        let text = format!("{letter:?}: {}", gives(&rules.priority[&letter])?);
        let yours = if letter == current { tr!("yours") } else { "" };
        Some((text, yours.into()))
    });
    (
        note.unwrap_or_else(|| tr!("Not at priority {letter}", letter = format!("{current:?}"))),
        section(tr!("By priority"), lines.collect()),
    )
}

fn metatype_price(rules: &Rules, character: &Character, id: &str) -> (String, Section) {
    let karma = rules.point_buy.metatype_karma.get(id);
    price(rules, character, PRIORITY_FIELDS[0], karma, |row| {
        metatype_points(rules, row, id)
    })
}

fn magic_type_price(rules: &Rules, character: &Character, kind: &MagicType) -> (String, Section) {
    let karma = rules.point_buy.magic_type_karma.get(&kind.id);
    price(rules, character, PRIORITY_FIELDS[2], karma, |row| {
        Some(magic_option_text(kind, row.magic.get(&kind.id)?))
    })
}

/// "7 special points, 4 Karma": what a priority row gives and asks for the metatype.
pub(super) fn metatype_points(rules: &Rules, row: &PriorityRow, id: &str) -> Option<String> {
    let points = counted(
        *row.special_attribute_points.get(id)?,
        tr!("special point"),
        tr!("special points"),
    );
    let metatype = rules.metatype(id)?;
    Some(match metatype.priority_karma {
        0 => points,
        karma => tr!("{points}, {karma} Karma", points, karma),
    })
}

/// The metatypes, each followed by its metavariants as a further stage.
pub(super) fn metatype_chooser(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let metatypes = rules.metatypes.iter();
    let metatypes = metatypes.filter(|m| allowed(rules, character, "metatypes", &m.id));
    let set = |r: &Rules, c: &mut Character, id: &str| set_metatype(r, c, id.into());
    let offers = metatypes.map(|m| Offer {
        note: metatype_price(rules, character, &m.id).0,
        under: m.variant_of.as_ref().map(|base| Under {
            parent: display_name(rules, "metatypes", base),
            stage: tr!("Metavariant"),
        }),
        ..offer(Free::Never, rules, "metatypes", &m.id, set, metatype_entry)
    });
    let chosen = display_name(rules, "metatypes", &character.metatype);
    chooser("metatype", Some(chosen), offers.collect(), None, cx)
}

fn metatype_entry<'a>(rules: &'a Rules, character: &Character, id: &str) -> Option<Entry<'a>> {
    let metatype = rules.metatype(id)?;
    let attributes = NATURAL.into_iter().filter_map(|a| {
        let range = metatype.attributes.get(a)?;
        Some((
            attribute_name(a).to_owned(),
            tr!("{min} to {max}", min = range.min, max = range.max),
        ))
    });
    let source = Source::entry("metatypes", &metatype.id);
    let mut traits = effect_lines(rules, &metatype.effects, source, &[]);
    let sprint = format!("+{} m", metatype.sprint_per_hit);
    traits.push((tr!("Sprint, per hit").into(), sprint));
    Some(Entry {
        category: "metatypes",
        id: &metatype.id,
        sections: vec![
            metatype_price(rules, character, id).1,
            section(tr!("Attributes"), attributes.collect()),
            section(tr!("Traits"), traits),
        ],
        unmodelled: metatype.unmodelled,
    })
}

/// "None" removes the magic.
pub(super) fn magic_type_chooser(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let types = rules.magic_types.iter();
    let types = types.filter(|t| allowed(rules, character, "magic-types", &t.id));
    let set = |r: &Rules, c: &mut Character, id: &str| set_magic_type(r, c, Some(id.into()));
    let offers = types.map(|t| Offer {
        note: magic_type_price(rules, character, t).0,
        ..offer(
            Free::Never,
            rules,
            "magic-types",
            &t.id,
            set,
            magic_type_entry,
        )
    });
    let current = character.magic.as_ref();
    let chosen = current.map(|m| display_name(rules, "magic-types", &m.kind));
    let clear = rules_action(|r, c| set_magic_type(r, c, None));
    chooser("magic-type", chosen, offers.collect(), Some(clear), cx)
}

fn magic_type_entry<'a>(rules: &'a Rules, character: &Character, id: &str) -> Option<Entry<'a>> {
    let kind = rules.magic_types.iter().find(|t| t.id == id)?;
    // Without what the character's own type and qualities open.
    let mut mundane = character.clone();
    mundane.magic = None;
    mundane.qualities.clear();
    let mut after = mundane.clone();
    set_magic_type(rules, &mut after, Some(id.into()));
    let casts = after.follows_tradition(rules);
    if let Some(magic) = &mut after.magic {
        // Its groups have a section of their own.
        magic.aspect = None;
    }
    let mut skills = Vec::new();
    for skill in &rules.skills {
        if after.skill_available(rules, skill) && !mundane.skill_available(rules, skill) {
            let name = match &skill.group {
                Some(id) => group_name(rules, id),
                None => display_name(rules, "skills", &skill.id),
            };
            skills.push((name, String::new()));
        }
    }
    skills.sort_by_cached_key(|(name, _)| sort_key(name));
    skills.dedup();
    let aspects = kind.aspects.iter();
    let aspects = aspects.map(|id| (group_name(rules, id), String::new()));

    let mut uses = Vec::new();
    if casts {
        let by_group = if kind.aspects.is_empty() {
            ""
        } else {
            tr!("by its group")
        };
        uses.push((tr!("Spells, rituals, preparations").into(), by_group.into()));
        uses.push((tr!("Follows a tradition").into(), String::new()));
    }
    if kind.attribute == Attribute::Resonance {
        uses.push((tr!("Complex forms").into(), String::new()));
    }
    let points = match id {
        ADEPT => Some(tr!("1 PP per Magic").into()),
        MYSTIC_ADEPT => Some(tr!(
            "{karma} Karma per PP",
            karma = rules.point_buy.power_point
        )),
        _ => None,
    };
    uses.extend(points.map(|points| (tr!("Adept powers").into(), points)));
    Some(Entry {
        category: "magic-types",
        id: &kind.id,
        sections: vec![
            magic_type_price(rules, character, kind).1,
            section(tr!("Uses"), uses),
            section(tr!("One group, chosen for good"), aspects.collect()),
            section(tr!("Opens the skills"), skills),
        ],
        unmodelled: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_priority(c: &mut Character) {
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::A,
                magic: Priority::C,
                skills: Priority::B,
                resources: Priority::E,
            },
        };
    }

    #[test]
    fn a_metatype_tells_its_price_and_attributes() {
        let (rules, mut c) = rules_and_human();
        let troll = metatype_entry(&rules, &c, "metatype/troll").unwrap();
        assert_eq!(lines(&troll, "Cost"), ["Karma: 90"]);
        assert_eq!(lines(&troll, "Attributes")[0], "Body: 5 to 10");
        assert!(lines(&troll, "Traits").contains(&"Dermal Armor: granted".into()));
        by_priority(&mut c);
        assert_eq!(
            metatype_price(&rules, &c, "metatype/troll").0,
            "Not at priority D"
        );
        let troll = metatype_entry(&rules, &c, "metatype/troll").unwrap();
        assert_eq!(
            lines(&troll, "By priority"),
            ["A: 5 special points: ", "B: 0 special points: "]
        );
        let human = metatype_entry(&rules, &c, "metatype/human").unwrap();
        assert!(lines(&human, "By priority")[3].ends_with(": yours"));
        let oni = metatype_entry(&rules, &c, "metatype/oni").unwrap();
        assert_eq!(
            lines(&oni, "By priority")[0],
            "A: 7 special points, 4 Karma: "
        );
    }

    #[test]
    fn a_magic_type_tells_what_it_opens() {
        let (rules, mut c) = rules_and_human();
        // What the character has now changes nothing.
        set_magic_type(&rules, &mut c, Some("magic-type/technomancer".into()));
        let of = |c: &Character, id, title| lines(&magic_type_entry(&rules, c, id).unwrap(), title);
        let skills = |id| of(&c, id, "Opens the skills");
        assert_eq!(skills("magic-type/technomancer"), ["Tasking group: "]);
        assert_eq!(skills(ADEPT), ["Astral Combat: "]);
        assert_eq!(skills("magic-type/magician").len(), 5);
        assert_eq!(
            skills("magic-type/aspected-magician"),
            ["Assensing: ", "Astral Combat: "]
        );
        let groups = of(
            &c,
            "magic-type/aspected-magician",
            "One group, chosen for good",
        );
        assert_eq!(groups.len(), 3);
        assert_eq!(of(&c, ADEPT, "Uses"), ["Adept powers: 1 PP per Magic"]);
        assert_eq!(
            of(&c, "magic-type/technomancer", "Uses"),
            ["Complex forms: "]
        );
        assert_eq!(of(&c, "magic-type/magician", "Cost"), ["Karma: 30"]);
        by_priority(&mut c);
        let adept = of(&c, ADEPT, "By priority");
        assert_eq!(adept[0], "B: Magic 6, 1 skill at 4: ");
    }
}
