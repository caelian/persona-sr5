use super::details::*;
use super::drugs::{dependency_name, habit_text};
use super::*;

use persona_sr5_core::edit::qualities::*;

pub(super) const LIMITS: [Limit; 3] = [Limit::Physical, Limit::Mental, Limit::Social];

/// Column widths of the qualities; the name takes the rest.
const CHOICES: f32 = 470.0;
const KARMA: f32 = 60.0;

/// Karma against the creation maximums, and the positive and negative qualities.
pub(super) fn qualities(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let kinds = [QualityKind::Positive, QualityKind::Negative];
    let gauges = kinds.into_iter().filter_map(|kind| {
        let title = match kind {
            QualityKind::Positive => tr!("Positive Karma"),
            QualityKind::Negative => tr!("Negative Karma"),
        };
        let (spent, max) = kind_karma(rules, character, kind)?;
        let (number, about) = left_of(max - spent, max.to_string(), |n| n.to_string());
        Some(gauge(title, number, about, spent, max, cx).w(px(300.0)))
    });
    let gauges: Vec<_> = gauges.collect();
    let gauges = (!gauges.is_empty()).then(|| div().h_flex().gap_8().children(gauges));
    let lists = kinds.map(|kind| section(rules, character, kind, cx));
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .children(gauges)
        .children(lists)
}

/// The Karma of the kind's qualities that counts against its creation maximum, and that
/// maximum. `None` in play, where there is none, and while the character has errors, as Karma
/// assumes valid references.
fn kind_karma(rules: &Rules, character: &Character, kind: QualityKind) -> Option<(i64, i64)> {
    if character.career.is_some() || !character.check(rules).is_empty() {
        return None;
    }
    let karma = character.karma(rules);
    let limits = &rules.creation;
    Some(match kind {
        QualityKind::Positive => (
            i64::from(karma.positive_qualities) - i64::from(karma.drake),
            limits.positive_quality_karma_max.into(),
        ),
        QualityKind::Negative => (
            karma.negative_qualities.into(),
            limits.negative_quality_karma_max.into(),
        ),
    })
}

fn section(
    rules: &Rules,
    character: &Character,
    kind: QualityKind,
    cx: &mut Context<Persona>,
) -> Div {
    let (title, none, id, add) = match kind {
        QualityKind::Positive => (
            tr!("Positive qualities"),
            tr!("No positive qualities chosen"),
            "quality-add-positive",
            tr!("Add positive quality"),
        ),
        QualityKind::Negative => (
            tr!("Negative qualities"),
            tr!("No negative qualities chosen"),
            "quality-add-negative",
            tr!("Add negative quality"),
        ),
    };
    let mut rows = Vec::new();
    let playing = character.career.is_some();
    for (name, karma, origin) in automatic(rules, character, kind) {
        // What creation charged says nothing in play.
        let karma = if playing { String::new() } else { karma };
        let cells = [note(origin, cx).into_any_element()];
        let row = columns_row(name.clone(), cells, karma, cx);
        rows.push((name, row.child(cell(REMOVE).flex_none())));
    }
    for (i, pick) in character.qualities.iter().enumerate() {
        let quality = rules.qualities.iter().find(|q| q.id == pick.id);
        // An unknown quality is listed too, so it can be removed.
        if quality.map_or(QualityKind::Positive, |q| q.kind) == kind {
            let name = quality_label(rules, pick);
            rows.push((name, row(rules, character, i, quality, cx)));
        }
    }
    let mut rows: Vec<_> = rows_by_name(rows).collect();
    if !rows.is_empty() {
        let head = head_row(cx)
            .gap_2p5()
            .pl_2()
            .child(div().flex_1().min_w(px(160.0)).child(tr!("Quality")))
            .child(cell(CHOICES).min_w_0().child(tr!("Choices")))
            .child(cell(KARMA).flex_none().child(match kind {
                _ if !playing => tr!("Karma"),
                QualityKind::Positive => "",
                QualityKind::Negative => tr!("Buy off"),
            }))
            .child(cell(REMOVE).flex_none());
        rows.insert(0, head);
    }
    let add = picker(id, add, offers(rules, character, kind), cx);
    let head = list_head(title, String::new(), add.into_iter().collect(), cx);
    magic_list(head, rows, none, cx)
}

