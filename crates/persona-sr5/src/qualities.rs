use super::*;

pub(super) const LIMITS: [Limit; 3] = [Limit::Physical, Limit::Mental, Limit::Social];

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
    let mut section = div().v_flex().gap_1().child(heading(title, cx));
    for (name, karma, origin) in automatic(rules, character, kind) {
        section = section.child(name_and_karma(name, karma).child(note(origin, cx)));
    }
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
            0 => "free".into(),
            karma => karma.to_string(),
        };
        let name = display_name(rules, "magic-types", &magic.kind);
        rows.push((name, karma, "Magic type, set on the Overview".into()));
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
            let from = match g.by {
                None => display_name(rules, "metatypes", &character.metatype),
                Some(pick) => match &pick.mentor {
                    Some(mentor) => display_name(rules, "mentor-spirits", mentor),
                    None => display_name(rules, "qualities", &pick.id),
                },
            };
            let mut origin = format!("From {from}");
            for (part, option) in g.parts {
                origin += &format!(", {part}: {option}");
            }
            (
                display_name(rules, "qualities", g.id),
                "free".into(),
                origin,
            )
        })
        .collect();
    granted.sort();
    rows.extend(granted);
    rows
}

fn name_and_karma(name: String, karma: String) -> Div {
    div()
        .h_flex()
        .gap_2()
        .child(cell(300.0).child(name))
        .child(cell(50.0).child(karma))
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
    let mut row = name_and_karma(display_name(rules, "qualities", &pick.id), karma);
    if let Some(quality) = quality {
        row = match picked_on(rules, quality) {
            Some(place) => row.child(note(place.into(), cx)),
            None => row.children(choices(rules, character, i, quality, cx)),
        };
    }
    row.child(remove_button(
        format!("quality-{i}-remove"),
        cx,
        move |this, window, cx| rules_action(move |r, c| remove(r, c, i))(this, window, cx),
    ))
}

