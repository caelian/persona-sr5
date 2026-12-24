use super::*;

/// The menu of both drake qualities, while an allowed book offers one.
pub(super) fn dracomorphosis_menu(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let name = |id: &str| display_name(rules, "qualities", id);
    // Each excludes the other, but picking one replaces it.
    let mut without = character.clone();
    without
        .qualities
        .retain(|q| !is_dracomorphosis(rules, &q.id));
    let ids: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| is_dracomorphosis(rules, &q.id))
        .filter(|q| without.meets_requires(rules, q.requires.as_ref()))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .map(|q| &*q.id)
        .collect();
    let current = character
        .qualities
        .iter()
        .find(|q| is_dracomorphosis(rules, &q.id));
    // Listed while set, so the report's error can be cleared.
    if ids.is_empty() && current.is_none() {
        return None;
    }
    let current = current.map(|q| &*q.id);
    let set =
        |r: &Rules, c: &mut Character, id: Option<String>| set_dracomorphosis(r, c, id.as_deref());
    Some(none_select("dracomorphosis", name, ids, current, cx, set))
}

/// The Drake quality's choices, its powers and the values in dracoform.
pub(super) fn drake(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let Some((pick, drake)) = character.drake(rules) else {
        return div();
    };
    let quality = pick.id.clone();
    let types = rules
        .drake_types
        .iter()
        .filter(|d| allowed(rules, character, "drake-types", &d.id))
        .map(|d| {
            let (quality, id) = (quality.clone(), d.id.clone());
            let action = rules_action(move |r, c| set_drake_type(r, c, &quality, &id));
            (display_name(rules, "drake-types", &d.id), action)
        })
        .collect();
    let kind = pick.drake_type.as_ref();
    let kind = kind.map_or("None".to_string(), |id| {
        display_name(rules, "drake-types", id)
    });

    let listed = rules.qualities.iter().find(|q| q.id == quality);
    let price = listed.and_then(|q| q.karma).unwrap_or(0);
    let id = quality.clone();
    let owed = stepper(
        "drake-owed".into(),
        pick.owed,
        0..=u8::try_from(price).unwrap_or(u8::MAX),
        cx,
        move |_, c, owed| edit_pick(c, &id, |pick| pick.owed = owed),
    );

    let element_name = |id: &str| display_name(rules, "elements", id);
    let elements = rules
        .elements
        .iter()
        .filter(|e| e.id == drake.element || allowed(rules, character, "elements", &e.id))
        .map(|e| {
            let own = e.id == drake.element;
            let mut label = element_name(&e.id);
            if !own {
                label += &format!(" ({} Karma)", drake.element_karma);
            }
            (label, (!own).then(|| e.id.clone()))
        })
        .collect();
    let element = element_name(pick.element.as_ref().unwrap_or(&drake.element));
    let id = quality.clone();
    let elements = select(
        "drake-element",
        element.clone(),
        elements,
        cx,
        move |_, c, element| edit_pick(c, &id, |pick| pick.element = element),
    );

    let choices = div()
        .v_flex()
        .gap_2()
        .child(heading("Drake", cx).text_base())
        .child(field("Drake type", menu("drake-type", kind, types, cx), cx))
        .child(field(format!("Karma owed (of {price})"), owed, cx))
        .child(field("Elemental Attack", elements, cx));
    let left = div()
        .v_flex()
        .gap_6()
        .child(choices)
        .child(power_list(rules, character, pick, cx));
    columns(FORM, left, dracoform(rules, character, &element, cx)).text_sm()
}