/// The qualities of the kind that come with the metatype, the magic type or another
/// quality, as name, Karma and origin. They can't be changed here.
fn automatic(
    rules: &Rules,
    character: &Character,
    kind: QualityKind,
) -> Vec<(String, String, String)> {
    let mut rows = Vec::new();
    if kind == QualityKind::Positive
        && let Some(magic) = &character.magic
    {
        let karma = match character.karma(rules).magic_type {
            0 => tr!("free").into(),
            karma => karma.to_string(),
        };
        let name = display_name(rules, "magic-types", &magic.kind);
        let tab = Tab::Creation.name();
        let origin = tr!("Magic type, set on the {tab} tab", tab);
        rows.push((name, karma, origin));
    }
    let mut granted: Vec<_> = character
        .granted_qualities(rules)
        .into_iter()
        .filter(|g| {
            rules
                .qualities
                .iter()
                .any(|q| q.id == g.id && q.kind == kind)
        })
        .map(|g| {
            let mut origin = tr!("From {source}", source = source_label(rules, g.by));
            let parts = g.parts.iter().map(|(part, option)| (&**part, &**option));
            for (part, option) in g.detail.map(|d| ("detail", d)).into_iter().chain(parts) {
                let [part, option] =
                    [part, option].map(|id| choice_name(rules, "qualities", g.id, id));
                origin += &format!(", {}: {}", in_sentence(&part), in_sentence(&option));
            }
            (
                display_name(rules, "qualities", g.id),
                tr!("free").into(),
                origin,
            )
        })
        .collect();
    granted.sort();
    rows.extend(granted);
    rows
}

/// A row up to the Karma column.
fn columns_row(
    name: String,
    choices: impl IntoIterator<Item = AnyElement>,
    karma: String,
    cx: &App,
) -> Div {
    let choices = cell(CHOICES)
        .h_flex()
        .min_w_0()
        .flex_wrap()
        .gap_x_3()
        .gap_y_1()
        .py_1()
        .children(choices);
    ruled_row(cx)
        .gap_2p5()
        .pl_2()
        .child(name_cell(name, String::new(), false, cx))
        .child(choices)
        .child(muted(karma, cx).flex_none().w(px(KARMA)))
}

/// Where the quality is picked, when that is not here.
pub(super) fn picked_on(rules: &Rules, quality: &Quality) -> Option<Tab> {
    if quality.way.is_some() || quality.mentor.is_some() {
        Some(Tab::Magic)
    } else if is_dracomorphosis(rules, &quality.id) {
        Some(Tab::Creation)
    } else {
        None
    }
}

/// Name, the choices, Karma and Remove of the pick at `i`.
fn row(
    rules: &Rules,
    character: &Character,
    i: usize,
    quality: Option<&Quality>,
    cx: &mut Context<Persona>,
) -> Div {
    let pick = &character.qualities[i];
    let karma = match quality {
        None => String::new(),
        Some(_) if character.career.is_some() => {
            let price = character.quality_price(character, rules, Some(pick), None);
            Some(price)
                .filter(|n| *n > 0)
                .map_or(String::new(), |n| n.to_string())
        }
        Some(quality) => karma_text(rules, character, quality, pick),
    };
    let cells = match quality.map(|q| (q, picked_on(rules, q))) {
        None => Vec::new(),
        Some((_, Some(tab))) => {
            vec![note(tr!("Set on the {tab} tab", tab = tab.name()), cx).into_any_element()]
        }
        Some((quality, None)) => {
            let choices = choices(rules, character, quality, pick, Some(i), cx);
            let labelled = choices.into_iter().map(|(label, control)| {
                let label = note(label, cx);
                let pair = div().h_flex().flex_none().gap_1p5().child(label);
                pair.child(control).into_any_element()
            });
            let labelled: Vec<_> = labelled.collect();
            let detail = detail_control(rules, character, quality, pick, i, cx);
            let habit = character.addiction(rules, pick);
            let about = habit.as_ref().and_then(habit_text);
            let about = about.map(|text| muted(text, cx).w_full().text_xs().into_any_element());
            labelled.into_iter().chain(detail).chain(about).collect()
        }
    };
    let name = display_name(rules, "qualities", &pick.id);
    let row = columns_row(name, cells, karma, cx);
    let remove = remove_button(
        format!("quality-{i}-remove"),
        cx,
        move |this, window, cx| {
            played_action(Free::Lost, move |r, c| remove(r, c, i))(this, window, cx)
        },
    );
    row.child(cell(REMOVE).flex_none().child(remove))
}

/// "7" or "free"; `pick` is the character's own, not a copy.
fn karma_text(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
) -> String {
    if character.quality_is_free(rules, pick) {
        tr!("free").into()
    } else {
        character.quality_karma(quality, pick).to_string()
    }
}

/// Puts `pick` in the place of the listed one at `i`, or of the draft in the picker.
fn put_action(i: Option<usize>, repeatable: Repeatable, pick: QualityPick) -> MenuAction {
    match i {
        Some(i) => rules_action(move |_, c| edit_at(c, i, repeatable, |p| *p = pick.clone())),
        None => Rc::new(move |this, _, cx| {
            this.quality_draft = Some(pick.clone());
            cx.notify();
        }),
    }
}

