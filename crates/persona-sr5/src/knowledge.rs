use super::*;

/// The name column at its narrowest.
const NAME: f32 = 126.0;

/// The specialization column: wide for the names of corporations, but first to shrink.
fn specialization_cell() -> Div {
    cell(220.0).min_w_0()
}

/// The column between the rating and the specialization, and whether one follows them for the
/// specialization's point: in play Karma pays.
fn paid_columns(character: &Character) -> (f32, Option<f32>) {
    match character.career {
        Some(_) => (NEXT, None),
        None => (STEPPER, Some(PAID)),
    }
}

/// Whether another language can be native.
fn native_left(rules: &Rules, character: &Character) -> bool {
    let natives = character.knowledge.iter().filter(|k| k.native).count();
    natives < usize::from(character.native_languages_max(rules))
}

/// Knowledge and language skills by kind, each in name order, laid out like the active
/// skills. Points come from the free pool in every method.
pub(super) fn knowledge(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let picks = || character.knowledge.iter().enumerate();
    let native_left = native_left(rules, character);
    let (middle, paid) = paid_columns(character);
    let mut rows = Vec::new();
    for kind in KnowledgeKind::ALL {
        let shown = picks().filter(|(_, k)| k.kind == kind);
        let shown = by_name(shown, |(_, k)| skill_name(rules, k));
        if !shown.is_empty() {
            rows.push(list_title(knowledge_kind_name(kind), cx));
        }
        for (i, k) in shown {
            rows.push(knowledge_row(rules, character, i, k, native_left, cx));
        }
    }
    let softs = character.skillsoft_knowledge(rules);
    if !softs.is_empty() {
        rows.push(list_title(tr!("Skillsofts"), cx));
    }
    for soft in by_name(softs, |soft| knowledge_soft_name(rules, soft)) {
        let name = knowledge_soft_name(rules, soft);
        let gear = display_name(rules, "gear", &soft.id);
        // Centered like the ratings between the buttons above.
        let rating = cell(STEPPER).flex_none().pr_1().text_center();
        let pool = character.knowledge_soft_pool(rules, soft);
        let dice = pool.map(|p| {
            let key = format!("knowledge-soft-{}-{name}-dice", soft.id);
            Breakdown::pool(rules, name.clone(), &p).button(key, cx)
        });
        let row = knowledge_line(knowledge_name(name, gear, cx), cx)
            .child(dice_cell(dice))
            .child(rating.child(soft.rating.unwrap_or(0).to_string()))
            .child(cell(middle).flex_none())
            .child(specialization_cell())
            .children(
                paid.into_iter()
                    .chain([REMOVE])
                    .map(|w| cell(w).flex_none()),
            );
        rows.push(row);
    }
    if rows.is_empty() {
        return muted(tr!("No knowledge skills added"), cx);
    }
    let title = |width, title| cell(width).flex_none().child(title);
    let middle_title = match character.career {
        Some(_) => tr!("Next rank"),
        None => tr!("From points"),
    };
    let head = head_row(cx)
        .gap_2()
        .px_2()
        .child(div().flex_1().min_w(px(NAME)).child(tr!("Skill")))
        .child(title(DICE, tr!("Dice")))
        .child(title(STEPPER, tr!("Rating")))
        .child(title(middle, middle_title))
        .child(specialization_cell().child(tr!("Specialization")))
        .children(paid.map(|width| title(width, tr!("Point"))))
        .child(cell(REMOVE).flex_none());
    div().v_flex().pr_3().child(head).children(rows)
}

