use super::*;

/// The "Magic type" menu; "None" removes the magic.
pub(super) fn magic_type_menu(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let name = |id: &str| display_name(rules, "magic-types", id);
    let types = std::iter::once(("None".to_string(), None))
        .chain(
            rules
                .magic_types
                .iter()
                .filter(|t| allowed(rules, character, "magic-types", &t.id))
                .map(|t| (name(&t.id), Some(t.id.clone()))),
        )
        .map(|(label, id)| {
            let action = rules_action(move |r, c| set_magic_type(r, c, id.clone()));
            (label, action)
        })
        .collect();
    let label = character
        .magic
        .as_ref()
        .map_or("None".to_string(), |m| name(&m.kind));
    menu("magic-type", label, types, cx)
}

/// Aspect and what the magic priority gives for free.
pub(super) fn magic(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let Some(magic) = character.magic.as_ref() else {
        return div();
    };
    let mut list = DescriptionList::new().columns(1);
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    if let Some(kind) = kind.filter(|k| !k.aspects.is_empty()) {
        let aspects = kind
            .aspects
            .iter()
            .map(|a| {
                let aspect = a.clone();
                let action = rules_action(move |r, c| {
                    refit(r, c, |c| {
                        if let Some(m) = &mut c.magic {
                            m.aspect = Some(aspect.clone());
                        }
                    })
                });
                (name("skill-groups", a), action)
            })
            .collect();
        let label = magic
            .aspect
            .as_ref()
            .map_or("None".to_string(), |a| name("skill-groups", a));
        list = list.item("Aspect", menu("aspect", label, aspects, cx), 1);
    }
    // Listed while set on another type too, so the report's warning can be cleared.
    if character.may_follow_tradition(rules) || magic.tradition.is_some() {
        let traditions = rules
            .traditions
            .iter()
            .filter(|t| allowed(rules, character, "traditions", &t.id))
            .map(|t| (name("traditions", &t.id), Some(t.id.clone())));
        let items = std::iter::once(("None".to_string(), None))
            .chain(traditions)
            .map(|(label, id)| {
                let action = rules_action(move |r, c| set_tradition(r, c, id.clone()));
                (label, action)
            })
            .collect();
        let current = magic.tradition.as_deref();
        let label = current.map_or("None".to_string(), |id| name("traditions", id));
        list = list.item("Tradition", menu("tradition", label, items, cx), 1);
    }
    list = way(rules, character, list, cx);
    list = mentor(rules, character, list, cx);
    // Listed while set on another type too, so the report's error can be cleared.
    if magic.kind == MYSTIC_ADEPT || magic.power_points.is_some() {
        let max = character.natural(Attribute::Magic);
        let points = stepper(
            "power-points".into(),
            magic.power_points.unwrap_or(0),
            0..=max,
            cx,
            |c, v| {
                if let Some(m) = &mut c.magic {
                    m.power_points = (v > 0).then_some(v);
                }
            },
        );
        list = list.item("Power Points bought", points.into_any_element(), 1);
    }
    // Ruling (user): each list needs the skill that uses it; learned ones stay
    // listed after a type change so they can be removed.
    let available = |skill: &str| character.skill_id_available(rules, skill);
    let lists = [
        (
            ("Spells", "Add spell"),
            "spellcasting",
            &magic.spells,
            SPELLS,
        ),
        (
            ("Preparations", "Add preparation"),
            "alchemy",
            &magic.preparations,
            PREPARATIONS,
        ),
    ]
    .map(|(titles, skill, learned, list)| (titles, available(skill), learned, list));
    let rituals = available("ritual-spellcasting");
    let learned = character.formulae();
    if learned > 0 || rituals || lists.iter().any(|l| l.1) {
        let (free, max) = character.formula_limits(rules);
        list = list.item(
            "Spells, rituals, preparations",
            format!("learned {learned}, free {free}, at most {max}"),
            1,
        );
    }
    // Only mastery qualities use the Karma; listed while set, so the report's error
    // or warning can be cleared.
    let mastery = character.qualities.iter().any(|q| is_mastery(rules, q));
    let spells = character.magic_option(rules).map_or(0, |o| o.spells);
    if magic.swapped_spells > 0 || spells > 0 && mastery {
        let max = u8::try_from(spells).unwrap_or(u8::MAX);
        let swapped = stepper(
            "swapped-spells".into(),
            magic.swapped_spells,
            0..=max,
            cx,
            |c, v| {
                if let Some(m) = &mut c.magic {
                    m.swapped_spells = v;
                }
            },
        );
        let label = "Free spells swapped for mastery Karma";
        list = list.item(label, swapped.into_any_element(), 1);
    }
    if let Some(aspect) = &magic.aspect {
        let free = character.free_group_rating(rules, aspect);
        if free > 0 {
            let group = format!("{} {free}", name("skill-groups", aspect));
            list = list.item("Free skill group", group, 1);
        }
    }
    let mut page = div().v_flex().gap_4().child(list);
    page = page.children(free_skills(rules, character, Attribute::Magic, cx));
    for (titles, available, learned, list) in lists {
        if available || !learned.is_empty() {
            page = page.child(formulae(
                rules, character, titles, available, learned, list, cx,
            ));
        }
    }
    if rituals || !magic.rituals.is_empty() {
        page = page.child(ritual_list(rules, character, rituals, &magic.rituals, cx));
    }
    if matches!(magic.kind.as_str(), ADEPT | MYSTIC_ADEPT) || !magic.powers.is_empty() {
        page = page.child(power_list(rules, character, &magic.powers, cx));
    }
    page
}