/// The type's powers, the bought ones with Remove, and an "Add power" picker of
/// the others the type can buy.
fn power_list(
    rules: &Rules,
    character: &Character,
    pick: &QualityPick,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "drake-powers", id);
    let kind = character.drake_type(rules);
    let mut rows: Vec<_> = kind
        .into_iter()
        .flat_map(|k| &k.powers)
        .map(|id| ruled_row(cx).child(name_cell(name(id), String::new(), false, cx)))
        .collect();
    for (id, &times) in &pick.drake_powers {
        let mut row = ruled_row(cx)
            .gap_2p5()
            .child(name_cell(name(id), String::new(), false, cx));
        let power = rules.drake_powers.iter().find(|p| p.id == *id);
        if let Some(power) = power.filter(|p| p.per_magic) {
            let (quality, id) = (pick.id.clone(), id.clone());
            let max = character.drake_power_max(rules, power);
            row = row.child(stepper(
                format!("{id}-times"),
                times,
                1..=max,
                cx,
                move |_, c, times| {
                    edit_pick(c, &quality, |pick| {
                        pick.drake_powers.insert(id.clone(), times);
                    })
                },
            ));
        }
        let (quality, id) = (pick.id.clone(), id.clone());
        let remove = remove_button(format!("{id}-remove"), cx, move |this, _, cx| {
            this.edit(cx, |c| {
                edit_pick(c, &quality, |pick| {
                    pick.drake_powers.remove(&id);
                })
            })
        });
        rows.push(row.child(cell(REMOVE).flex_none().child(remove)));
    }
    let offers = rules
        .drake_powers
        .iter()
        .filter(|p| kind.is_some_and(|k| p.purchase_problem(k).is_none()))
        .filter(|p| !pick.drake_powers.contains_key(&p.id))
        .filter(|p| allowed(rules, character, "drake-powers", &p.id))
        .map(|p| {
            let (quality, id) = (pick.id.clone(), p.id.clone());
            let add = rules_action(move |_, c| {
                edit_pick(c, &quality, |pick| {
                    pick.drake_powers.insert(id.clone(), 1);
                })
            });
            Offer {
                note: format!("{} Karma", p.karma.unwrap_or(0)),
                about: source_text(rules, "drake-powers", &p.id)
                    .into_iter()
                    .collect(),
                ..Offer::new(name(&p.id), Pick::Add(add))
            }
        })
        .collect();
    let add = picker("drake-power-add", "Add power", offers, cx);
    let head = list_head("Drake powers", String::new(), add.into_iter().collect(), cx);
    magic_list(head, rows, "No powers without a drake type", cx)
        .child(muted("More powers are only bought in play, not at creation.", cx).pt_2())
}

/// Attributes, attacks, movement and derived values while shifted.
fn dracoform(rules: &Rules, character: &Character, element: &str, cx: &App) -> Div {
    let hidden = |why| {
        let title = heading("Dracoform", cx).text_base();
        div().v_flex().gap_1().child(title).child(muted(why, cx))
    };
    // The values assume valid references.
    if !character.check(rules).is_empty() {
        return hidden("Shown once the errors under \"To fix\" are fixed.");
    }
    let Some(form) = character.dracoform(rules) else {
        return hidden("No shifting while Karma is owed or without Magic.");
    };
    let name = |id: &str| display_name(rules, "drake-powers", id);
    let text = |label: String, value: String| (label, value.into_any_element());
    let lasts = form.shift_turns(rules).map_or("no limit".into(), |turns| {
        format!("{turns} Combat Turns, then 2S unresisted per turn")
    });
    let mut lines = vec![text("Shift (Complex Action)".into(), lasts)];
    lines.extend(NATURAL.map(|attribute| {
        let (own, shifted) = (
            character.attribute(rules, attribute),
            form.attribute(rules, attribute),
        );
        let value = if own == shifted {
            own.to_string()
        } else {
            format!("{shifted} (from {own})")
        };
        text(format!("{attribute:?}"), value)
    }));
    let mut moves = Vec::new();
    for attack in form.drake_attacks(rules) {
        let power = rules.drake_powers.iter().find(|p| p.id == attack.power);
        let elemental = power.is_some_and(|p| matches!(p.attack, Some(DrakeAttack::Elemental)));
        let mut value = format!("{}P, AP {}", attack.damage, attack.ap);
        if elemental {
            value += &format!(", {element}");
        }
        if attack.reach > 0 {
            value += &format!(", Reach +{}", attack.reach);
        }
        moves.push(text(name(attack.power), value));
    }
    let agility = u16::from(form.attribute(rules, Attribute::Agility));
    for (power, _) in form.drake_powers(rules) {
        if let Some(m) = &power.movement {
            let [walk, run] = [m.walk, m.run].map(|by| agility * u16::from(by));
            let value = format!("{walk} / {run} m, +{} m per Sprint hit", m.sprint);
            moves.push(text(name(&power.id), value));
        }
    }
    let moves = (!moves.is_empty()).then(|| titled_lines("Attacks and movement", moves, cx));
    div()
        .v_flex()
        .gap_5()
        .child(titled_lines("Dracoform", lines, cx))
        .children(moves)
        .child(stats(rules, &form, cx))
}