/// The labelled controls of the pick's rating, karma parts and typed choice. `i` is its
/// place in the list, `None` for the draft in the picker.
fn choices(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
    i: Option<usize>,
    cx: &mut Context<Persona>,
) -> Vec<(String, AnyElement)> {
    let id = i.map_or("quality-draft".to_string(), |i| format!("quality-{i}"));
    let repeatable = quality.repeatable;
    // What changing the listed one costs in play.
    let price = |to: &QualityPick| {
        i.filter(|_| character.career.is_some())
            .map(|_| character.quality_price(character, rules, Some(pick), Some(to)))
    };
    let priced = |to: &QualityPick| {
        let price = price(to).filter(|karma| *karma > 0);
        price.map(|karma| tr!("{karma} Karma", karma))
    };
    let mut choices = Vec::new();
    let max = u8::try_from(quality.ratings.len()).unwrap_or(u8::MAX);
    if chooses_limit(&quality.effects) {
        // The levels per limit make up the rating, 1 at least.
        let total = limit_levels(pick);
        for limit in LIMITS {
            let level = pick.limits.get(&limit).copied().unwrap_or(0);
            let others = total - level;
            let range = u8::from(others == 0)..=max.saturating_sub(others);
            let pick = pick.clone();
            let at_level = move |level| {
                let mut pick = pick.clone();
                set_or_remove(&mut pick.limits, limit, level);
                pick.rating = Some(limit_levels(&pick));
                pick
            };
            let id = format!("{id}-{limit:?}");
            let up = priced(&at_level(level.saturating_add(1)));
            let levels = steps_with(id, level, range, up, cx, move |this, window, cx, level| {
                put_action(i, repeatable, at_level(level))(this, window, cx)
            });
            choices.push((limit_name(limit).to_owned(), levels.into_any_element()));
        }
    } else if max > 0 {
        let rating = pick.rating.unwrap_or(0);
        let id = format!("{id}-rating");
        let up = priced(&at_rating(rules, pick, rating.saturating_add(1)));
        // A file may hold a rating above the maximum, to be lowered from there.
        let picks = (0..=max.max(rating)).map(|to| at_rating(rules, pick, to));
        let picks: Vec<_> = picks.collect();
        let set = move |this: &mut Persona, window: &mut Window, cx: &mut Context<Persona>, to| {
            put_action(i, repeatable, picks[usize::from(to)].clone())(this, window, cx)
        };
        let rating = steps_with(id, rating, 1..=max, up, cx, set);
        choices.push((tr!("Rating").into(), rating.into_any_element()));
    }
    let name = |part: &str| choice_name(rules, "qualities", &quality.id, part);
    for (part, options) in &quality.karma_parts {
        let options = options.iter().filter(|o| character.may_choose(rules, o));
        let options = options.filter_map(|o| {
            let mut other = pick.clone();
            other.parts.insert(part.clone(), o.id.clone());
            // What only the option before had to name.
            if quality.takes_detail(&pick.parts) && !quality.takes_detail(&other.parts) {
                other.detail = None;
            }
            let karma = price(&other).unwrap_or(o.karma.into());
            let label = match karma {
                0 => name(&o.id),
                _ => tr!("{name} ({karma} Karma)", name = name(&o.id), karma),
            };
            let open = !clashes(character, i, &other, repeatable);
            open.then(|| (label, put_action(i, repeatable, other)))
        });
        let chosen = pick
            .parts
            .get(part)
            .map_or(tr!("Choose…").into(), |o| name(o));
        let control = menu(format!("{id}-{part}"), chosen, options.collect(), cx);
        choices.push((name(part), control));
    }
    if chooses_dependency(&quality.effects) {
        let habits = habit_menu(rules, character, quality, pick, i, &id, cx);
        choices.push((detail_title(rules, quality, pick), habits));
        if has_open_kind(rules, pick) {
            let kinds = Dependency::ALL.map(|kind| {
                let pick = QualityPick {
                    dependency: Some(kind),
                    ..pick.clone()
                };
                (
                    capitalized(dependency_name(kind)),
                    put_action(i, repeatable, pick),
                )
            });
            let current = pick
                .dependency
                .map(|kind| capitalized(dependency_name(kind)));
            let current = current.unwrap_or(tr!("Choose…").into());
            let control = menu(format!("{id}-dependency"), current, kinds.into(), cx);
            choices.push((tr!("Dependency").into(), control));
        }
    }
    if !chooses_limit(&quality.effects)
        && let Some(title) = choice_title(rules, character, quality)
        && let Some(picks) = typed_picks(rules, character, quality, pick)
    {
        let options = picks.into_iter().map(|p| {
            let label = chosen(rules, &p).unwrap_or_default();
            (label, put_action(i, repeatable, p))
        });
        let current = chosen(rules, pick).unwrap_or(tr!("Choose…").into());
        let control = menu(format!("{id}-choice"), current, options.collect(), cx);
        choices.push((title.into(), control));
    }
    choices.extend(free_choices(rules, character, quality, pick, i, &id, cx));
    choices
}

