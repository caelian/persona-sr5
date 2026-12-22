use super::*;

/// The Drake quality or the latent one: a character has one of them at most.
fn is_dracomorphosis(rules: &Rules, id: &str) -> bool {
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
    let mut items: Vec<(String, MenuAction)> = rules
        .qualities
        .iter()
        .filter(|q| is_dracomorphosis(rules, &q.id))
        .filter(|q| without.meets_requires(rules, q.requires.as_ref()))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .map(|q| {
            let id = q.id.clone();
            let action = rules_action(move |r, c| set_dracomorphosis(r, c, Some(&id)));
            (name(&q.id), action)
        })
        .collect();
    let current = character
        .qualities
        .iter()
        .find(|q| is_dracomorphosis(rules, &q.id));
    // Listed while set, so the report's error can be cleared.
    if items.is_empty() && current.is_none() {
        return None;
    }
    let none = rules_action(|r, c| set_dracomorphosis(r, c, None));
    items.insert(0, ("None".into(), none));
    let label = current.map_or("None".to_string(), |q| name(&q.id));
    Some(menu("dracomorphosis", label, items, cx))
}

/// Replaces the drake quality; a new drake takes the first type on offer.
fn set_dracomorphosis(rules: &Rules, c: &mut Character, id: Option<&str>) {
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
    let owed = (0..=u8::try_from(price).unwrap_or(u8::MAX))
        .map(|n| (n.to_string(), n))
        .collect();
    let id = quality.clone();
    let owed = select(
        "drake-owed",
        pick.owed.to_string(),
        owed,
        cx,
        move |c, owed| edit_pick(c, &id, |pick| pick.owed = owed),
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
        move |c, element| edit_pick(c, &id, |pick| pick.element = element),
    );

    let choices = DescriptionList::new()
        .columns(1)
        .item("Drake type", menu("drake-type", kind, types, cx), 1)
        .item(format!("Karma owed (of {price})"), owed, 1)
        .item("Elemental Attack", elements, 1);
    div()
        .v_flex()
        .gap_4()
        .child(choices)
        .child(power_list(rules, character, pick, cx))
        .child(dracoform(rules, character, &element))
}

/// The type's powers, the bought ones with Remove, and an "Add power" menu of the
/// others the type can buy.
fn power_list(
    rules: &Rules,
    character: &Character,
    pick: &QualityPick,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "drake-powers", id);
    let mut section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Drake powers"));
    let kind = character.drake_type(rules);
    for id in kind.into_iter().flat_map(|k| &k.powers) {
        section = section.child(name(id));
    }
    section = section.child(
        div()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child("More powers are only bought in play, not at creation."),
    );
    for (id, &times) in &pick.drake_powers {
        let mut count = cell(120.0);
        let label = name(id);
        let power = rules.drake_powers.iter().find(|p| p.id == *id);
        if let Some(power) = power.filter(|p| p.per_magic) {
            let (quality, id) = (pick.id.clone(), id.clone());
            let max = character.drake_power_max(power);
            count = count.child(stepper(
                format!("{id}-times"),
                times,
                1..=max,
                cx,
                move |c, times| {
                    edit_pick(c, &quality, |pick| {
                        pick.drake_powers.insert(id.clone(), times);
                    })
                },
            ));
        }
        let (quality, id) = (pick.id.clone(), id.clone());
        let row = div().h_flex().child(cell(300.0).child(label)).child(count);
        section = section.child(row.child(remove_button(
            format!("{id}-remove"),
            cx,
            move |this, cx| {
                this.edit(cx, |c| {
                    edit_pick(c, &quality, |pick| {
                        pick.drake_powers.remove(&id);
                    })
                })
            },
        )));
    }
    let offers: Vec<_> = rules
        .drake_powers
        .iter()
        .filter(|p| kind.is_some_and(|k| p.purchase_problem(k).is_none()))
        .filter(|p| !pick.drake_powers.contains_key(&p.id))
        .filter(|p| allowed(rules, character, "drake-powers", &p.id))
        .map(|p| {
            let label = format!("{} ({} Karma)", name(&p.id), p.karma.unwrap_or(0));
            (label, p.id.clone())
        })
        .collect();
    if offers.is_empty() {
        return section;
    }
    let quality = pick.id.clone();
    let add = select(
        "drake-power-add",
        "Add power".into(),
        offers,
        cx,
        move |c, id| {
            edit_pick(c, &quality, |pick| {
                pick.drake_powers.insert(id, 1);
            })
        },
    );
    section.child(div().h_flex().child(add))
}

/// Attributes, attacks, movement and derived values while shifted.
fn dracoform(rules: &Rules, character: &Character, element: &str) -> Div {
    let section = div()
        .v_flex()
        .gap_1()
        .child(div().font_semibold().child("Dracoform"));
    // The values assume valid references.
    if !character.check(rules).is_empty() {
        return section.child("Shown once the errors on the Overview are fixed.");
    }
    let Some(form) = character.dracoform(rules) else {
        return section.child("No shifting while Karma is owed or without Magic.");
    };
    let name = |id: &str| display_name(rules, "drake-powers", id);
    let lasts = form.shift_turns(rules).map_or("no limit".into(), |turns| {
        format!("{turns} Combat Turns, then 2S unresisted per turn")
    });
    let mut list = DescriptionList::new()
        .columns(3)
        .item("Shift (Complex Action)", lasts, 3);
    for attribute in NATURAL {
        let (own, shifted) = (
            character.attribute(rules, attribute),
            form.attribute(rules, attribute),
        );
        let value = if own == shifted {
            own.to_string()
        } else {
            format!("{shifted} (from {own})")
        };
        list = list.item(format!("{attribute:?}"), value, 1);
    }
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
        list = list.item(name(attack.power), value, 3);
    }
    let agility = u16::from(form.attribute(rules, Attribute::Agility));
    for (power, _) in form.drake_powers(rules) {
        if let Some(m) = &power.movement {
            let [walk, run] = [m.walk, m.run].map(|by| agility * u16::from(by));
            let value = format!("{walk} / {run} m, +{} m per Sprint hit", m.sprint);
            list = list.item(name(&power.id), value, 3);
        }
    }
    section.gap_4().child(list).child(stats(rules, &form))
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