/// Way select, listed while an allowed book offers the character one.
fn way(
    rules: &Rules,
    character: &Character,
    list: DescriptionList,
    cx: &mut Context<Persona>,
) -> DescriptionList {
    let name = |id: &str| display_name(rules, "qualities", id);
    let mut ways: Vec<(String, MenuAction)> = rules
        .qualities
        .iter()
        .filter(|q| q.way.is_some())
        .filter(|q| character.meets_requires(rules, q.requires.as_ref()))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .map(|q| {
            let id = q.id.clone();
            (
                name(&id),
                rules_action(move |r, c| set_way(r, c, Some(&id))),
            )
        })
        .collect();
    let current = character.qualities.iter().find(|q| is_way(rules, q));
    // Listed while set on another type too, so the report's error can be cleared.
    if ways.is_empty() && current.is_none() {
        return list;
    }
    ways.insert(0, ("None".into(), rules_action(|r, c| set_way(r, c, None))));
    let label = current.map_or("None".to_string(), |q| name(&q.id));
    list.item("Way", menu("way", label, ways, cx), 1)
}

/// Replaces the Way; the old one's discounts go with it, and a Way that brings a
/// mentor takes the place of the Mentor Spirit quality.
fn set_way(rules: &Rules, c: &mut Character, id: Option<&str>) {
    if id.is_some_and(|id| c.qualities.iter().any(|q| q.id == id)) {
        return;
    }
    edit_mentor(c, |c| {
        c.qualities.retain(|q| !is_way(rules, q));
        if let Some(id) = id {
            let way = QualityPick {
                id: id.into(),
                ..Default::default()
            };
            if mentor_kind(rules, &way).is_some() {
                c.qualities.retain(|q| q.id != MENTOR_SPIRIT);
            }
            c.qualities.push(way);
        }
    });
    for pick in c.magic.iter_mut().flat_map(|m| &mut m.powers) {
        pick.way = false;
    }
}

/// A new tradition drops the free power picks only the old one granted.
fn set_tradition(rules: &Rules, c: &mut Character, id: Option<String>) {
    if let Some(m) = &mut c.magic {
        m.tradition = id;
    }
    let lost: Vec<PowerPick> = c.mentor_powers(rules).0.into_iter().cloned().collect();
    if let Some(m) = &mut c.magic {
        m.powers.retain(|p| !lost.contains(p));
    }
}

/// Which mentors the quality brings, if any.
fn mentor_kind(rules: &Rules, pick: &QualityPick) -> Option<MentorKind> {
    rules.qualities.iter().find(|q| q.id == pick.id)?.mentor
}