/// A menu for each choice of a mastery and for the next one to make.
fn free_choices(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
    i: Option<usize>,
    id: &str,
    cx: &mut Context<Persona>,
) -> Vec<(String, AnyElement)> {
    let (made, count) = (pick.choices.len(), character.choice_count(rules, pick));
    let title = pick.choice_title(rules);
    let options = |place| character.choice_options(rules, pick, i, place);
    let next = made < count && !options(made).is_empty();
    let menus = (0..made + usize::from(next)).map(|place| {
        let options = options(place).into_iter().map(|option| {
            let mut other = pick.clone();
            other.choices.truncate(place);
            other.choices.push(option.to_owned());
            other
                .choices
                .extend(pick.choices.iter().skip(place + 1).cloned());
            let label = pick.choice_label(rules, option);
            (label, put_action(i, quality.repeatable, other))
        });
        // Such as after a rank less in the skill it goes by.
        let surplus = (made > count).then(|| {
            let mut other = pick.clone();
            other.choices.remove(place);
            let remove = put_action(i, quality.repeatable, other);
            (tr!("Remove").to_owned(), remove)
        });
        let options = options.chain(surplus).collect();
        let current = pick.choices.get(place);
        let current = current.map_or(tr!("Choose…").into(), |id| pick.choice_label(rules, id));
        let label = match count.max(made) {
            1 => title.clone(),
            _ => format!("{title} {}", place + 1),
        };
        (
            label,
            menu(format!("{id}-choice-{place}"), current, options, cx),
        )
    });
    menus.collect()
}

/// Whether what the addiction is to leaves its kind to the player.
fn has_open_kind(rules: &Rules, pick: &QualityPick) -> bool {
    let chosen = QualityPick {
        dependency: None,
        ..pick.clone()
    };
    chosen.depends(rules).is_none()
}

/// The addictive things to choose from, or something else to type.
fn habit_menu(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
    i: Option<usize>,
    id: &str,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let repeatable = quality.repeatable;
    let item = |category: &str, of: &str| {
        let mut other = QualityPick {
            detail: Some(Picked::listed(of)),
            ..pick.clone()
        };
        if !has_open_kind(rules, &other) {
            other.dependency = None;
        }
        let open =
            allowed(rules, character, category, of) && !clashes(character, i, &other, repeatable);
        open.then(|| (habit_name(rules, of), put_action(i, repeatable, other)))
    };
    let gear = |wanted: fn(GearCategory) -> bool| {
        let gear = rules.gear.iter();
        let gear = gear.filter(move |g| g.addiction.is_some() && wanted(g.category));
        gear.filter_map(|g| item("gear", &g.id))
    };
    let nodes = |mut items: Vec<(String, MenuAction)>| -> Vec<Node> {
        items.sort_by_cached_key(|(name, _)| sort_key(name));
        items.into_iter().map(|(l, a)| Node::Item(l, a)).collect()
    };
    let group = |title: &str, items: Vec<_>| {
        (!items.is_empty()).then(|| Node::Group(title.to_owned(), nodes(items)))
    };
    let drugs = gear(|c| c == GearCategory::Drugs).collect();
    let btls = gear(|c| c == GearCategory::Btls).collect();
    let others = gear(|c| !matches!(c, GearCategory::Drugs | GearCategory::Btls));
    let more = rules.addictions.iter();
    let more = more.filter_map(|a| item("addictions", &a.id));
    // The draft has a text field for it.
    let typed = match i {
        Some(i) => {
            let title = detail_title(rules, quality, pick);
            Node::Item(
                tr!("Something else…").into(),
                ask_action(title, move |_, c, text| {
                    edit_at(c, i, repeatable, |p| p.detail = Some(Picked::custom(text)))
                }),
            )
        }
        None => {
            let pick = QualityPick {
                detail: None,
                ..pick.clone()
            };
            Node::Item(
                tr!("Something else").into(),
                put_action(i, repeatable, pick),
            )
        }
    };
    let nodes = group(tr!("Drugs"), drugs)
        .into_iter()
        .chain(group(tr!("BTLs"), btls))
        .chain(nodes(others.chain(more).collect()))
        .chain([typed]);
    let current = pick.detail.as_ref();
    let current = current.map_or(tr!("Choose…").into(), |of| {
        detail_name(rules, ("qualities", &pick.id), of)
    });
    node_menu(format!("{id}-habit"), current, nodes.collect(), cx)
}