/// The buttons that add a listed skill or one of the player's own.
pub(super) fn add_knowledge_buttons(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> Div {
    let listed = picker(
        "knowledge-add",
        tr!("Add knowledge skill"),
        offers(rules, character),
        cx,
    );
    let custom = KnowledgeKind::ALL.map(|kind| {
        let title = match kind {
            KnowledgeKind::Street => tr!("Add street knowledge"),
            KnowledgeKind::Academic => tr!("Add academic knowledge"),
            KnowledgeKind::Professional => tr!("Add professional knowledge"),
            KnowledgeKind::Interest => tr!("Add interest knowledge"),
            KnowledgeKind::Language => tr!("Add language"),
        };
        let ask: MenuAction = Rc::new(move |_, window, cx| {
            ask_text(title, tr!("Add"), window, cx, move |r, c, name| {
                add_named_knowledge(r, c, Picked::custom(name), kind)
            })
        });
        Node::Item(format!("{}…", knowledge_kind_name(kind)), ask)
    });
    let custom = node_menu(
        "knowledge-add-custom",
        tr!("Add custom").into(),
        custom.into(),
        cx,
    );
    div().h_flex().gap_2p5().children(listed).child(custom)
}

/// A row that starts with its name.
fn knowledge_line(name: Div, cx: &App) -> Div {
    ruled_row(cx).gap_2().px_2().child(name)
}

/// The name and the note after it; what doesn't fit beside it goes below.
fn knowledge_name(name: String, about: String, cx: &App) -> Div {
    name_cell(name, about, false, cx)
        .min_w(px(NAME))
        .flex_wrap()
        .gap_y_1()
        .py_1()
}

/// One knowledge skill; `i` is its place in the character's list.
fn knowledge_row(
    rules: &Rules,
    character: &Character,
    i: usize,
    k: &KnowledgePick,
    native_left: bool,
    cx: &mut Context<Persona>,
) -> Div {
    let key = format!("knowledge-{i}");
    let attribute = match k.native {
        true => String::new(),
        false => abbreviation(k.kind.attribute()),
    };
    let mut name = knowledge_name(skill_name(rules, k), attribute, cx);
    if k.name.id().is_none() {
        name = name.child(edit_menu(&key, i, k, cx));
    }
    if k.native || (k.kind == KnowledgeKind::Language && native_left) {
        let native = checkbox(format!("{key}-native"), k.native, cx, move |r, c, on| {
            edit_knowledge(r, c, i, |k| k.native = on)
        });
        name = name.child(native.label(tr!("Native")));
    }
    if can_need_reading(rules, character, k) {
        let reading = checkbox(
            format!("{key}-reading"),
            k.needs_reading,
            cx,
            move |r, c, on| edit_knowledge(r, c, i, |k| k.needs_reading = on),
        );
        name = name.child(reading.label(tr!("Needs reading")));
    }
    // A native language needs no test.
    let dice = match character.knowledge_pool(rules, k) {
        Some(pool) => {
            let pool = Breakdown::pool(rules, skill_name(rules, k), &pool);
            dice_cell(Some(pool.button(format!("{key}-dice"), cx)))
        }
        None => cell(DICE).flex_none(),
    };
    let (middle, paid) = paid_columns(character);
    let [mut rating, mut points] = [STEPPER, middle].map(|width| cell(width).flex_none());
    let mut paid = paid.map(|width| cell(width).flex_none());
    let mut spec = specialization_cell();
    if let Some(ranks) = k.rating {
        let range = knowledge_range(rules, character, k);
        let max = *range.end();
        rating = rating.child(stepper(
            format!("{key}-rating"),
            ranks,
            range,
            cx,
            move |r, c, v| edit_knowledge(r, c, i, |k| k.rating = Some(v)),
        ));
        points = match character.career {
            Some(_) => {
                let price = |ranks| character.knowledge_rank_price(rules, k, ranks);
                next_rank((ranks < max).then(|| price(ranks + 1)), cx)
            }
            None => points.child(stepper(
                format!("{key}-points"),
                k.points,
                0..=ranks,
                cx,
                move |r, c, v| edit_knowledge(r, c, i, |k| k.points = v),
            )),
        };
    }
    if !k.native {
        spec = spec
            .overflow_hidden()
            .child(knowledge_specialization(rules, character, &key, i, cx));
    }
    if k.specialization_count() > 0 {
        let on = k.specialization_points > 0;
        paid = paid.map(|paid| {
            paid.child(paid_with_point(&key, on, cx, move |r, c, on| {
                edit_knowledge(r, c, i, |k| k.specialization_points = on.into())
            }))
        });
    }
    let remove = remove_button(format!("{key}-remove"), cx, move |this, window, cx| {
        rules_action(move |_, c| remove_knowledge(c, i))(this, window, cx)
    });
    knowledge_line(name, cx)
        .children([dice, rating, points, spec])
        .children(paid)
        .child(cell(REMOVE).flex_none().child(remove))
}

/// Renames a skill of the player's own or changes its kind; a listed one has both set.
fn edit_menu(key: &str, i: usize, k: &KnowledgePick, cx: &mut Context<Persona>) -> AnyElement {
    let name = k.name.stored().to_owned();
    let rename: MenuAction = Rc::new(move |_, window, cx| {
        let title = tr!("Rename {name}", name = quoted(&name));
        let set = move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>, name| {
            this.edit(cx, |c| rename_knowledge(c, i, Picked::custom(name)))
        };
        ask_in(title, &name, tr!("Rename"), |_| None, window, cx, set)
    });
    let others = KnowledgeKind::ALL
        .into_iter()
        .filter(|kind| *kind != k.kind);
    let kinds = others.map(|kind| {
        let set = rules_action(move |r, c| edit_knowledge(r, c, i, |k| k.kind = kind));
        Node::Item(knowledge_kind_name(kind).into(), set)
    });
    let nodes = vec![
        Node::Item(tr!("Rename…").into(), rename),
        Node::Group(tr!("Change kind").into(), kinds.collect()),
    ];
    node_menu(format!("{key}-edit"), tr!("Edit").into(), nodes, cx)
}

fn knowledge_specialization(
    rules: &Rules,
    character: &Character,
    key: &str,
    i: usize,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let k = &character.knowledge[i];
    let name = |s: &String| specialization_name(rules, k.name.stored(), s);
    let own = own_specialties(&k.specializations, &k.custom_specializations, name);
    let career = character.career.as_ref();
    let listed = k.name.id().and_then(|id| rules.knowledge_skill(id));
    let names = listed.map(|listed| specialization_names(rules, listed));
    let answers = |id: &str| usual_answers(rules, id);
    let set = move |r: &Rules, c: &mut Character, choice: Specialty| {
        let several = c.career.is_some();
        edit_knowledge(r, c, i, |k| {
            let lists = [&mut k.specializations, &mut k.custom_specializations];
            choice.apply(lists, several)
        })
    };
    let specializations = Specializations {
        own,
        listed: names.unwrap_or_default(),
        price: career.map(|_| character.knowledge_specialization_price(rules, k)),
    };
    let of = skill_name(rules, k);
    specialization_menu(key, &of, specializations, answers, cx, set)
}

/// The skill's name, in the language in use if it is a listed one.
pub(super) fn skill_name(rules: &Rules, k: &KnowledgePick) -> String {
    picked_name(rules, "knowledge-skills", &k.name)
}

/// The names and ids of a listed skill's specializations.
fn specialization_names(rules: &Rules, listed: &KnowledgeSkill) -> Vec<(String, String)> {
    let text = rules.text("knowledge-skills", &listed.id);
    let ids = listed.specializations.iter();
    let names = ids.filter_map(|id| Some((text?.specializations.get(id)?.clone(), id.clone())));
    names.collect()
}

/// The usual answers, by name and id, to what the open specialization `id` asks for.
fn usual_answers(rules: &Rules, id: &str) -> Vec<(String, String)> {
    let mut skills = rules.knowledge_skills.iter();
    let answering = skills.find(|k| k.answers.as_deref() == Some(id));
    let names = answering.map(|k| specialization_names(rules, k));
    names.unwrap_or_default()
}

/// The listed skills the character doesn't have yet.
fn offers(rules: &Rules, character: &Character) -> Vec<Offer> {
    let known = |k: &KnowledgeSkill| {
        let mut picks = character.knowledge.iter();
        picks.any(|pick| pick.name.id() == Some(&k.id))
    };
    let listed = rules.knowledge_skills.iter().filter(|k| !known(k));
    listed
        .map(|k| {
            let name = display_name(rules, "knowledge-skills", &k.id);
            let kind = knowledge_kind_name(k.kind).to_owned();
            let base = KnowledgePick {
                name: Picked::listed(&*k.id),
                kind: k.kind,
                rating: Some(1),
                ..Default::default()
            };
            Offer {
                note: kind.clone(),
                group: Some(kind),
                ..Offer::new(
                    name,
                    Pick::Show {
                        select: Rc::new(move |this, _, _| {
                            this.knowledge_draft = Some(base.clone())
                        }),
                        details: Rc::new(knowledge_details),
                    },
                )
            }
        })
        .collect()
}

/// Stands for a specialization that isn't listed, in a draft that waits for its text.
const OTHER: &str = "[Custom specialization]";

/// What a specialization that isn't one itself asks for.
fn asked(specialization: &str) -> Option<&str> {
    match specialization {
        OTHER => Some(tr!("Custom specialization")),
        _ => asked_detail(specialization),
    }
}

/// The draft with the `text` typed for an open specialization, or what is still missing.
fn finished_knowledge(draft: &KnowledgePick, text: &str) -> Result<KnowledgePick, String> {
    let mut pick = draft.clone();
    if pick.native {
        // It takes none, so what was chosen before asks for nothing.
        pick.specializations.clear();
    }
    if let Some(detail) = pick.specializations.iter().find_map(|s| asked(s)) {
        if text.trim().is_empty() {
            return Err(not_typed(detail));
        }
        pick.specializations.clear();
        pick.custom_specializations = vec![text.trim().into()];
    }
    Ok(pick)
}

fn set_draft(this: &mut Persona, cx: &mut Context<Persona>, set: impl FnOnce(&mut KnowledgePick)) {
    if let Some(draft) = &mut this.knowledge_draft {
        set(draft);
    }
    cx.notify();
}

/// Sets up the selected skill: its rating and specialization, and what they give and cost.
fn knowledge_details(
    this: &Persona,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Option<Details> {
    let rules = this.rules.as_ref().ok()?;
    let character = this.character.as_ref()?;
    let draft = this.knowledge_draft.as_ref()?;
    let listed = rules.knowledge_skill(draft.name.id()?)?;
    let finished = finished_knowledge(draft, &text.read(cx).value());
    let mut after = character.clone();
    let pick = finished.as_ref().unwrap_or(draft).clone();
    add_knowledge_pick(rules, &mut after, pick);
    after.settle(character, rules);
    let added = after.knowledge.last()?;

    let title = div().font_semibold().child(skill_name(rules, draft));
    let kind = knowledge_kind_name(draft.kind).to_owned();
    let mut body = div()
        .v_flex()
        .child(title)
        .child(line(tr!("Kind").into(), kind, false, cx));
    if draft.kind == KnowledgeKind::Language && native_left(rules, character) {
        let native = toggle(
            "knowledge-draft-native".into(),
            draft.native,
            cx,
            |this, _, cx, on| set_draft(this, cx, |k| k.native = on),
        );
        body = body.child(line(tr!("Native").into(), native, false, cx));
    }
    if can_need_reading(rules, character, draft) {
        let reading = toggle(
            "knowledge-draft-reading".into(),
            draft.needs_reading,
            cx,
            |this, _, cx, on| set_draft(this, cx, |k| k.needs_reading = on),
        );
        body = body.child(line(tr!("Needs reading").into(), reading, false, cx));
    }
    if !draft.native {
        let max = character.skill_max(rules, SkillKey::Knowledge(&draft.name));
        let rating = steps(
            "knowledge-draft-rating".into(),
            draft.rating.unwrap_or(1),
            1..=max,
            cx,
            |this, _, cx, rating| set_draft(this, cx, |k| k.rating = Some(rating)),
        );
        body = body
            .child(line(tr!("Rating").into(), rating, false, cx))
            .children(specialization_choice(rules, listed, draft, text, cx));
    }
    for (label, value, bad) in outcome(rules, character, &after, added) {
        body = body.child(line(label, value, bad, cx));
    }
    let action = finished.map(|pick| -> MenuAction {
        Rc::new(move |this, _, cx| {
            edit_with_rules(this, cx, |r, c| add_knowledge_pick(r, c, pick.clone()))
        })
    });
    Some(Details {
        body: body.into_any_element(),
        button: tr!("Add"),
        action,
    })
}

/// The menu of specializations, and the text an open one asks for.
fn specialization_choice(
    rules: &Rules,
    listed: &KnowledgeSkill,
    draft: &KnowledgePick,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Vec<Div> {
    let chosen = draft.specializations.first();
    let open = chosen.and_then(|name| asked(name));
    let label = match (chosen, open) {
        (Some(name), _) if name == OTHER => tr!("Custom…").into(),
        (_, Some(detail)) => format!("{detail}…"),
        (Some(id), None) => specialization_name(rules, &listed.id, id),
        (None, _) => tr!("None").into(),
    };
    let choose = |name: Option<String>| -> MenuAction {
        Rc::new(move |this, _, cx| {
            set_draft(this, cx, |k| {
                k.specializations = name.clone().into_iter().collect()
            })
        })
    };
    let ask = |detail: Option<&str>| -> MenuAction {
        let name = detail.map_or(OTHER.into(), |detail| format!("[{detail}]"));
        let (choose, text) = (choose(Some(name)), text.clone());
        Rc::new(move |this, window, cx| {
            choose(this, window, cx);
            text.update(cx, |text, cx| {
                text.set_value("", window, cx);
                text.focus(window, cx);
            })
        })
    };
    let names = specialization_names(rules, listed);
    let nodes = specialization_nodes(names, |id| usual_answers(rules, id), choose, ask);
    let menu = node_menu("knowledge-draft-spec", label, nodes, cx);
    let mut lines = vec![line(tr!("Specialization").into(), menu, false, cx)];
    lines.extend(open.map(|detail| text_line(detail.into(), text, cx)));
    lines
}

/// The dice of the skill just `added`, what it costs and what that leaves, each with
/// whether it is over the limit.
fn outcome(
    rules: &Rules,
    before: &Character,
    after: &Character,
    added: &KnowledgePick,
) -> Vec<(String, String, bool)> {
    let mut lines = Vec::new();
    if let Some(pool) = after.knowledge_pool(rules, added) {
        let linked = tr!(
            "Dice with {attribute}",
            attribute = attribute_name(added.kind.attribute())
        );
        let mut dice = pool.total().to_string();
        let mut bonuses = pool.bonuses.iter();
        if let Some(special) = bonuses.find(|b| matches!(b.scope, Scope::Specialization { .. })) {
            let specialized = pool.total_with(special.by);
            dice += &tr!(", {dice} specialized", dice = specialized);
        }
        lines.push((linked, dice, false));
    }
    let points = |c: &Character| {
        let pools = c.pools(rules).into_iter();
        let mut free = pools.filter(|p| p.name == KNOWLEDGE_POINTS);
        let pool = free.next();
        pool.map_or((0, 0), |p| (i64::from(p.used), i64::from(p.available)))
    };
    let ((used, _), (used_after, available)) = (points(before), points(after));
    let ((karma, _), (karma_after, budget)) =
        (before.karma_budget(rules), after.karma_budget(rules));
    let (points, karma) = (used_after - used, karma_after - karma);
    let mut cost = Vec::new();
    if points > 0 {
        cost.push(counted(
            points as u16,
            tr!("free point"),
            tr!("free points"),
        ));
    }
    if karma > 0 {
        cost.push(tr!("{karma} Karma", karma));
    }
    let cost = match cost.is_empty() {
        true => tr!("free").into(),
        false => cost.join(" + "),
    };
    lines.push((tr!("Cost").into(), cost, false));
    if points > 0 {
        let left = available - used_after;
        lines.push((
            tr!("Free points left after").into(),
            left.to_string(),
            left < 0,
        ));
    }
    if karma > 0 {
        let left = budget - karma_after;
        lines.push((tr!("Karma left after").into(), left.to_string(), left < 0));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_asks_for_open_details_and_tells_its_cost() {
        let (rules, mut c) = rules_and_human();
        let named = |name: &str| KnowledgePick {
            name: Picked::listed("knowledge-skill/seattle-street-gangs"),
            rating: Some(3),
            specializations: vec![name.into()],
            ..Default::default()
        };
        assert_eq!(
            finished_knowledge(&named("ancients"), ""),
            Ok(named("ancients"))
        );
        let missing = Err("Enter the gang".to_string());
        assert_eq!(finished_knowledge(&named("[Gang]"), " "), missing);
        let own = KnowledgePick {
            specializations: Vec::new(),
            custom_specializations: vec!["Rats".into()],
            ..named("")
        };
        assert_eq!(finished_knowledge(&named("[Gang]"), " Rats "), Ok(own));
        let native = KnowledgePick {
            native: true,
            ..named(OTHER)
        };
        assert!(finished_knowledge(&native, "").is_ok());

        // Four free points pay for the ranks and the specialization, then Karma does.
        c.attributes.insert(Attribute::Intuition, 1);
        c.attributes.insert(Attribute::Logic, 1);
        let mut costs = Vec::new();
        for _ in 0..2 {
            let before = c.clone();
            add_knowledge_pick(&rules, &mut c, named("ancients"));
            let lines = outcome(&rules, &before, &c, c.knowledge.last().unwrap());
            costs.push(lines[..2].iter().map(|l| l.1.clone()).collect::<Vec<_>>());
        }
        assert_eq!(costs[0], ["4, 6 specialized", "4 free points"]);
        assert!(costs[1][1].ends_with(" Karma"), "{costs:?}");
    }
}
