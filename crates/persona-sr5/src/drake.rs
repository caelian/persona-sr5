use super::*;

/// The Drake quality or the latent one: a character has one of them at most.
pub(super) fn is_dracomorphosis(rules: &Rules, id: &str) -> bool {
    id == LATENT_DRACOMORPHOSIS
        || rules
            .qualities
            .iter()
            .any(|q| q.id == id && q.drake.is_some())
}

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

/// Replaces the drake quality; a new drake takes the first type on offer.
pub(super) fn set_dracomorphosis(rules: &Rules, c: &mut Character, id: Option<&str>) {
    if id.is_some_and(|id| c.qualities.iter().any(|q| q.id == id)) {
        return;
    }
    refit(rules, c, |c| {
        c.qualities.retain(|q| !is_dracomorphosis(rules, &q.id));
        let Some(id) = id else { return };
        let first = rules
            .drake_types
            .iter()
            .find(|d| allowed(rules, c, "drake-types", &d.id));
        let drake_type = first
            .filter(|_| id != LATENT_DRACOMORPHOSIS)
            .map(|d| d.id.clone());
        c.qualities.push(QualityPick {
            id: id.into(),
            drake_type,
            ..Default::default()
        });
    });
}

/// Changes the pick of the quality `id`.
fn edit_pick(c: &mut Character, id: &str, change: impl FnOnce(&mut QualityPick)) {
    if let Some(pick) = c.qualities.iter_mut().find(|q| q.id == id) {
        change(pick);
    }
}

/// A new type drops the bought powers it can't buy.
fn set_drake_type(rules: &Rules, c: &mut Character, quality: &str, kind: &str) {
    let Some(kind) = rules.drake_types.iter().find(|d| d.id == kind) else {
        return;
    };
    edit_pick(c, quality, |pick| {
        pick.drake_type = Some(kind.id.clone());
        pick.drake_powers.retain(|id, _| {
            let power = rules.drake_powers.iter().find(|p| p.id == *id);
            power.is_some_and(|p| p.purchase_problem(kind).is_none())
        });
    });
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
        return hidden(HIDDEN_BY_ERRORS);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drake_edits() {
        let (rules, mut c) = rules_and_human();
        c.rules.books = vec!["hs".into(), "rf".into()];
        let magic = |c: &Character| c.attributes.get(&Attribute::Magic).copied();
        let ids = |c: &Character| -> Vec<_> { c.qualities.iter().map(|q| q.id.clone()).collect() };
        set_dracomorphosis(&rules, &mut c, Some(LATENT_DRACOMORPHOSIS));
        assert_eq!(
            (ids(&c), magic(&c)),
            (vec!["latent-dracomorphosis".into()], None)
        );
        assert_eq!(c.qualities[0].drake_type, None);
        set_dracomorphosis(&rules, &mut c, Some("drake"));
        assert_eq!((ids(&c), magic(&c)), (vec!["drake".into()], Some(1)));

        // Only the powers the new type can't buy go: a western drake has horns.
        let powers = ["magical-flight", "horns", "venom"];
        c.qualities[0].drake_powers = powers.map(|id| (id.into(), 1)).into();
        set_drake_type(&rules, &mut c, "drake", "western");
        assert_eq!(c.qualities[0].drake_type.as_deref(), Some("western"));
        let kept: Vec<_> = c.qualities[0].drake_powers.keys().cloned().collect();
        assert_eq!(kept, ["venom"]);

        // A drake keeps Magic without a magic type.
        let mage = Magic {
            kind: "magician".into(),
            ..Default::default()
        };
        refit(&rules, &mut c, |c| c.magic = Some(mage));
        refit(&rules, &mut c, |c| c.magic = None);
        assert_eq!(magic(&c), Some(1));
        set_dracomorphosis(&rules, &mut c, None);
        assert_eq!((ids(&c), magic(&c)), (vec![], None));
    }
}