/// What the quality's typed choice is of.
fn choice_title(rules: &Rules, character: &Character, quality: &Quality) -> Option<&'static str> {
    let effects = &quality.effects;
    if effects.iter().any(|e| matches!(e, Effect::Choose { .. })) {
        Some(tr!("Attribute"))
    } else if chooses_limit(effects) {
        Some(tr!("Limit"))
    } else if chooses_skill(effects) {
        Some(tr!("Skill"))
    } else if chooses_group(effects) {
        Some(tr!("Skill group"))
    } else if chooses_matrix_action(effects) {
        Some(tr!("Matrix action"))
    } else if chooses_spirit(effects) {
        Some(tr!("Spirit"))
    } else if chooses_hand(rules, character, quality) {
        Some(tr!("Main hand"))
    } else {
        None
    }
}

/// With two arms there is only one hand it can be.
fn chooses_hand(rules: &Rules, character: &Character, quality: &Quality) -> bool {
    quality.repeatable == Repeatable::PerHand && character.has_second_arms(rules)
}

/// What the quality's `detail` names, such as "Allergen".
fn detail_title(rules: &Rules, quality: &Quality, pick: &QualityPick) -> String {
    if quality.takes_detail(&pick.parts) {
        choice_name(rules, "qualities", &quality.id, "detail")
    } else {
        tr!("Detail").into()
    }
}

/// Changes the detail of the listed pick at `i`. One the quality has no use for is
/// shown too, so it can be cleared.
fn detail_control(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
    i: usize,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    // The detail of a chosen skill is the exotic skill's name, that of an addiction a choice.
    if chooses_skill(&quality.effects)
        || chooses_dependency(&quality.effects)
        || !quality.takes_detail(&pick.parts) && pick.detail.is_none()
    {
        return None;
    }
    let repeatable = quality.repeatable;
    let title = detail_title(rules, quality, pick);
    let name = display_name(rules, "qualities", &quality.id);
    let mut items = detail_items(
        format!("{name}: {}", in_sentence(&title)),
        quality_options(rules, character, pick),
        move |_, c, detail| edit_at(c, i, repeatable, |p| p.detail = Some(detail)),
    );
    let id = format!("quality-{i}-detail");
    let Some(detail) = &pick.detail else {
        return Some(detail_button(id, format!("{title}…"), items, cx));
    };
    if !quality.takes_detail(&pick.parts) {
        let clear = rules_action(move |_, c| edit_at(c, i, repeatable, |p| p.detail = None));
        items.push((tr!("Clear").into(), clear));
    }
    let detail = detail_name(rules, ("qualities", &pick.id), detail);
    let control = detail_button(id, detail, items, cx);
    let pair = div().h_flex().flex_none().gap_1p5().child(note(title, cx));
    Some(pair.child(control).into_any_element())
}

/// The listed details of a quality, by name.
fn quality_options(
    rules: &Rules,
    character: &Character,
    pick: &QualityPick,
) -> Vec<(String, String)> {
    let listed = pick.listed_details(rules);
    detail_options(rules, character, ("qualities", &pick.id), &listed)
}

/// The pick's levels over all limits; a file may hold more than a `u8` adds up to.
fn limit_levels(pick: &QualityPick) -> u8 {
    pick.limits
        .values()
        .fold(0, |sum, n| sum.saturating_add(*n))
}