/// Mentor select (the Mentor Spirit quality's or the Way's), a mystic adept's
/// advantage side, and the mentor's skill choice; each change drops the free
/// power picks of the old advantage.
fn mentor(
    rules: &Rules,
    character: &Character,
    mut list: DescriptionList,
    cx: &mut Context<Persona>,
) -> DescriptionList {
    let pick = character
        .qualities
        .iter()
        .find(|q| mentor_kind(rules, q).is_some());
    if pick.is_none() && character.magic_attribute(rules) != Some(Attribute::Magic) {
        return list;
    }
    let animals = pick.and_then(|p| mentor_kind(rules, p)) == Some(MentorKind::Animal);
    let ids = rules
        .mentor_spirits
        .iter()
        .filter(|m| m.animal || !animals)
        .filter(|m| allowed(rules, character, "mentor-spirits", &m.id))
        .filter(|m| character.meets_requires(rules, m.requires.as_ref()))
        .map(|m| &*m.id);
    let current = pick.and_then(|p| p.mentor.as_deref());
    let quality = pick.map_or(MENTOR_SPIRIT, |p| &p.id).to_owned();
    let id = quality.clone();
    let select_mentor = none_select(
        "mentor",
        |id| display_name(rules, "mentor-spirits", id),
        ids,
        current,
        cx,
        move |c, mentor| edit_mentor(c, |c| set_mentor(c, &id, mentor)),
    );
    list = list.item("Mentor spirit", select_mentor, 1);
    let Some(pick) = pick else {
        return list;
    };
    let mystic = character
        .magic
        .as_ref()
        .is_some_and(|m| m.kind == MYSTIC_ADEPT);
    if mystic && !is_way(rules, pick) || pick.side.is_some() {
        let side_name = |s: Option<MentorSide>| match s {
            None => "None",
            Some(MentorSide::Magician) => "Magician",
            Some(MentorSide::Adept) => "Adept",
        };
        let options = [None, Some(MentorSide::Magician), Some(MentorSide::Adept)]
            .map(|s| (side_name(s).to_string(), s))
            .into();
        let id = quality.clone();
        let side = select(
            "mentor-side",
            side_name(pick.side).into(),
            options,
            cx,
            move |c, s| {
                edit_mentor(c, |c| {
                    if let Some(q) = c.qualities.iter_mut().find(|q| q.id == id) {
                        q.side = s;
                        q.advantage = None;
                    }
                })
            },
        );
        list = list.item("Mentor advantage", side, 1);
    }
    let mentor = character.mentor(rules, pick);
    let magician = character
        .mentor_sides(rules, pick)
        .contains(&MentorSide::Magician);
    let alternatives = mentor.filter(|m| magician && !m.magician_choice.is_empty());
    if alternatives.is_some() || pick.advantage.is_some() {
        let text = pick
            .mentor
            .as_ref()
            .and_then(|id| rules.text("en", "mentor-spirits", id));
        let name = |id: &str| {
            let name = text.and_then(|t| t.choices.get(id));
            name.map_or(id, |n| n).to_owned()
        };
        let ids = alternatives
            .iter()
            .flat_map(|m| m.magician_choice.keys())
            .map(String::as_str);
        let id = quality.clone();
        let advantage = none_select(
            "mentor-magician-advantage",
            name,
            ids,
            pick.advantage.as_deref(),
            cx,
            move |c, advantage| {
                if let Some(q) = c.qualities.iter_mut().find(|q| q.id == id) {
                    q.advantage = advantage;
                }
            },
        );
        list = list.item("Magician advantage", advantage, 1);
    }
    if mentor.is_some_and(|m| !m.skill_choice.is_empty()) || pick.skill.is_some() {
        // shortcut: no exotic skill is offered yet, so none needs a detail.
        let offered = rules
            .skills
            .iter()
            .filter(|s| !s.specific && mentor.is_some_and(|m| mentor_offers_skill(m, s)))
            .filter(|s| allowed(rules, character, "skills", &s.id))
            .map(|s| &*s.id);
        let current = pick.skill.as_deref();
        let skill = none_select(
            "mentor-skill",
            |id| display_name(rules, "skills", id),
            offered,
            current,
            cx,
            move |c, id| {
                if let Some(q) = c.qualities.iter_mut().find(|q| q.id == quality) {
                    q.skill = id;
                }
            },
        );
        list = list.item("Mentor skill", skill, 1);
    }
    list
}

/// Gives the quality this mentor; without one the Mentor Spirit quality goes, a
/// Way stays and the report asks for its mentor.
fn set_mentor(c: &mut Character, quality: &str, mentor: Option<String>) {
    let i = c.qualities.iter().position(|q| q.id == quality);
    let old = i.map(|i| &c.qualities[i]);
    if mentor.is_some() && old.is_some_and(|q| q.mentor == mentor) {
        return;
    }
    let new = QualityPick {
        id: quality.into(),
        side: old.and_then(|q| q.side),
        mentor,
        ..Default::default()
    };
    match i {
        Some(i) if new.mentor.is_none() && quality == MENTOR_SPIRIT => {
            c.qualities.remove(i);
        }
        Some(i) => c.qualities[i] = new,
        None if new.mentor.is_some() => c.qualities.push(new),
        None => {}
    }
}

/// Applies a change to the mentor; a new mentor or side drops the free mentor
/// power picks.
fn edit_mentor(c: &mut Character, change: impl FnOnce(&mut Character)) {
    let advantages = |c: &Character| -> Vec<_> {
        c.qualities
            .iter()
            .filter(|q| q.mentor.is_some())
            .map(|q| (q.mentor.clone(), q.side))
            .collect()
    };
    let before = advantages(c);
    change(c);
    if advantages(c) != before
        && let Some(m) = &mut c.magic
    {
        m.powers.retain(|p| !p.mentor);
    }
}

