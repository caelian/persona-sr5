use super::*;
use persona_sr5_core::character::{LifestylePick, PERMANENT_MONTHS};
use persona_sr5_core::rules::{Lifestyle, LifestyleOption};

/// Where the character lives and what that costs; the first one is the primary.
pub(super) fn lifestyles(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let costs = character.lifestyle_costs(rules);
    let picks = character.lifestyles.iter().zip(&costs);
    let spent = picks.clone().map(|(pick, cost)| {
        let label = lifestyle_label(rules, pick);
        (label, cost.total)
    });
    let spent = spent.chain(upkeep(rules, character));
    let spent: Vec<_> = spent
        .map(|(label, cost)| line(label, nuyen(cost), false, cx))
        .collect();
    let summary = div()
        .v_flex()
        .flex_1()
        .children((!spent.is_empty()).then(|| heading("Spent", cx)))
        .children(spent);
    let rows: Vec<_> = picks
        .enumerate()
        .map(|(i, (pick, cost))| lifestyle_row(rules, character, i, pick, cost, cx))
        .collect();
    let offers = offers(rules, character);
    let add = picker("lifestyle-add", "Add lifestyle", offers, cx);
    let head = list_head("Lifestyles", String::new(), add.into_iter().collect(), cx);
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .child(
            div()
                .h_flex()
                .items_start()
                .gap_8()
                .child(
                    div()
                        .v_flex()
                        .flex_none()
                        .w(px(300.0))
                        .gap_4()
                        .child(nuyen_gauge(rules, character, cx))
                        .child(gear_karma(rules, character, cx)),
                )
                .child(summary),
        )
        .child(magic_list(head, rows, "No lifestyle chosen", cx))
}

/// What costs nuyen every month besides the lifestyles.
pub(super) fn upkeep(rules: &Rules, character: &Character) -> Vec<(String, u32)> {
    let costs = character.upkeep(rules).into_iter();
    let costs = costs.map(|(source, cost)| {
        let label = format!("{}, a month", source_label(rules, source));
        (label, cost)
    });
    costs.collect()
}

/// "3D6 × 60¥".
fn starting_nuyen(lifestyle: &Lifestyle) -> String {
    let start = &lifestyle.starting_nuyen;
    format!("{}D6 × {}", start.dice, nuyen(start.times))
}

fn lifestyle_name(rules: &Rules, id: &str) -> String {
    display_name(rules, "lifestyles", id)
}

/// The lifestyles the character's books have.
fn listed<'a>(rules: &'a Rules, character: &'a Character) -> impl Iterator<Item = &'a Lifestyle> {
    let all = rules.lifestyles.iter();
    all.filter(|l| allowed(rules, character, "lifestyles", &l.id))
}

fn offers(rules: &Rules, character: &Character) -> Vec<Offer> {
    let left = nuyen_left(rules, character);
    let offers = listed(rules, character).map(|lifestyle| {
        let id = lifestyle.id.clone();
        let add = rules_action(move |_, c| c.lifestyles.push(LifestylePick::new(id.clone())));
        // With what this character pays more.
        let mut with = character.clone();
        let pick = LifestylePick::new(lifestyle.id.clone());
        with.lifestyles.push(pick);
        let costs = with.lifestyle_costs(rules);
        let month = costs.last().map_or(0, |c| c.month);
        let source = source_text(rules, "lifestyles", &lifestyle.id);
        Offer {
            note: nuyen(month),
            affordable: Some(i64::from(month) <= left),
            about: [
                ("A month", nuyen(month)),
                ("Starting nuyen", starting_nuyen(lifestyle)),
            ]
            .into_iter()
            .chain(source)
            .collect(),
            ..Offer::new(lifestyle_name(rules, &lifestyle.id), Pick::Add(add))
        }
    });
    offers.collect()
}