/// `base` once per value the quality's typed choice may have for the character;
/// `None` for a quality without one.
fn typed_picks(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    base: &QualityPick,
) -> Option<Vec<QualityPick>> {
    let effects = &quality.effects;
    let base = || base.clone();
    let allowed = |category: &str, id: &str| allowed(rules, character, category, id);
    let attributes = effects.iter().find_map(|e| match e {
        Effect::Choose { attribute, .. } => Some(attribute),
        _ => None,
    });
    let picks = if let Some(attributes) = attributes {
        attributes
            .iter()
            .filter(|a| character.attributes.contains_key(a))
            .map(|&a| QualityPick {
                attribute: Some(a),
                ..base()
            })
            .collect()
    } else if chooses_limit(effects) {
        LIMITS
            .map(|limit| QualityPick {
                rating: Some(1),
                limits: BTreeMap::from([(limit, 1)]),
                ..base()
            })
            .to_vec()
    } else if chooses_skill(effects) {
        let active = skill_options(rules, character, |s| character.skill_available(rules, s))
            .into_iter()
            .map(|(skill, detail)| QualityPick {
                skill: Some(skill),
                knowledge: None,
                detail,
                ..base()
            });
        let known = character.knowledge.iter();
        // A native language has no rating to change.
        let known = known.filter(|k| !k.native && !k.name.stored().trim().is_empty());
        let known = known.map(|k| QualityPick {
            skill: None,
            knowledge: Some(k.name.clone()),
            detail: None,
            ..base()
        });
        let min = quality.skill_min.unwrap_or(0);
        active
            .chain(known)
            .filter(|p| {
                p.skill_key()
                    .is_some_and(|key| character.rating_of(rules, key) >= min)
            })
            .collect()
    } else if chooses_group(effects) {
        // Core p.81 / GRW p.92: never a group the character could not use anyway.
        let usable = |s: &Skill| character.meets_requires(rules, s.requires.as_ref());
        rules
            .skill_groups
            .iter()
            .filter(|g| allowed("skill-groups", &g.id) && rules.members(&g.id).all(usable))
            .map(|g| QualityPick {
                group: Some(g.id.clone()),
                ..base()
            })
            .collect()
    } else if chooses_matrix_action(effects) {
        // Only actions with a test the character can take.
        let usable = |test: &MatrixTest| character.attributes.contains_key(&test.attribute);
        rules
            .matrix_actions
            .iter()
            .filter(|a| allowed("matrix-actions", &a.id) && a.test.as_ref().is_some_and(usable))
            .map(|a| QualityPick {
                matrix_action: Some(a.id.clone()),
                ..base()
            })
            .collect()
    } else if chooses_spirit(effects) {
        // Ruling (user): Spirit Affinity and Spirit Bane only on different types.
        let taken = |id: &String| {
            let mut others = character.qualities.iter().filter(|p| p.id != quality.id);
            others.any(|p| p.spirit.as_ref() == Some(id))
        };
        rules
            .spirits
            .iter()
            .filter(|s| allowed("spirits", &s.id) && !taken(&s.id))
            .map(|s| QualityPick {
                spirit: Some(s.id.clone()),
                ..base()
            })
            .collect()
    } else if chooses_hand(rules, character, quality) {
        let hands = character.off_hands(rules).into_iter();
        hands
            .map(|hand| QualityPick {
                hand: Some(hand),
                ..base()
            })
            .collect()
    } else {
        return None;
    };
    Some(picks)
}

/// A valid new pick: rating 1 and the cheapest options, or the first others not taken.
fn new_pick(rules: &Rules, character: &Character, quality: &Quality) -> Option<QualityPick> {
    let allowed = |o: &&PartOption| character.may_choose(rules, o);
    let first = QualityPick {
        id: quality.id.clone(),
        rating: (!quality.ratings.is_empty()).then_some(1),
        parts: quality
            .karma_parts
            .iter()
            .filter_map(|(part, options)| {
                Some((
                    part.clone(),
                    options
                        .iter()
                        .filter(allowed)
                        .min_by_key(|o| o.karma)?
                        .id
                        .clone(),
                ))
            })
            .collect(),
        ..Default::default()
    };
    let parts = quality.karma_parts.iter();
    let others =
        parts.flat_map(|(part, options)| options.iter().filter(allowed).map(move |o| (part, o)));
    let others = others.map(|(part, option)| {
        let mut pick = first.clone();
        pick.parts.insert(part.clone(), option.id.clone());
        pick
    });
    std::iter::once(first.clone())
        .chain(others)
        // Told apart by the detail alone, which is still to come.
        .find(|p| {
            let by_detail = quality.repeatable == Repeatable::PerDetail;
            by_detail || !clashes(character, None, p, quality.repeatable)
        })
}

/// A quality the character may add.
struct Offered<'a> {
    name: String,
    quality: &'a Quality,
    /// As it is added, but for its typed choice and detail.
    base: QualityPick,
    /// `base` per value of its typed choice; itself without one.
    picks: Vec<QualityPick>,
}

/// The qualities of the kind the character may add here.
fn offered<'a>(
    rules: &'a Rules,
    character: &Character,
    kind: QualityKind,
) -> impl Iterator<Item = Offered<'a>> {
    rules
        .qualities
        .iter()
        .filter(move |q| q.kind == kind && picked_on(rules, q).is_none())
        .filter(|q| !q.creation_only || character.career.is_none())
        // Without a price it can only be granted.
        .filter(|q| q.karma.is_some() || !q.ratings.is_empty() || !q.karma_parts.is_empty())
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .filter_map(|q| Some((q, new_pick(rules, character, q)?)))
        .filter(|(q, base)| character.meets_quality(rules, q, base))
        .map(|(quality, base)| Offered {
            name: display_name(rules, "qualities", &quality.id),
            quality,
            picks: typed_picks(rules, character, quality, &base).unwrap_or(vec![base.clone()]),
            base,
        })
        .filter(|o| !o.picks.is_empty())
}