/// Adept powers with level steppers, Remove, and an "Add power" menu that hides
/// choices already taken.
fn power_list(
    rules: &Rules,
    character: &Character,
    picks: &[PowerPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let (spent, available) = character.power_points(rules);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(format!(
            "Adept powers (Power Points: spent {spent} of {available})"
        )));
    let discounts = picks.iter().filter(|p| p.way).count();
    let max_discounts = character.way_discount_max();
    for (i, pick) in picks.iter().enumerate() {
        let choice = pick
            .attribute
            .map(|a| format!("{a:?}"))
            .or(pick
                .skill
                .as_deref()
                .map(|s| skill_label(rules, s, &pick.detail)))
            .or(pick.limit.map(|l| format!("{l:?}")))
            .or(pick.element.as_deref().map(|e| name("elements", e)))
            .or(pick.detail.clone());
        // Book names like "Improved Ability (Skill)" name the choice; the pick fills it in.
        let power = name("adept-powers", &pick.id);
        let label = match choice {
            Some(c) => {
                let base = power.strip_suffix(')').and_then(|p| p.rsplit_once(" ("));
                format!("{} ({c})", base.map_or(power.as_str(), |(b, _)| b))
            }
            None => power,
        };
        let mut level = cell(100.0);
        match pick.level {
            // Free levels are fixed by their source; bought ones stack on a separate pick.
            _ if pick.mentor => {
                level = level.child(match pick.level {
                    Some(n) => format!("{n} free"),
                    None => "free".into(),
                })
            }
            Some(value) => {
                let max = character.power_level_max(rules, pick);
                level = level.child(stepper(
                    format!("power-{i}-level"),
                    value,
                    1..=max,
                    cx,
                    move |c, v| {
                        if let Some(p) = c.magic.as_mut().and_then(|m| m.powers.get_mut(i)) {
                            p.level = Some(v);
                        }
                    },
                ));
            }
            None => {}
        }
        let mut discount = cell(220.0);
        // Listed while set without a Way too, so the check's error can be cleared.
        if pick.way || character.way_discount_problem(rules, pick).is_none() {
            let toggle = checkbox(format!("power-{i}-way"), pick.way, cx, move |c, on| {
                if let Some(p) = c.magic.as_mut().and_then(|m| m.powers.get_mut(i)) {
                    p.way = on;
                }
            });
            discount = discount.child(
                toggle
                    .label(format!("Way discount ({discounts} of {max_discounts})"))
                    .disabled(!pick.way && discounts >= max_discounts),
            );
        }
        section = section.child(
            div()
                .h_flex()
                .child(cell(300.0).child(label))
                .child(level)
                .child(discount)
                .child(remove_magic(format!("power-{i}"), cx, move |m| {
                    m.powers.remove(i);
                })),
        );
    }
    let open = |pick: &PowerPick, power: &AdeptPower| {
        !picks
            .iter()
            .any(|p| p.clashes(pick, power.per_level.is_some()))
    };
    let powers = rules
        .adept_powers
        .iter()
        .filter(|power| character.meets_requires(rules, power.requires.as_ref()))
        .filter_map(|power| {
            let base = PowerPick {
                id: power.id.clone(),
                level: power.cost.is_none().then_some(1),
                ..Default::default()
            };
            power_node(rules, character, power, base, |p| open(p, power))
        })
        .collect();
    let mut menus =
        div()
            .h_flex()
            .gap_2()
            .child(tree_menu("power-add", "Add power".into(), powers, cx));
    let free = character.mentor_powers(rules).1;
    let mut ids: Vec<&String> = free.iter().flat_map(|f| f.powers).collect();
    ids.sort();
    ids.dedup();
    let free_powers: Vec<Node> = ids
        .into_iter()
        .filter_map(|id| rules.adept_powers.iter().find(|p| p.id == *id))
        .flat_map(|power| {
            let mut levels: Vec<Option<u8>> = free
                .iter()
                .filter(|f| f.powers.contains(&power.id))
                .flat_map(|f| f.levels(power))
                .collect();
            levels.sort();
            levels.dedup();
            levels.into_iter().map(move |level| (power, level))
        })
        .filter_map(|(power, level)| {
            let base = PowerPick {
                id: power.id.clone(),
                level,
                mentor: true,
                ..Default::default()
            };
            power_node(rules, character, power, base, |p| {
                open(p, power) && free.iter().any(|f| f.grants(rules, p))
            })
        })
        .collect();
    if !free_powers.is_empty() {
        menus = menus.child(tree_menu(
            "mentor-power-add",
            "Add free power".into(),
            free_powers,
            cx,
        ));
    }
    section.child(menus)
}

