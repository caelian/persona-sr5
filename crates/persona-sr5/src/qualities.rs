use super::*;

/// Karma against the creation maximums, and the positive and negative qualities.
pub(super) fn qualities(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let mut page = div().v_flex().gap_4();
    // Karma assumes valid references.
    if character.check(rules).is_empty() {
        let karma = character.karma(rules);
        let limits = &rules.creation;
        let positive = karma.positive_qualities - karma.drake;
        page = page.child(
            DescriptionList::new()
                .columns(2)
                .item(
                    "Positive Karma",
                    format!("{positive} / {}", limits.positive_quality_karma_max),
                    1,
                )
                .item(
                    "Negative Karma",
                    format!(
                        "{} / {}",
                        karma.negative_qualities, limits.negative_quality_karma_max
                    ),
                    1,
                ),
        );
    }
    page.child(section(rules, character, QualityKind::Positive, cx))
        .child(section(rules, character, QualityKind::Negative, cx))
}

fn section(
    rules: &Rules,
    character: &Character,
    kind: QualityKind,
    cx: &mut Context<Persona>,
) -> Div {
    let (title, add) = match kind {
        QualityKind::Positive => ("Positive qualities", "Add positive quality"),
        QualityKind::Negative => ("Negative qualities", "Add negative quality"),
    };
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(title));
    for (i, pick) in character.qualities.iter().enumerate() {
        let quality = rules.qualities.iter().find(|q| q.id == pick.id);
        // An unknown quality is listed too, so it can be removed.
        if quality.map_or(QualityKind::Positive, |q| q.kind) == kind {
            section = section.child(row(rules, character, i, quality, cx));
        }
    }
    let offers = offers(rules, character, kind);
    if offers.is_empty() {
        return section;
    }
    section.child(
        div()
            .h_flex()
            .child(tree_menu(title, add.into(), offers, cx)),
    )
}

/// Where the quality is picked, when that is not here.
fn picked_on(rules: &Rules, quality: &Quality) -> Option<&'static str> {
    if quality.way.is_some() || quality.mentor.is_some() {
        Some("Set on the Magic tab")
    } else if is_dracomorphosis(rules, &quality.id) {
        Some("Set on the Overview")
    } else {
        None
    }
}

/// Name, Karma, the choices and Remove of the pick at `i`.
fn row(
    rules: &Rules,
    character: &Character,
    i: usize,
    quality: Option<&Quality>,
    cx: &mut Context<Persona>,
) -> Div {
    let pick = &character.qualities[i];
    let karma = quality.map_or(String::new(), |q| {
        if character.quality_is_free(rules, pick) {
            "free".into()
        } else {
            character.quality_karma(q, pick).to_string()
        }
    });
    let mut row = div()
        .h_flex()
        .gap_2()
        .child(cell(300.0).child(display_name(rules, "qualities", &pick.id)))
        .child(cell(50.0).child(karma));
    if let Some(quality) = quality {
        row = match picked_on(rules, quality) {
            Some(place) => row.child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child(place),
            ),
            None => row.children(choices(character, i, quality, cx)),
        };
    }
    row.child(remove_button(
        format!("quality-{i}-remove"),
        cx,
        move |this, cx| edit_with_rules(this, cx, |r, c| remove(r, c, i)),
    ))
}

/// The pick's rating, karma parts and detail.
fn choices(
    character: &Character,
    i: usize,
    quality: &Quality,
    cx: &mut Context<Persona>,
) -> Vec<AnyElement> {
    let pick = &character.qualities[i];
    let repeatable = quality.repeatable;
    let mut choices = Vec::new();
    let max = u8::try_from(quality.ratings.len()).unwrap_or(u8::MAX);
    if max > 0 && !chooses_limit(&quality.effects) {
        let rating = stepper(
            format!("quality-{i}-rating"),
            pick.rating.unwrap_or(0),
            1..=max,
            cx,
            move |c, rating| edit_at(c, i, repeatable, |p| p.rating = Some(rating)),
        );
        choices.push(rating.into_any_element());
    }
    for (part, options) in &quality.karma_parts {
        let options = options
            .iter()
            .filter(|o| {
                let mut other = pick.clone();
                other.parts.insert(part.clone(), o.id.clone());
                !clashes(character, Some(i), &other, repeatable)
            })
            .map(|o| (format!("{} ({})", o.id, o.karma), o.id.clone()))
            .collect();
        let chosen = pick.parts.get(part).map_or("None", String::as_str);
        let label = format!("{part}: {chosen}");
        let part = part.clone();
        choices.push(select(
            format!("quality-{i}-{part}"),
            label,
            options,
            cx,
            move |_, c, option| {
                edit_at(c, i, repeatable, |p| {
                    p.parts.insert(part.clone(), option);
                })
            },
        ));
    }
    // The detail of a chosen skill is the exotic skill's name.
    if !chooses_skill(&quality.effects) {
        let none: MenuAction = Rc::new(move |this, _, cx| {
            this.edit(cx, |c| edit_at(c, i, repeatable, |p| p.detail = None))
        });
        let custom = ask_action("Detail".into(), move |c, text| {
            edit_at(c, i, repeatable, |p| p.detail = Some(text))
        });
        choices.push(menu(
            format!("quality-{i}-detail"),
            pick.detail.clone().unwrap_or("Detail".into()),
            vec![("None".into(), none), ("Custom...".into(), custom)],
            cx,
        ));
    }
    choices
}

