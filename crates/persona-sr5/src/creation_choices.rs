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
    let metatypes = metatypes.filter(|m| allowed(rules, character, Category::Metatypes, &m.id));
    let set = |r: &Rules, c: &mut Character, id: &str| set_metatype(r, c, id.into());
    let offers = metatypes.map(|m| Offer {
        note: metatype_price(rules, character, &m.id).0,
        under: m.variant_of.as_ref().map(|base| Under {
            parent: display_name(rules, Category::Metatypes, base),
            stage: tr!("Metavariant"),
        }),
        ..offer(
            Free::Never,
            rules,
            Category::Metatypes,
            &m.id,
            set,
            metatype_entry,
        )
    });
    let chosen = display_name(rules, Category::Metatypes, &character.metatype);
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
    let source = Source::entry(Category::Metatypes, &metatype.id);
    let mut traits = effect_lines(rules, &metatype.effects, source, &[]);
    let sprint = format!("+{} m", metatype.sprint_per_hit);
    traits.push((tr!("Sprint, per hit").into(), sprint));
    Some(Entry {
        category: Category::Metatypes,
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
    let types = types.filter(|t| allowed(rules, character, Category::MagicTypes, &t.id));
    let set = |r: &Rules, c: &mut Character, id: &str| set_magic_type(r, c, Some(id.into()));
    let offers = types.map(|t| Offer {
        note: magic_type_price(rules, character, t).0,
        ..offer(
            Free::Never,
            rules,
            Category::MagicTypes,
            &t.id,
            set,
            magic_type_entry,
        )
    });
    let current = character.magic.as_ref();
    let chosen = current.map(|m| display_name(rules, Category::MagicTypes, &m.kind));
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
                None => display_name(rules, Category::Skills, &skill.id),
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
        category: Category::MagicTypes,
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
mod tests;