/// A power's menu node: an item, a submenu of its choices that `keep` lets
/// through, or a text prompt for a free-text detail.
fn power_node(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    base: PowerPick,
    keep: impl Fn(&PowerPick) -> bool,
) -> Option<Node> {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let per_level = power.per_level.is_some();
    let add = |pick: PowerPick| -> MenuAction {
        Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| add_power(c, pick, per_level))
        })
    };
    if !allowed(rules, character, "adept-powers", &power.id) {
        return None;
    }
    let mut label = name("adept-powers", &power.id);
    if let (true, Some(level)) = (base.mentor, base.level) {
        label = format!("{label} {level}");
    }
    let item = |label: String, pick: PowerPick| keep(&pick).then(|| Node::Item(label, add(pick)));
    let choices: Vec<(String, PowerPick)> = match power.choice {
        None => return item(label, base),
        Some(PowerChoice::Attribute) => {
            enum_choices(AttributeKind::Physical.attributes(), |a| PowerPick {
                attribute: Some(a),
                ..base.clone()
            })
        }
        Some(PowerChoice::Limit) => {
            enum_choices(&[Limit::Physical, Limit::Mental, Limit::Social], |l| {
                PowerPick {
                    limit: Some(l),
                    ..base.clone()
                }
            })
        }
        Some(PowerChoice::Element) => rules
            .elements
            .iter()
            .filter(|e| power.allows_element(e) && allowed(rules, character, "elements", &e.id))
            .map(|e| {
                let pick = PowerPick {
                    element: Some(e.id.clone()),
                    ..base.clone()
                };
                (name("elements", &e.id), pick)
            })
            .collect(),
        // Ruling (user): an exotic skill is chosen from the character's
        // picks of it, so its detail matches exactly.
        Some(PowerChoice::Skill) => rules
            .skills
            .iter()
            .filter(|s| power_allows_skill(power, s) && allowed(rules, character, "skills", &s.id))
            .flat_map(|s| {
                let details: Vec<_> = if s.specific {
                    character
                        .skills
                        .iter()
                        .filter(|p| p.id == s.id && p.detail.is_some())
                        .map(|p| p.detail.clone())
                        .collect()
                } else {
                    vec![None]
                };
                details.into_iter().map(|detail| {
                    let label = skill_label(rules, &s.id, &detail);
                    let pick = PowerPick {
                        skill: Some(s.id.clone()),
                        detail,
                        ..base.clone()
                    };
                    (label, pick)
                })
            })
            .collect(),
        Some(PowerChoice::Detail) => {
            let title = format!("Add {label}");
            let ask: MenuAction = Rc::new(move |_, window, cx| {
                let base = base.clone();
                ask_text(title.clone(), window, cx, move |c, detail| {
                    let pick = PowerPick {
                        detail: Some(detail),
                        ..base.clone()
                    };
                    add_power(c, pick, per_level)
                })
            });
            return Some(Node::Item(format!("{label}..."), ask));
        }
    };
    let items: Vec<Node> = choices
        .into_iter()
        .filter_map(|(l, p)| item(l, p))
        .collect();
    (!items.is_empty()).then(|| Node::Sub(label, items))
}

/// A menu label and pick for each value.
fn enum_choices<T: Copy + std::fmt::Debug>(
    values: &[T],
    pick: impl Fn(T) -> PowerPick,
) -> Vec<(String, PowerPick)> {
    values
        .iter()
        .map(|&v| (format!("{v:?}"), pick(v)))
        .collect()
}

/// A skill's name, with the exotic skill's detail.
fn skill_label(rules: &Rules, id: &str, detail: &Option<String>) -> String {
    let name = display_name(rules, "skills", id);
    match detail {
        Some(d) => format!("{name} ({d})"),
        None => name,
    }
}

/// Adds the power pick unless one it clashes with is listed.
fn add_power(c: &mut Character, pick: PowerPick, per_level: bool) {
    if let Some(m) = &mut c.magic
        && !m.powers.iter().any(|p| p.clashes(&pick, per_level))
    {
        m.powers.push(pick);
    }
}

/// The magic option's free skills, with Add and Remove, in the tab of the
/// type's special `attribute`.
pub(super) fn free_skills(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    if character.magic_attribute(rules)? != attribute {
        return None;
    }
    let magic = character.magic.as_ref()?;
    let choice = character.magic_option(rules)?.free_skills.as_ref()?;
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(format!(
            "Free skills ({} of {}) at rating {}",
            magic.free_skills.len(),
            choice.count,
            choice.rating
        )));
    for (i, id) in magic.free_skills.iter().enumerate() {
        let label = name("skills", id);
        section = section.child(magic_row(label, format!("free-skill-{i}"), cx, move |m| {
            m.free_skills.remove(i);
        }));
    }
    // A free skill names one pick, so an exotic skill needs exactly one detail.
    let free = choice.rating;
    let candidates: Vec<_> = rules
        .skills
        .iter()
        .filter(|s| {
            character.free_skill_allowed(rules, &s.id)
                && allowed(rules, character, "skills", &s.id)
                && (!s.specific || character.skills.iter().filter(|p| p.id == s.id).count() == 1)
        })
        .map(|s| {
            let rating = free.max(character.skill_rating(rules, &s.id, None));
            (name("skills", &s.id), (s.id.clone(), rating))
        })
        .collect();
    if !candidates.is_empty() {
        section = section.child(div().h_flex().child(select(
            "free-skill-add",
            "Add free skill".to_string(),
            candidates,
            cx,
            move |c, (id, rating)| add_free_skill(c, id, rating, free),
        )));
    }
    Some(section)
}