/// The entries of the kind's picker.
fn offers(rules: &Rules, character: &Character, kind: QualityKind) -> Vec<Offer> {
    // Within the Karma left and, of that, the maximum for positive qualities.
    let playing = character.career.is_some();
    let affordable = (kind == QualityKind::Positive)
        .then(|| match kind_karma(rules, character, kind) {
            Some((spent, max)) => Some((max - spent).min(karma_left(rules, character))),
            None => playing.then(|| karma_left(rules, character)),
        })
        .flatten();
    let offered: Vec<_> = offered(rules, character, kind).collect();
    let masteries = offered.iter().any(|o| o.quality.mastery.is_some());
    let offers = offered.into_iter().map(|offered| {
        let Offered {
            name,
            quality,
            base,
            ..
        } = offered;
        // In play a negative one brings no Karma.
        let gained = playing && kind == QualityKind::Negative;
        let free = gained || character.quality_is_free(rules, &base);
        let karma = if playing {
            character.quality_price(character, rules, None, Some(&base))
        } else {
            character.quality_karma(quality, &base).into()
        };
        let group = match quality.mastery {
            Some(_) => tr!("Mastery"),
            None => tr!("General"),
        };
        Offer {
            note: match quality.karma {
                _ if gained => String::new(),
                _ if free => tr!("free").into(),
                Some(_) => tr!("{karma} Karma", karma),
                None => tr!("from {karma} Karma", karma),
            },
            group: masteries.then(|| group.into()),
            affordable: affordable.map(|left| free || i64::from(karma) <= left),
            ..Offer::new(
                name,
                Pick::Show {
                    select: Rc::new(move |this, _, _| {
                        this.quality_draft = Some(base.clone());
                        this.quality_given = false;
                    }),
                    details: Rc::new(quality_details),
                },
            )
        }
    });
    offers.collect()
}

/// The pick with the `text` typed for it, or what is still missing.
fn finished(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
    pick: &QualityPick,
    text: &str,
) -> Result<QualityPick, String> {
    if let Some(title) =
        choice_title(rules, character, quality).filter(|_| chosen(rules, pick).is_none())
    {
        return Err(not_chosen(title));
    }
    let mut pick = pick.clone();
    if quality.takes_detail(&pick.parts) {
        pick.detail = typed_detail(&pick.detail, text);
    }
    if chooses_dependency(&quality.effects) && pick.detail.is_none() {
        return Err(tr!("Choose what the addiction is to").into());
    }
    if pick.lacks_detail(quality) {
        return Err(not_typed(&detail_title(rules, quality, &pick)));
    }
    if chooses_dependency(&quality.effects) && pick.depends(rules).is_none() {
        return Err(not_chosen(tr!("Dependency")));
    }
    if let Some(problem) = character.choices_problem(rules, &pick, None) {
        return Err(problem);
    }
    if clashes(character, None, &pick, quality.repeatable) {
        return Err(tr!("Already listed").into());
    }
    Ok(pick)
}