/// Whether the pick can't be listed beside the others; `i` is its own place.
fn clashes(c: &Character, i: Option<usize>, pick: &QualityPick, repeatable: bool) -> bool {
    let mut others = c.qualities.iter().enumerate();
    others.any(|(j, other)| Some(j) != i && other.clashes(pick, repeatable))
}

/// Changes the pick at `i`, unless that makes it the same as another.
fn edit_at(c: &mut Character, i: usize, repeatable: bool, change: impl FnOnce(&mut QualityPick)) {
    let Some(mut pick) = c.qualities.get(i).cloned() else {
        return;
    };
    change(&mut pick);
    if !clashes(c, Some(i), &pick, repeatable) {
        c.qualities[i] = pick;
    }
}

/// Removes the pick at `i` and what the Magic tab or Overview drops along with it.
fn remove(rules: &Rules, c: &mut Character, i: usize) {
    let Some(pick) = c.qualities.get(i) else {
        return;
    };
    if is_way(rules, pick) {
        set_way(rules, c, None);
    } else if pick.id == MENTOR_SPIRIT {
        set_mentor(rules, c, MENTOR_SPIRIT, None);
    } else if is_dracomorphosis(rules, &pick.id) {
        set_dracomorphosis(rules, c, None);
    } else {
        c.qualities.remove(i);
    }
}

/// Whether a pick has to name something this tab can't set yet.
/// shortcut: such qualities are not offered, until the tab has menus for them.
fn needs_choice(quality: &Quality) -> bool {
    let effects = &quality.effects;
    effects.iter().any(|e| matches!(e, Effect::Choose { .. }))
        || chooses_skill(effects)
        || chooses_group(effects)
        || chooses_limit(effects)
        || chooses_matrix_action(effects)
        || chooses_spirit(effects)
}

/// Told apart by the detail alone, so adding one asks for it.
fn asks_detail(quality: &Quality) -> bool {
    quality.repeatable && quality.karma_parts.is_empty()
}

/// A valid new pick: rating 1 and the cheapest options, or the first others not taken.
fn new_pick(character: &Character, quality: &Quality) -> Option<QualityPick> {
    let first = QualityPick {
        id: quality.id.clone(),
        rating: (!quality.ratings.is_empty()).then_some(1),
        parts: quality
            .karma_parts
            .iter()
            .filter_map(|(part, options)| {
                Some((
                    part.clone(),
                    options.iter().min_by_key(|o| o.karma)?.id.clone(),
                ))
            })
            .collect(),
        ..Default::default()
    };
    let parts = quality.karma_parts.iter();
    let others = parts.flat_map(|(part, options)| options.iter().map(move |o| (part, o)));
    let others = others.map(|(part, option)| {
        let mut pick = first.clone();
        pick.parts.insert(part.clone(), option.id.clone());
        pick
    });
    std::iter::once(first.clone())
        .chain(others)
        .find(|p| asks_detail(quality) || !clashes(character, None, p, quality.repeatable))
}