type FormulaList = fn(&mut Magic) -> &mut Vec<Formula>;
const SPELLS: FormulaList = |m| &mut m.spells;
const PREPARATIONS: FormulaList = |m| &mut m.preparations;

const SPELL_CATEGORIES: [SpellCategory; 5] = [
    SpellCategory::Combat,
    SpellCategory::Detection,
    SpellCategory::Health,
    SpellCategory::Illusion,
    SpellCategory::Manipulation,
];

/// Learned spells or preparations; each version of a spell is learned on its own.
fn formulae(
    rules: &Rules,
    character: &Character,
    (title, add_label): (&'static str, &'static str),
    available: bool,
    learned: &[Formula],
    list: FormulaList,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "spells", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child(title));
    for (i, f) in learned.iter().enumerate() {
        let version = f.attribute.map(|a| format!("{a:?}")).or(f.detail.clone());
        let label = versioned(name(&f.id), version);
        section = section.child(magic_row(label, format!("{title}-{i}"), cx, move |m| {
            list(m).remove(i);
        }));
    }
    if !available {
        return section;
    }
    let categories = SPELL_CATEGORIES
        .into_iter()
        .filter_map(|category| {
            let spells: Vec<Node> = rules
                .spells
                .iter()
                .filter(|s| s.category == category && allowed(rules, character, "spells", &s.id))
                .filter(|s| character.meets_requires(rules, s.requires.as_ref()))
                .filter_map(|s| {
                    let known = |attribute, detail: Option<&str>| {
                        learned.iter().any(|f| {
                            f.id == s.id
                                && f.attribute == attribute
                                && f.detail.as_deref() == detail
                        })
                    };
                    let id = s.id.clone();
                    let add: Learn = Rc::new(move |c, attribute, detail| {
                        let id = id.clone();
                        learn(
                            c,
                            list,
                            Formula {
                                id,
                                attribute,
                                detail,
                            },
                        )
                    });
                    version_node(rules, character, name(&s.id), s.version, known, add)
                })
                .collect();
            (!spells.is_empty()).then(|| Node::Sub(format!("{category:?}"), spells))
        })
        .collect();
    let id = format!("{title}-add");
    section.child(
        div()
            .h_flex()
            .child(tree_menu(id, add_label.into(), categories, cx)),
    )
}

/// Learns a spell or ritual in the given version (attribute, detail).
type Learn = Rc<dyn Fn(&mut Character, Option<Attribute>, Option<String>)>;

/// The Add menu entry for a spell or ritual: one item, a submenu of its
/// unlearned versions, or a prompt for the detail. `None` when nothing is left.
fn version_node(
    rules: &Rules,
    character: &Character,
    label: String,
    version: Option<SpellVersion>,
    known: impl Fn(Option<Attribute>, Option<&str>) -> bool,
    add: Learn,
) -> Option<Node> {
    let item = |label: String, attribute: Option<Attribute>, detail: Option<String>| {
        let add = add.clone();
        let action: MenuAction = Rc::new(move |this, _, cx| {
            let detail = detail.clone();
            this.edit(cx, |c| add(c, attribute, detail))
        });
        Node::Item(label, action)
    };
    let versions = |nodes: Vec<Node>| (!nodes.is_empty()).then(|| Node::Sub(label.clone(), nodes));
    match version {
        None => (!known(None, None)).then(|| item(label.clone(), None, None)),
        Some(SpellVersion::Attribute) => versions(
            NATURAL
                .into_iter()
                .filter(|&a| a != Attribute::Edge && !known(Some(a), None))
                .map(|a| item(format!("{a:?}"), Some(a), None))
                .collect(),
        ),
        Some(SpellVersion::Spirit) => versions(
            rules
                .spirits
                .iter()
                .filter(|s| allowed(rules, character, "spirits", &s.id))
                .filter(|s| !known(None, Some(&s.id)))
                .map(|s| {
                    item(
                        display_name(rules, "spirits", &s.id),
                        None,
                        Some(s.id.clone()),
                    )
                })
                .collect(),
        ),
        Some(SpellVersion::Detail) => {
            let add = add.clone();
            let ask = ask_action(format!("Add {label}"), move |c, d| add(c, None, Some(d)));
            Some(Node::Item(format!("{label}..."), ask))
        }
    }
}