fn lifestyle_row(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
    cost: &LifestyleCost,
    cx: &mut Context<Persona>,
) -> Div {
    let label = lifestyle_label(rules, pick);
    let primary = pick.lifestyle(rules).filter(|_| i == 0);
    let primary = primary.map(|l| {
        let mark = if character.lifestyles.len() > 1 {
            "Primary · "
        } else {
            ""
        };
        format!("{mark}Starting nuyen {}", starting_nuyen(l))
    });
    let month = Breakdown::lifestyle(rules, format!("{label} a month"), cost);
    let month = month.button(format!("lifestyle-{i}-cost"), cx);
    let month = div().h_flex().flex_none().gap_1().child(month);
    let month = month.child(muted("a month", cx));
    let title = div()
        .h_flex()
        .gap_2()
        .child(name_cell(label.clone(), primary.unwrap_or_default(), false, cx).font_semibold())
        .child(month)
        .child(edit_menu(rules, i, pick, cx))
        .child(remove_button(
            format!("lifestyle-{i}-remove"),
            cx,
            move |this, _, cx| {
                this.edit(cx, |c| {
                    c.lifestyles.remove(i);
                })
            },
        ));

    let kinds = listed(rules, character).map(|l| (lifestyle_name(rules, &l.id), l.id.clone()));
    let kind = select(
        format!("lifestyle-{i}-kind"),
        lifestyle_name(rules, &pick.id),
        kinds.collect(),
        cx,
        move |r, c, id| set_lifestyle(r, c, i, id),
    );
    let set = |f: fn(&mut LifestylePick, u8)| {
        move |_: &Rules, c: &mut Character, n: u8| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                f(pick, n)
            }
        }
    };
    let months = (!pick.permanent).then(|| {
        // For as much as this many it is permanent.
        let max = (PERMANENT_MONTHS - 1).max(pick.months);
        let id = format!("lifestyle-{i}-months");
        let months = stepper(id, pick.months, 1..=max, cx, set(|p, n| p.months = n));
        labelled("Months", months, cx)
    });
    let permanent = checkbox(
        format!("lifestyle-{i}-permanent"),
        pick.permanent,
        cx,
        move |_, c, on| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                pick.permanent = on;
            }
        },
    );
    let permanent = with_tooltip(
        format!("lifestyle-{i}-permanent-about"),
        format!("Costs {PERMANENT_MONTHS} months at once"),
        permanent.label("Permanent"),
    );
    let people = stepper(
        format!("lifestyle-{i}-people"),
        pick.people,
        near(pick.people, [1, u8::MAX]),
        cx,
        set(|p, n| p.people = n),
    );
    let people = with_tooltip(
        format!("lifestyle-{i}-people-about"),
        "Everyone who lives there, this character included. They split the cost.",
        labelled("People", people, cx),
    );
    let terms = div()
        .h_flex()
        .flex_wrap()
        .gap_x_5()
        .gap_y_2()
        .child(kind)
        .child(people)
        .children(months)
        .child(permanent);

    let takes = pick.lifestyle(rules).is_some_and(|l| !l.no_options);
    let options = rules.lifestyle_options.iter().filter(|o| {
        // One that no longer fits can still be taken off.
        let fits = takes && allowed(rules, character, "lifestyle-options", &o.id);
        fits || pick.options.contains(&o.id)
    });
    let options: Vec<_> = options
        .map(|o| option_box(rules, i, pick, o, cx).into_any_element())
        .collect();
    let options = (!options.is_empty()).then(|| {
        let row = div().h_flex().flex_wrap().gap_x_5().gap_y_2();
        row.children(options)
    });
    div()
        .v_flex()
        .gap_3()
        .py_3()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(title)
        .child(terms)
        .children(options)
}

/// What the player calls the home, and which one is the primary.
fn edit_menu(
    rules: &Rules,
    i: usize,
    pick: &LifestylePick,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let set_name = move |this: &mut Persona, cx: &mut Context<Persona>, name: String| {
        this.edit(cx, |c| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                pick.name = name;
            }
        })
    };
    let title = format!("Name of {}", lifestyle_label(rules, pick));
    let present = pick.name.clone();
    let rename: MenuAction = Rc::new(move |_, window, cx| {
        let set = move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>, name| {
            set_name(this, cx, name)
        };
        ask_in(title.clone(), &present, "Rename", |_| None, window, cx, set)
    });
    let mut items = vec![("Rename…".to_owned(), rename)];
    if !pick.name.is_empty() {
        let unname: MenuAction = Rc::new(move |this, _, cx| set_name(this, cx, String::new()));
        items.push(("Remove name".into(), unname));
    }
    if i > 0 {
        let primary = rules_action(move |_, c| set_primary_lifestyle(c, i));
        items.push(("Make primary".into(), primary));
    }
    menu(format!("lifestyle-{i}-edit"), "Edit".into(), items, cx)
}

/// A control with its label before it.
fn labelled(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    div()
        .h_flex()
        .gap_2()
        .child(muted(label, cx))
        .child(control)
}

/// A checkbox such as "Cramped -10%", with its rules in the tooltip.
fn option_box(
    rules: &Rules,
    i: usize,
    pick: &LifestylePick,
    option: &LifestyleOption,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let id = option.id.clone();
    let adds = match option.percent {
        0 => format!("+{}", nuyen(option.cost)),
        n => format!("{n:+}%"),
    };
    let name = display_name(rules, "lifestyle-options", &id);
    let about = notes(rules, "lifestyle-options", &id).join("\n");
    let key = format!("lifestyle-{i}-{id}");
    let on = pick.options.contains(&id);
    let toggled = checkbox(key.clone(), on, cx, move |_, c, on| {
        if let Some(pick) = c.lifestyles.get_mut(i) {
            pick.options.retain(|o| *o != id);
            if on {
                pick.options.push(id.clone());
            }
        }
    });
    with_tooltip(
        format!("{key}-about"),
        about,
        toggled.label(format!("{name} {adds}")),
    )
}