/// The pick's rating, karma parts, typed choice and detail.
fn choices(
    rules: &Rules,
    character: &Character,
    i: usize,
    quality: &Quality,
    cx: &mut Context<Persona>,
) -> Vec<AnyElement> {
    let pick = &character.qualities[i];
    let repeatable = quality.repeatable;
    let mut choices = Vec::new();
    let max = u8::try_from(quality.ratings.len()).unwrap_or(u8::MAX);
    if chooses_limit(&quality.effects) {
        // The levels per limit make up the rating, 1 at least.
        let total = limit_levels(pick);
        for limit in LIMITS {
            let level = pick.limits.get(&limit).copied().unwrap_or(0);
            let others = total - level;
            let levels = stepper(
                format!("quality-{i}-{limit:?}"),
                level,
                u8::from(others == 0)..=max.saturating_sub(others),
                cx,
                move |_, c, level| {
                    edit_at(c, i, repeatable, |p| {
                        set_or_remove(&mut p.limits, limit, level);
                        p.rating = Some(limit_levels(p));
                    })
                },
            );
            choices.push(
                div()
                    .h_flex()
                    .gap_1()
                    .child(format!("{limit:?}"))
                    .child(levels)
                    .into_any_element(),
            );
        }
    } else if max > 0 {
        let rating = stepper(
            format!("quality-{i}-rating"),
            pick.rating.unwrap_or(0),
            1..=max,
            cx,
            move |_, c, rating| edit_at(c, i, repeatable, |p| p.rating = Some(rating)),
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
    if !chooses_limit(&quality.effects)
        && let Some(picks) = typed_picks(rules, character, quality, pick)
    {
        let options = picks
            .into_iter()
            .map(|p| (chosen(rules, &p).unwrap_or_default(), p))
            .collect();
        choices.push(select(
            format!("quality-{i}-choice"),
            chosen(rules, pick).unwrap_or("None".into()),
            options,
            cx,
            move |_, c, option| edit_at(c, i, repeatable, |p| *p = option),
        ));
    }
    // The detail of a chosen skill is the exotic skill's name.
    if !chooses_skill(&quality.effects) {
        let none: MenuAction = Rc::new(move |this, _, cx| {
            this.edit(cx, |c| edit_at(c, i, repeatable, |p| p.detail = None))
        });
        let custom = ask_action(
            format!("Detail of {}", display_name(rules, "qualities", &pick.id)),
            move |_, c, text| edit_at(c, i, repeatable, |p| p.detail = Some(text)),
        );
        choices.push(menu(
            format!("quality-{i}-detail"),
            pick.detail.clone().unwrap_or("Detail".into()),
            vec![("None".into(), none), ("Custom…".into(), custom)],
            cx,
        ));
    }
    choices
}

/// The pick's levels over all limits; a file may hold more than a `u8` adds up to.
fn limit_levels(pick: &QualityPick) -> u8 {
    pick.limits
        .values()
        .fold(0, |sum, n| sum.saturating_add(*n))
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

/// The pick's typed choice, by name; of several limits the first.
fn chosen(rules: &Rules, pick: &QualityPick) -> Option<String> {
    let name = |category: &str, id: &Option<String>| {
        let id = id.as_ref()?;
        Some(display_name(rules, category, id))
    };
    let skill = pick.skill.as_ref();
    pick.attribute
        .map(|a| format!("{a:?}"))
        .or_else(|| pick.limits.keys().next().map(|l| format!("{l:?}")))
        .or_else(|| skill.map(|id| skill_label(rules, id, &pick.detail)))
        .or_else(|| pick.knowledge.clone())
        .or_else(|| name("skill-groups", &pick.group))
        .or_else(|| name("matrix-actions", &pick.matrix_action))
        .or_else(|| name("spirits", &pick.spirit))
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
        let known = known.filter(|k| !k.native && !k.name.trim().is_empty());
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
    } else {
        return None;
    };
    Some(picks)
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

/// The qualities of the kind the character may add here, by name, each with a pick
/// per value of its typed choice.
fn offered<'a>(
    rules: &'a Rules,
    character: &Character,
    kind: QualityKind,
) -> Vec<(String, &'a Quality, Vec<QualityPick>)> {
    let mut offered: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| q.kind == kind && picked_on(rules, q).is_none())
        // Without a price it can only be granted.
        .filter(|q| q.karma.is_some() || !q.ratings.is_empty() || !q.karma_parts.is_empty())
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .filter_map(|q| Some((q, new_pick(character, q)?)))
        .filter(|(q, pick)| character.meets_quality(rules, q, pick))
        .map(|(q, pick)| {
            let picks = typed_picks(rules, character, q, &pick).unwrap_or(vec![pick]);
            (display_name(rules, "qualities", &q.id), q, picks)
        })
        .filter(|(.., picks)| !picks.is_empty())
        .collect();
    offered.sort_by_key(|(name, ..)| name.to_lowercase());
    offered
}

/// The "Add" menu, typed choices and mastery qualities in submenus.
fn offers(rules: &Rules, character: &Character, kind: QualityKind) -> Vec<Node> {
    let (mut nodes, mut masteries) = (Vec::new(), Vec::new());
    for (name, quality, picks) in offered(rules, character, kind) {
        let fixed = quality.karma.is_some();
        let from = if fixed { "" } else { "from " };
        let karma = character.quality_karma(quality, &picks[0]);
        let label = format!("{name} ({from}{karma} Karma)");
        let repeatable = quality.repeatable;
        let action = |pick: &QualityPick| -> MenuAction {
            let pick = pick.clone();
            if asks_detail(quality) {
                ask_action(name.clone(), move |_, c, text| {
                    let detail = Some(text);
                    add(
                        c,
                        QualityPick {
                            detail,
                            ..pick.clone()
                        },
                        repeatable,
                    )
                })
            } else {
                Rc::new(move |this, _, cx| this.edit(cx, |c| add(c, pick.clone(), repeatable)))
            }
        };
        let choices: Vec<_> = picks
            .iter()
            .filter_map(|p| Some(Node::Item(chosen(rules, p)?, action(p))))
            .collect();
        let node = if choices.is_empty() {
            Node::Item(label, action(&picks[0]))
        } else {
            Node::Sub(label, choices)
        };
        let list = match quality.mastery {
            Some(_) => &mut masteries,
            None => &mut nodes,
        };
        list.push(node);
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
        picks(rules, c, id).into_iter().next()
    }

    fn picks(rules: &Rules, c: &Character, id: &str) -> Vec<QualityPick> {
        [QualityKind::Positive, QualityKind::Negative]
            .into_iter()
            .flat_map(|kind| offered(rules, c, kind))
            .find_map(|(_, q, picks)| (q.id == id).then_some(picks))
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
        c.metatype = "elf".into();
        set_magic_type(&rules, &mut c, Some("magician".into()));
        assert_eq!(
            names(&c, QualityKind::Positive),
            [
                "Magician; Magic type, set on the Overview",
                "Low-Light Vision; From Elf"
            ]
        );
        assert!(names(&c, QualityKind::Negative).is_empty());
        c.qualities.push(QualityPick {
            id: MENTOR_SPIRIT.into(),
            mentor: Some("eagle".into()),
            ..Default::default()
        });
        assert_eq!(
            names(&c, QualityKind::Negative),
            ["Allergy; From Eagle, prevalence: common, severity: mild"]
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
        set_magic_type(&rules, &mut mage, Some("magician".into()));
        for c in [human, mage] {
            let before = c.check(&rules);
            for kind in [QualityKind::Positive, QualityKind::Negative] {
                let offered = offered(&rules, &c, kind);
                assert!(!offered.is_empty());
                for (_, quality, picks) in offered {
                    for pick in picks {
                        let mut c = c.clone();
                        add(&mut c, pick, quality.repeatable);
                        assert_eq!(c.check(&rules), before);
                    }
                }
            }
        }
    }

    /// An exotic skill and a knowledge skill to choose, both rated 4.
    fn rate_skills(c: &mut Character) {
        c.skills.push(SkillPick {
            id: "exotic-melee-weapon".into(),
            detail: Some("Monofilament whip".into()),
            rating: 4,
            ..Default::default()
        });
        c.knowledge.push(KnowledgePick {
            name: "Law".into(),
            kind: KnowledgeKind::Academic,
            rating: Some(4),
            points: 0,
            native: false,
        });
    }

    #[test]
    fn typed_choices() {
        let (rules, mut c) = rules_and_human();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        let count = |c: &Character, id: &str| picks(&rules, c, id).len();
        // The eight attributes of a mundane; no skill is rated 4 yet.
        assert_eq!(count(&c, "exceptional-attribute"), 8);
        assert_eq!(count(&c, "loss-of-confidence"), 0);
        rate_skills(&mut c);
        let names: Vec<_> = picks(&rules, &c, "loss-of-confidence")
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
        assert!(has(&c, "incompetent", "firearms"));
        assert!(!has(&c, "incompetent", "sorcery"));
        assert!(has(&c, "codeslinger", "hide"));
        assert!(!has(&c, "codeslinger", "grid-hop"));
        // Spirit Bane leaves out the type of Spirit Affinity.
        set_magic_type(&rules, &mut c, Some("magician".into()));
        assert!(has(&c, "spirit-bane", "air"));
        let affinity = offer(&rules, &c, "spirit-affinity").unwrap();
        assert_eq!(affinity.spirit.as_deref(), Some("air"));
        add(&mut c, affinity, false);
        assert!(!has(&c, "spirit-bane", "air"));
        // Another choice replaces the exotic skill with its detail.
        let exotic = offer(&rules, &c, "loss-of-confidence").unwrap();
        let quality = rules.qualities.iter().find(|q| q.id == exotic.id).unwrap();
        let options = typed_picks(&rules, &c, quality, &exotic).unwrap();
        let law = options.last().unwrap();
        assert_eq!((&law.skill, &law.detail), (&None, &None));
        assert_eq!(law.knowledge.as_deref(), Some("Law"));
        // Indomitable starts with one level.
        let limits: Vec<_> = picks(&rules, &c, "indomitable");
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