/// "Name (version)" for a learned spell or ritual.
fn versioned(name: String, version: Option<String>) -> String {
    match version {
        Some(v) => format!("{name} ({v})"),
        None => name,
    }
}

/// Adds the pick unless that version is already learned.
fn learn<T: PartialEq>(c: &mut Character, list: fn(&mut Magic) -> &mut Vec<T>, pick: T) {
    if let Some(m) = &mut c.magic {
        let learned = list(m);
        if !learned.contains(&pick) {
            learned.push(pick);
        }
    }
}

fn ritual_list(
    rules: &Rules,
    character: &Character,
    available: bool,
    learned: &[RitualPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "rituals", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Rituals"));
    for (i, pick) in learned.iter().enumerate() {
        let detail = match ritual_spirit(rules, pick) {
            Some(spirit) => Some(display_name(rules, "spirits", spirit)),
            None => pick.detail.clone(),
        };
        let label = versioned(name(&pick.id), detail);
        section = section.child(magic_row(label, format!("ritual-{i}"), cx, move |m| {
            m.rituals.remove(i);
        }));
    }
    let nodes: Vec<Node> = rules
        .rituals
        .iter()
        .filter(|r| available && allowed(rules, character, "rituals", &r.id))
        .filter(|r| character.meets_requires(rules, r.requires.as_ref()))
        .filter_map(|r| {
            let known = |_, detail: Option<&str>| {
                learned
                    .iter()
                    .any(|p| p.id == r.id && p.detail.as_deref() == detail)
            };
            let id = r.id.clone();
            let add: Learn = Rc::new(move |c, _, detail| {
                let id = id.clone();
                learn(c, |m| &mut m.rituals, RitualPick { id, detail })
            });
            version_node(rules, character, name(&r.id), r.version, known, add)
        })
        .collect();
    if !nodes.is_empty() {
        let menu = tree_menu("ritual-add", "Add ritual".to_string(), nodes, cx);
        section = section.child(div().h_flex().child(menu));
    }
    section
}

/// A magic list row: name and Remove.
pub(super) fn magic_row(
    label: String,
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Magic) + 'static,
) -> impl IntoElement {
    div()
        .h_flex()
        .child(cell(300.0).child(label))
        .child(remove_magic(id, cx, remove))
}

fn remove_magic(
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Magic) + 'static,
) -> impl IntoElement {
    remove_button(format!("{id}-remove"), cx, move |this, cx| {
        this.edit(cx, |c| {
            if let Some(m) = &mut c.magic {
                remove(m);
            }
        })
    })
}

/// A new type keeps an aspect it allows, else takes its first, and the learned
/// formulae; it starts without free skills.
fn set_magic_type(rules: &Rules, c: &mut Character, kind: Option<String>) {
    if c.magic.as_ref().map(|m| &m.kind) == kind.as_ref() {
        return;
    }
    let kind = kind.and_then(|id| rules.magic_types.iter().find(|t| t.id == id));
    refit(rules, c, |c| {
        let old = c.magic.take().unwrap_or_default();
        c.magic = kind.map(|k| Magic {
            kind: k.id.clone(),
            aspect: old
                .aspect
                .filter(|a| k.aspects.contains(a))
                .or_else(|| k.aspects.first().cloned()),
            free_skills: Vec::new(),
            ..old
        });
    });
}

/// The special attribute and its starting rating. A type the magic priority
/// doesn't offer has no start, so it takes point-buy's; the report says so.
pub(super) fn magic_start(rules: &Rules, c: &Character) -> Option<(Attribute, u8)> {
    c.magic_start(rules).or_else(|| {
        let attribute = c.magic_attribute(rules)?;
        Some((attribute, rules.point_buy.magic_type_rating))
    })
}

/// Applies a change of magic type, aspect, magic priority or method and keeps
/// `check` clean: only the type's (or a drake's) special attribute stays, moved to the new start
/// if it was still at the old one, else raised to it, with no more points than
/// ranks above the start, and a bought aspect group does not fall below its free
/// rating.
pub(super) fn refit(rules: &Rules, c: &mut Character, change: impl FnOnce(&mut Character)) {
    let before = magic_start(rules, c);
    change(c);
    let now = magic_start(rules, c);
    for a in [Attribute::Magic, Attribute::Resonance] {
        if now.map(|(attribute, _)| attribute) != Some(a) {
            c.attributes.remove(&a);
            c.attribute_points.remove(&a);
        }
    }
    let Some((attribute, start)) = now else {
        return;
    };
    let rating = match c.attributes.get(&attribute) {
        Some(&r) if before != Some((attribute, r)) => r.max(start),
        _ => start,
    };
    c.attributes.insert(attribute, rating);
    let points = c.attribute_points.get(&attribute).copied().unwrap_or(0);
    set_or_remove(
        &mut c.attribute_points,
        attribute,
        points.min(rating.saturating_sub(start)),
    );
    if let Some(aspect) = c.magic.as_ref().and_then(|m| m.aspect.clone()) {
        let free = c.free_group_rating(rules, &aspect);
        if c.skill_groups.get(&aspect).is_some_and(|&r| r < free) {
            c.skill_groups.remove(&aspect);
        }
    }
}