/// The qualities of the kind the character may add here, by name.
fn offered<'a>(
    rules: &'a Rules,
    character: &Character,
    kind: QualityKind,
) -> Vec<(String, &'a Quality, QualityPick)> {
    let mut offered: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| q.kind == kind && picked_on(rules, q).is_none() && !needs_choice(q))
        // Without a price it can only be granted.
        .filter(|q| q.karma.is_some() || !q.ratings.is_empty() || !q.karma_parts.is_empty())
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .filter_map(|q| Some((q, new_pick(character, q)?)))
        .filter(|(q, pick)| character.meets_quality(rules, q, pick))
        .map(|(q, pick)| (display_name(rules, "qualities", &q.id), q, pick))
        .collect();
    offered.sort_by_key(|(name, ..)| name.to_lowercase());
    offered
}

/// The "Add" menu, mastery qualities in a submenu.
fn offers(rules: &Rules, character: &Character, kind: QualityKind) -> Vec<Node> {
    let (mut nodes, mut masteries) = (Vec::new(), Vec::new());
    for (name, quality, pick) in offered(rules, character, kind) {
        let fixed = quality.karma.is_some();
        let from = if fixed { "" } else { "from " };
        let karma = character.quality_karma(quality, &pick);
        let label = format!("{name} ({from}{karma} Karma)");
        let action: MenuAction = if asks_detail(quality) {
            ask_action(name, move |c, text| {
                let detail = Some(text);
                add(
                    c,
                    QualityPick {
                        detail,
                        ..pick.clone()
                    },
                    true,
                )
            })
        } else {
            let repeatable = quality.repeatable;
            Rc::new(move |this, _, cx| this.edit(cx, |c| add(c, pick.clone(), repeatable)))
        };
        let list = match quality.mastery {
            Some(_) => &mut masteries,
            None => &mut nodes,
        };
        list.push(Node::Item(label, action));
    }
    if !masteries.is_empty() {
        nodes.push(Node::Sub("Mastery qualities".into(), masteries));
    }
    nodes
}

fn add(c: &mut Character, pick: QualityPick, repeatable: bool) {
    if !clashes(c, None, &pick, repeatable) {
        c.qualities.push(pick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(rules: &Rules, c: &Character, id: &str) -> Option<QualityPick> {
        [QualityKind::Positive, QualityKind::Negative]
            .into_iter()
            .flat_map(|kind| offered(rules, c, kind))
            .find_map(|(_, q, pick)| (q.id == id).then_some(pick))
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
        let mut mage = human.clone();
        set_magic_type(&rules, &mut mage, Some("magician".into()));
        for c in [human, mage] {
            let before = c.check(&rules);
            for kind in [QualityKind::Positive, QualityKind::Negative] {
                let offered = offered(&rules, &c, kind);
                assert!(!offered.is_empty());
                for (_, quality, pick) in offered {
                    let mut c = c.clone();
                    add(&mut c, pick, quality.repeatable);
                    assert_eq!(c.check(&rules), before);
                }
            }
        }
    }

    #[test]
    fn offers_and_edits() {
        let (rules, mut c) = rules_and_human();
        // Granted only, picked elsewhere, not in Core, requirement not met.
        for id in ["reach", MENTOR_SPIRIT, "faceless", "astral-chameleon"] {
            assert_eq!(offer(&rules, &c, id), None, "{id}");
        }
        // A rated quality is offered once.
        let guard = offer(&rules, &c, "magic-resistance").unwrap();
        assert_eq!(guard.rating, Some(1));
        add(&mut c, guard, false);
        assert_eq!(offer(&rules, &c, "magic-resistance"), None);
        let before = c.check(&rules);
        // Home Ground is offered until each category is taken, never one twice.
        let ground = |c: &Character| offer(&rules, c, "home-ground");
        while let Some(pick) = ground(&c) {
            add(&mut c, pick, true);
        }
        assert_eq!(c.qualities.len(), 1 + 6);
        let taken = c.qualities[1].parts.clone();
        edit_at(&mut c, 2, true, |p| p.parts = taken.clone());
        assert_ne!(c.qualities[2].parts, taken);
        assert_eq!(c.check(&rules), before);
        remove(&rules, &mut c, 1);
        assert_eq!(ground(&c).map(|p| p.parts), Some(taken));
    }

    #[test]
    fn remove_cleans_up() {
        let (rules, mut c) = rules_and_human();
        set_magic_type(&rules, &mut c, Some(ADEPT.into()));
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        c.magic.as_mut().unwrap().powers = vec![PowerPick {
            id: "killing-hands".into(),
            mentor: true,
            ..Default::default()
        }];
        remove(&rules, &mut c, 0);
        assert!(c.qualities.is_empty());
        assert!(c.magic.unwrap().powers.is_empty());
    }
}
