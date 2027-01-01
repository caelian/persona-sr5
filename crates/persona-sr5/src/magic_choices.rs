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
            ..offer(
                Free::Never,
                rules,
                Category::Traditions,
                &t.id,
                set,
                tradition_entry,
            )
        }
    });
    let chosen = current.map(|id| display_name(rules, Category::Traditions, id));
    let clear = rules_action(|r, c| set_tradition(r, c, None));
    chooser("tradition", chosen, offers.collect(), Some(clear), cx)
}

pub(super) fn mentor_chooser<'a>(
    rules: &Rules,
    quality: &QualityId,
    mentors: impl Iterator<Item = &'a MentorSpirit>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let offers = mentors.map(|m| {
        let (set, shown) = (quality.clone(), quality.clone());
        offer(
            Free::Given,
            rules,
            Category::MentorSpirits,
            &m.id,
            move |r, c, id| set_mentor(r, c, &set, Some(id.into())),
            move |r, c, id| mentor_entry(r, c, &shown, id),
        )
    });
    let chosen = current.map(|id| display_name(rules, Category::MentorSpirits, id));
    let quality = quality.clone();
    let clear = played_action(Free::Lost, move |r, c| set_mentor(r, c, &quality, None));
    chooser("mentor", chosen, offers.collect(), Some(clear), cx)
}

pub(super) fn way_chooser(
    rules: &Rules,
    character: &Character,
    ways: Vec<&Quality>,
    current: Option<&str>,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let set = |r: &Rules, c: &mut Character, id: &str| set_way(r, c, Some(&id.into()));
    let offers = ways.into_iter().map(|q| Offer {
        note: tr!("{karma} Karma", karma = way_karma(rules, character, q)),
        ..offer(
            Free::Given,
            rules,
            Category::Qualities,
            &q.id,
            set,
            way_entry,
        )
    });
    let chosen = current.map(|id| display_name(rules, Category::Qualities, id));
    let clear = played_action(Free::Lost, |r, c| set_way(r, c, None));
    chooser("way", chosen, offers.collect(), Some(clear), cx)
}

/// The free adept powers `character` can still pick.
fn free_power_lines(rules: &Rules, character: &Character) -> Vec<(String, String)> {
    let free = character.mentor_powers(rules).1;
    let lines = free.iter();
    lines.map(|free| free_power(rules, free)).collect()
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
    let source = Source::entry(Category::Traditions, &tradition.id);
    let mut effects = effect_lines(rules, &tradition.effects, source, &[]);
    effects.extend(free_power_lines(rules, &after));
    let mut free: Vec<_> = tradition
        .free_qualities
        .iter()
        .map(|id| (display_name(rules, Category::Qualities, id), String::new()))
        .collect();
    if let Some(max) = tradition.free_mastery {
        free.push((tr!("One mastery of up to {max} Karma", max), String::new()));
    }
    Some(Entry {
        category: Category::Traditions,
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
    quality: &QualityId,
    id: &str,
) -> Option<Entry<'a>> {
    let mentor = rules.mentor_spirits.iter().find(|m| m.id == id)?;
    // Without the choices made for the current one.
    let pick = QualityPick {
        id: quality.clone(),
        mentor: Some(id.into()),
        ..Default::default()
    };
    let mut after = character.clone();
    after.qualities.retain(|q| q.id != *quality);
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

    let lines = |effects: &[Effect]| {
        effect_lines(rules, effects, Source::Mentor(&pick), &mentor.skill_choice)
    };
    let either = |choices: &BTreeMap<String, Vec<Effect>>| {
        choices
            .values()
            .flat_map(|effects| lines(effects))
            .collect()
    };
    let mut sections = vec![
        section(tr!("Every follower"), lines(&mentor.all)),
        section(tr!("Every follower, one of"), either(&mentor.all_choice)),
    ];
    if magician {
        sections.push(section(tr!("Magician advantage"), lines(&mentor.magician)));
        let choices = either(&mentor.magician_choice);
        sections.push(section(tr!("Magician advantage, one of"), choices));
    }
    let powers = free_power_lines(rules, &after);
    sections.push(section(tr!("Adept advantage"), powers));
    let mut against = lines(&mentor.disadvantage);
    if let Some(test) = &mentor.test {
        let dice = after.test_pool(rules, Test::Mentor).total();
        against.push((mentor_test_text(test), tr!("{dice} dice", dice)));
        let when = test.when.iter();
        against
            .extend(when.map(|id| (display_name(rules, Category::Conditions, id), String::new())));
    }
    sections.push(section(tr!("Disadvantage"), against));
    Some(Entry {
        category: Category::MentorSpirits,
        id: &mentor.id,
        sections,
        unmodelled: mentor.unmodelled,
    })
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
    let quality = rules.qualities.iter().find(|q| *q.id == *id)?;
    let way = quality.way.as_ref()?;
    let powers = way_powers(rules, way).into_iter();
    let mut discounts: Vec<_> = powers.map(|power| (power, String::new())).collect();
    if !discounts.is_empty() {
        let max = character.way_discount_max(rules).to_string();
        discounts.insert(0, (tr!("Most at once, one per 2 Magic").into(), max));
    }
    let pick = QualityPick {
        id: quality.id.clone(),
        ..Default::default()
    };
    let mut effects = effect_lines(rules, &quality.effects, Source::Quality(&pick), &[]);
    let texts = way_texts(rules, quality).into_iter();
    effects.extend(texts.map(|text| (text, String::new())));
    let karma = way_karma(rules, character, quality).to_string();
    Some(Entry {
        category: Category::Qualities,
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
mod tests;