/// The skill's pick rises to `rating` at least; its points stay within the ranks
/// above the free rating.
fn add_free_skill(c: &mut Character, id: String, rating: u8, free: u8) {
    match c.skills.iter_mut().find(|p| p.id == id) {
        Some(p) => {
            p.rating = p.rating.max(rating);
            p.points = p.points.min(p.rating - free);
        }
        None => c.skills.push(SkillPick {
            id: id.clone(),
            rating,
            ..SkillPick::default()
        }),
    }
    if let Some(m) = &mut c.magic {
        m.free_skills.push(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules_and_human() -> (Rules, Character) {
        let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
        let rules = Rules::load(data.as_ref()).unwrap();
        let c = Character::from_toml(
            "name = \"A\"\nmetatype = \"human\"\ncreation.method = \"point-buy\"",
        )
        .unwrap();
        (rules, c)
    }

    #[test]
    fn way_and_mentor_edits() {
        let (rules, mut c) = rules_and_human();
        let mentor = |c: &Character| {
            let mut picks = c.qualities.iter().map(|q| (q.id.clone(), q.mentor.clone()));
            (picks.next(), picks.next())
        };
        let pick = |id: &str, mentor: Option<&str>| Some((id.into(), mentor.map(Into::into)));
        let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
        let power = |way, mentor| PowerPick {
            id: "killing-hands".into(),
            way,
            mentor,
            ..Default::default()
        };
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            powers: vec![power(true, false), power(false, true)],
            ..Default::default()
        });
        // Without a mentor of its own a Way leaves the Mentor Spirit quality alone.
        set_mentor(&mut c, MENTOR_SPIRIT, Some("cat".into()));
        set_way(&rules, &mut c, Some("warriors-way"));
        let kept = (pick(MENTOR_SPIRIT, Some("cat")), pick("warriors-way", None));
        assert_eq!(mentor(&c), kept);
        assert_eq!(powers(&c), [power(false, false), power(false, true)]);
        // One with a mentor replaces it, and the free powers go.
        set_way(&rules, &mut c, Some("beasts-way"));
        assert_eq!(mentor(&c), (pick("beasts-way", None), None));
        assert_eq!(powers(&c), [power(false, false)]);
        // Only the Mentor Spirit quality goes with its mentor.
        set_mentor(&mut c, "beasts-way", Some("cat".into()));
        assert_eq!(mentor(&c), (pick("beasts-way", Some("cat")), None));
        set_mentor(&mut c, "beasts-way", None);
        assert_eq!(mentor(&c), (pick("beasts-way", None), None));
        set_way(&rules, &mut c, None);
        set_mentor(&mut c, MENTOR_SPIRIT, Some("cat".into()));
        set_mentor(&mut c, MENTOR_SPIRIT, None);
        assert_eq!(mentor(&c), (None, None));
    }

    #[test]
    fn tradition_edits() {
        let (rules, mut c) = rules_and_human();
        let free = |id: &str| PowerPick {
            id: id.into(),
            mentor: true,
            ..Default::default()
        };
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            ..Default::default()
        });
        // Shark grants Killing Hands, the tradition Berserk.
        set_mentor(&mut c, MENTOR_SPIRIT, Some("shark".into()));
        c.magic.as_mut().unwrap().powers = vec![free("killing-hands"), free("berserk")];
        let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
        set_tradition(&rules, &mut c, Some("norse-berserker".into()));
        assert_eq!(powers(&c), [free("killing-hands"), free("berserk")]);
        set_tradition(&rules, &mut c, None);
        assert_eq!(powers(&c), [free("killing-hands")]);
    }

    #[test]
    fn drake_keeps_magic() {
        let (rules, mut c) = rules_and_human();
        let magic = |c: &Character| c.attributes.get(&Attribute::Magic).copied();
        let drake = QualityPick {
            id: "drake".into(),
            drake_type: Some("sea".into()),
            ..Default::default()
        };
        refit(&rules, &mut c, |c| c.qualities.push(drake));
        assert_eq!(magic(&c), Some(1));
        let mage = Magic {
            kind: "magician".into(),
            ..Default::default()
        };
        refit(&rules, &mut c, |c| c.magic = Some(mage));
        refit(&rules, &mut c, |c| c.magic = None);
        assert_eq!(magic(&c), Some(1));
        refit(&rules, &mut c, |c| c.qualities.clear());
        assert_eq!(magic(&c), None);
    }
}