/// The selected quality's choices and Karma, and the button that adds it.
fn quality_details(
    this: &Persona,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Option<Details> {
    let rules = this.rules.as_ref().ok()?;
    let character = this.character.as_ref()?;
    let draft = this.quality_draft.as_ref()?;
    let quality = rules.qualities.iter().find(|q| q.id == draft.id)?;
    let finished = finished(rules, character, quality, draft, &text.read(cx).value());
    let title = display_name(rules, "qualities", &quality.id);
    let mut body = div().v_flex().child(div().font_semibold().child(title));
    for (label, control) in choices(rules, character, quality, draft, None, cx) {
        body = body.child(line(label, control, false, cx));
    }
    if chooses_dependency(&quality.effects) {
        let typed = draft.detail.is_none();
        body = body.children(typed.then(|| text_line(tr!("Or something else").into(), text, cx)));
    } else if quality.takes_detail(&draft.parts) {
        let title = detail_title(rules, quality, draft);
        let options = quality_options(rules, character, draft);
        let chosen = draft.detail.as_ref();
        let lines = draft_detail(title, chosen, options, text, cx, |this, d| {
            if let Some(draft) = &mut this.quality_draft {
                draft.detail = d;
            }
        });
        body = body.children(lines);
    }
    let habit = character.addiction(rules, draft);
    let about = habit.as_ref().and_then(habit_text);
    body = body.children(about.map(|text| muted(text, cx).py_1()));
    let does = quality_texts(rules, draft);
    let does = (!does.is_empty()).then(|| notes_block(tr!("What it does"), &does, cx).pt_2());
    body = body.children(does);
    if notes(rules, "qualities", &quality.id).is_empty() {
        let id = &quality.id;
        body = body.children(notes_or_flag(
            rules,
            "qualities",
            id,
            quality.unmodelled,
            cx,
        ));
    }
    let mut after = character.clone();
    after
        .qualities
        .push(finished.as_ref().unwrap_or(draft).clone());
    let added = after.qualities.last()?;
    let playing = character.career.is_some();
    let positive = quality.kind == QualityKind::Positive;
    let given = playing && positive && this.quality_given;
    let left_after = if playing {
        let price = match positive {
            true if given => 0,
            true => after.quality_price(character, rules, None, Some(added)),
            false => after.quality_price(&after, rules, Some(added), None),
        };
        if positive {
            let id = "quality-given".to_string();
            let by = toggle(id, given, cx, |this, _, cx, on| {
                this.quality_given = on;
                cx.notify();
            });
            body = body.child(div().py_1().child(by.label(tr!("Given by the gamemaster"))));
        }
        let label = if positive {
            tr!("Karma")
        } else {
            tr!("Karma to buy it off")
        };
        body = body.child(line(label.into(), price.to_string(), false, cx));
        if positive {
            let left = karma_left(rules, character) - i64::from(price);
            let label = tr!("Karma left after").into();
            body = body.child(line(label, left.to_string(), left < 0, cx));
        }
        ""
    } else {
        let (label, left_after) = if positive {
            (tr!("Karma"), tr!("Positive Karma left after"))
        } else {
            (tr!("Karma gained"), tr!("Negative Karma left after"))
        };
        let karma = karma_text(rules, &after, quality, added);
        body = body.child(line(label.into(), karma, false, cx));
        left_after
    };
    if let Some((spent, max)) = kind_karma(rules, &after, quality.kind) {
        let left = max - spent;
        body = body.child(line(left_after.into(), left.to_string(), left < 0, cx));
    }
    let source = source_text(rules, "qualities", &quality.id);
    let body = body.children(source.map(|(label, s)| line(label.into(), s, false, cx)));
    let repeatable = quality.repeatable;
    let action = finished.map(|pick| -> MenuAction {
        let add = move |r: &Rules, c: &mut Character| add(r, c, pick.clone(), repeatable);
        if given {
            settled_action(move |r, c| c.change_in_play(r, InPlay::Given, |c| add(r, c)))
        } else {
            rules_action(add)
        }
    });
    Some(Details {
        body: body.into_any_element(),
        button: tr!("Add"),
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::character::{KnowledgePick, Picked};

    fn offer(rules: &Rules, c: &Character, id: &str) -> Option<QualityPick> {
        picks(rules, c, id).into_iter().next()
    }

    fn picks(rules: &Rules, c: &Character, id: &str) -> Vec<QualityPick> {
        [QualityKind::Positive, QualityKind::Negative]
            .into_iter()
            .flat_map(|kind| offered(rules, c, kind))
            .find_map(|o| (o.quality.id == id).then_some(o.picks))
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
            id: MENTOR_SPIRIT.into(),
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
                        pick.dependency = chooses_dependency(&quality.effects)
                            .then_some(Dependency::Psychological);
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
                        problems
                            .retain(|p| !(p.starts_with("gear") && p.ends_with("needs a detail")));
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
            picks.iter().any(|p| {
                [&p.group, &p.matrix_action, &p.spirit].contains(&&Some(value.to_string()))
            })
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
            MENTOR_SPIRIT,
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
        let quality = qualities.find(|q| q.id == "quality/addiction").unwrap();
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
            let quality = rules.qualities.iter().find(|q| q.id == id).unwrap();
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
        let quality = rules.qualities.iter().find(|q| q.id == focus).unwrap();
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
        let quality = rules.qualities.iter().find(|q| q.id == honor).unwrap();
        let mut creed = new_pick(&rules, &c, quality).unwrap();
        creed.parts = BTreeMap::from([("code".into(), "assassins-creed".into())]);
        let creed = finished(&rules, &c, quality, &creed, "").unwrap();
        assert_eq!(creed.detail, None);
        // Not kept for a quality that names nothing.
        assert_eq!(finish(&c, "quality/catlike", "x").unwrap().detail, None);
        // Never begins with an option of a book that is not allowed.
        let quality = rules.qualities.iter_mut().find(|q| q.id == honor).unwrap();
        quality.karma_parts.get_mut("code").unwrap()[0].book = Some("book/rf".into());
        let quality = rules.qualities.iter().find(|q| q.id == honor).unwrap();
        let code = |c: &Character| new_pick(&rules, c, quality).unwrap().parts["code"].clone();
        assert_ne!(code(&c), "protected-group");
        c.rules.books.push("book/rf".into());
        assert_eq!(code(&c), "protected-group");
    }
}
