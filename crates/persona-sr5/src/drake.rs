use super::*;

/// The choice of both drake qualities, while an allowed book offers one.
pub(super) fn dracomorphosis_chooser(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let set = |r: &Rules, c: &mut Character, id: &str| set_dracomorphosis(r, c, Some(id));
    let offers: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| is_dracomorphosis(rules, &q.id))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .map(|q| {
            let problem = dracomorphosis_problem(rules, character, q);
            let karma = tr!("{karma} Karma", karma = q.karma.unwrap_or(0));
            Offer {
                note: problem.map_or(karma, str::to_owned),
                problem: problem.map(str::to_owned),
                ..offer(
                    Free::Never,
                    rules,
                    "qualities",
                    &q.id,
                    set,
                    dracomorphosis_entry,
                )
            }
        })
        .collect();
    let mut picks = character.qualities.iter();
    let current = picks.find(|q| is_dracomorphosis(rules, &q.id));
    // Listed while set, so the report's error can be cleared.
    if offers.is_empty() && current.is_none() {
        return None;
    }
    let chosen = current.map(|q| display_name(rules, "qualities", &q.id));
    let clear = rules_action(|r, c| set_dracomorphosis(r, c, None));
    Some(chooser("dracomorphosis", chosen, offers, Some(clear), cx))
}

/// Why the character can't pick the drake quality.
fn dracomorphosis_problem(
    rules: &Rules,
    character: &Character,
    quality: &Quality,
) -> Option<&'static str> {
    // Each excludes the other, but picking one replaces it.
    let mut without = character.clone();
    without
        .qualities
        .retain(|q| !is_dracomorphosis(rules, &q.id));
    let open = without.meets_requires(rules, quality.requires.as_ref());
    // The only requirement left.
    (!open).then_some(tr!("Not for technomancers"))
}

fn dracomorphosis_entry<'a>(rules: &'a Rules, _: &Character, id: &str) -> Option<Entry<'a>> {
    let quality = rules.qualities.iter().find(|q| q.id == id)?;
    let pick = QualityPick {
        id: id.into(),
        ..Default::default()
    };
    let mut cost = vec![(tr!("Karma").into(), quality.karma.unwrap_or(0).to_string())];
    let mut effects = effect_lines(rules, &quality.effects, Source::Quality(&pick), &[]);
    if let Some(drake) = &quality.drake {
        let element = display_name(rules, "elements", &drake.element);
        cost.push((
            tr!("Another element than {element}", element),
            tr!("{karma} Karma", karma = drake.element_karma),
        ));
        cost.push((
            tr!("Part of it may be owed, no shifting until paid").into(),
            String::new(),
        ));
        effects.push((
            tr!("Magic without a magic type").into(),
            drake.magic.to_string(),
        ));
        effects.push((tr!("Shifts into a dracoform").into(), String::new()));
    }
    Some(Entry {
        category: "qualities",
        id: &quality.id,
        sections: vec![section(tr!("Cost"), cost), section(tr!("Effects"), effects)],
        unmodelled: quality.unmodelled,
    })
}

fn drake_type_chooser(
    rules: &Rules,
    character: &Character,
    pick: &QualityPick,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let types = rules.drake_types.iter();
    let types = types.filter(|d| allowed(rules, character, "drake-types", &d.id));
    let offers = types.map(|d| {
        let quality = pick.id.clone();
        let set = move |r: &Rules, c: &mut Character, id: &str| set_drake_type(r, c, &quality, id);
        offer(
            Free::Never,
            rules,
            "drake-types",
            &d.id,
            set,
            drake_type_entry,
        )
    });
    let kind = pick.drake_type.as_ref();
    let chosen = kind.map(|id| display_name(rules, "drake-types", id));
    chooser("drake-type", chosen, offers.collect(), None, cx)
}

fn drake_type_entry<'a>(rules: &'a Rules, _: &Character, id: &str) -> Option<Entry<'a>> {
    let kind = rules.drake_types.iter().find(|d| d.id == id)?;
    let name = |power: &DrakePower| display_name(rules, "drake-powers", &power.id);
    let attributes = kind.attributes.iter();
    let attributes = attributes.map(|(a, by)| (attribute_name(*a).to_owned(), format!("+{by}")));
    let powers = kind.powers.iter();
    let powers = powers.filter_map(|id| rules.drake_powers.iter().find(|p| p.id == *id));
    // Those open to every type don't tell them apart.
    let buys = rules.drake_powers.iter();
    let buys = buys.filter(|p| !p.types.is_empty() && p.purchase_problem(kind).is_none());
    let buys = buys.map(|p| (name(p), tr!("{karma} Karma", karma = p.karma.unwrap_or(0))));
    Some(Entry {
        category: "drake-types",
        id: &kind.id,
        sections: vec![
            section(tr!("Attributes in dracoform"), attributes.collect()),
            section(
                tr!("Powers"),
                powers.map(|p| power_line(rules, p, name(p))).collect(),
            ),
            section(tr!("Can buy in play, unlike some types"), buys.collect()),
        ],
        unmodelled: false,
    })
}

/// "Natural Weapon (Claws): STR + 1P, AP -1", or "Vestigial Wings (Jumping)" and "+2 dice".
fn power_line(rules: &Rules, power: &DrakePower, name: String) -> (String, String) {
    if let Some(DrakeAttack::Natural { damage, ap, reach }) = power.attack {
        let attack = attack_text(&tr!("STR + {damage}", damage), ap.into(), reach.into());
        return (format!("{name}: {attack}"), String::new());
    }
    let source = Source::entry("drake-powers", &power.id);
    let bonus = power
        .effects
        .iter()
        .find_map(|e| SourceBonus::of(e, source));
    let Some(bonus) = bonus else {
        return (name, String::new());
    };
    let (label, by) = bonus_text(rules, &bonus);
    match bonus.to {
        // The power is named after it.
        BonusTo::Stat(_) => (name, by),
        _ => (format!("{name}: {label}"), by),
    }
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
    let kinds = drake_type_chooser(rules, character, pick, cx);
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

    let elements = rules
        .elements
        .iter()
        .filter(|e| e.id == drake.element || allowed(rules, character, "elements", &e.id))
        .map(|e| {
            let own = e.id == drake.element;
            let mut label = display_name(rules, "elements", &e.id);
            if !own {
                label += &tr!(" ({karma} Karma)", karma = drake.element_karma);
            }
            (label, (!own).then(|| e.id.clone()))
        })
        .collect();
    let element = drake_element(rules, pick, drake);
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
        .child(heading(tr!("Drake"), cx).text_base())
        .child(field(tr!("Drake type"), kinds, cx))
        .child(field(tr!("Karma owed (of {price})", price), owed, cx))
        .child(field(tr!("Elemental Attack"), elements, cx));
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
        .map(|id| {
            let row = ruled_row(cx).child(name_cell(name(id), String::new(), false, cx));
            (name(id), row)
        })
        .collect();
    for (id, &times) in &pick.drake_powers {
        let label = name(id);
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
        rows.push((label, row.child(cell(REMOVE).flex_none().child(remove))));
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
                note: tr!("{karma} Karma", karma = p.karma.unwrap_or(0)),
                about: source_text(rules, "drake-powers", &p.id)
                    .into_iter()
                    .collect(),
                ..Offer::new(name(&p.id), Pick::Add(add))
            }
        })
        .collect();
    let add = picker("drake-power-add", tr!("Add power"), offers, cx);
    let head = list_head(
        tr!("Drake powers"),
        String::new(),
        add.into_iter().collect(),
        cx,
    );
    let rows = rows_by_name(rows).collect();
    magic_list(head, rows, tr!("No powers without a drake type"), cx).child(
        muted(
            tr!("More powers are only bought in play, not at creation."),
            cx,
        )
        .pt_2(),
    )
}

/// Attributes, attacks, movement and derived values while shifted.
fn dracoform(rules: &Rules, character: &Character, element: &str, cx: &App) -> Div {
    let hidden = |why| {
        let title = heading(tr!("Dracoform"), cx).text_base();
        div().v_flex().gap_1().child(title).child(muted(why, cx))
    };
    // The values assume valid references.
    if !character.check(rules).is_empty() {
        return hidden(tr!(
            "Shown once the errors under {list} are fixed.",
            list = quoted(tr!("To fix"))
        ));
    }
    let Some(form) = character.dracoform(rules) else {
        return hidden(tr!("No shifting while Karma is owed or without Magic.").to_owned());
    };
    let text = |(label, value): (String, String)| (label, value.into_any_element());
    let mut lines = vec![text(shift_text(rules, &form))];
    lines.extend(NATURAL.map(|attribute| {
        let (own, shifted) = (
            character.attribute(rules, attribute),
            form.attribute(rules, attribute),
        );
        let value = if own == shifted {
            own.to_string()
        } else {
            tr!("{shifted} (from {own})", shifted, own)
        };
        text((attribute_name(attribute).to_owned(), value))
    }));
    let moves = drake_moves(rules, &form, element).into_iter();
    let moves: Vec<_> = moves.map(text).collect();
    let moves = (!moves.is_empty()).then(|| titled_lines(tr!("Attacks and movement"), moves, cx));
    div()
        .v_flex()
        .gap_5()
        .child(titled_lines(tr!("Dracoform"), lines, cx))
        .children(moves)
        .child(stats(rules, &form, cx))
}

/// The element of the dracoform's Elemental Attack.
pub(super) fn drake_element(rules: &Rules, pick: &QualityPick, drake: &Drake) -> String {
    let element = pick.element.as_ref().unwrap_or(&drake.element);
    display_name(rules, "elements", element)
}

/// What shifting takes and how long it lasts.
pub(super) fn shift_text(rules: &Rules, form: &Character) -> (String, String) {
    let lasts = form
        .shift_turns(rules)
        .map_or(tr!("no limit").into(), |turns| {
            tr!("{turns} Combat Turns, then 2S unresisted per turn", turns)
        });
    (tr!("Shift (Complex Action)").into(), lasts)
}

/// The attacks and the movement of the dracoform `form`.
pub(super) fn drake_moves(rules: &Rules, form: &Character, element: &str) -> Vec<(String, String)> {
    let name = |id: &str| display_name(rules, "drake-powers", id);
    let mut moves = Vec::new();
    for attack in form.drake_attacks(rules) {
        let power = rules.drake_powers.iter().find(|p| p.id == attack.power);
        let elemental = power.is_some_and(|p| matches!(p.attack, Some(DrakeAttack::Elemental)));
        let mut value = attack_text(&attack.damage.to_string(), attack.ap, attack.reach.into());
        if elemental {
            value += &format!(", {element}");
        }
        moves.push((name(attack.power), value));
    }
    let agility = u16::from(form.attribute(rules, Attribute::Agility));
    for (power, _) in form.drake_powers(rules) {
        if let Some(m) = &power.movement {
            let [walk, run] = [m.walk, m.run].map(|by| agility * u16::from(by));
            let value = tr!(
                "{walk} / {run} m, +{sprint} m per Sprint hit",
                walk,
                run,
                sprint = m.sprint
            );
            moves.push((name(&power.id), value));
        }
    }
    moves
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drake_type_tells_its_dracoform() {
        let (rules, c) = rules_and_human();
        let entry = |id| drake_type_entry(&rules, &c, id).unwrap();
        let feathered = entry("drake-type/feathered");
        assert_eq!(lines(&feathered, "Attributes in dracoform").len(), 5);
        let powers = lines(&feathered, "Powers");
        assert!(powers.contains(&"Hardened Armor: +2".into()), "{powers:?}");
        assert!(powers.contains(&"Natural Weapon (Tail): STR + 3P, AP -1, Reach +1: ".into()));
        let jumping = |p: &String| p.starts_with("Vestigial Wings: Gymnastics tests to jump");
        assert!(powers.iter().any(jumping));
        let sea = entry("drake-type/sea");
        let buys = lines(&sea, "Can buy in play, unlike some types");
        assert_eq!(buys, ["Adaptive Coloration: 9 Karma"]);
    }

    #[test]
    fn only_technomancers_cannot_be_drakes() {
        let (rules, mut c) = rules_and_human();
        let blocked = |c: &Character| {
            ["quality/drake", "quality/latent-dracomorphosis"].map(|id| {
                let quality = rules.qualities.iter().find(|q| q.id == id).unwrap();
                dracomorphosis_problem(&rules, c, quality).is_some()
            })
        };
        set_dracomorphosis(&rules, &mut c, Some("quality/latent-dracomorphosis"));
        for kind in std::iter::once(None).chain(rules.magic_types.iter().map(|t| Some(&t.id))) {
            set_magic_type(&rules, &mut c, kind.cloned());
            let technomancer = kind.is_some_and(|k| k == "magic-type/technomancer");
            assert_eq!(blocked(&c), [technomancer, false], "{kind:?}");
        }
    }

    #[test]
    fn a_drake_tells_its_cost() {
        let (rules, c) = rules_and_human();
        let drake = dracomorphosis_entry(&rules, &c, "quality/drake").unwrap();
        assert_eq!(lines(&drake, "Cost")[0], "Karma: 75");
        assert!(lines(&drake, "Effects")[0].ends_with(": granted"));
        let latent = dracomorphosis_entry(&rules, &c, "quality/latent-dracomorphosis").unwrap();
        assert_eq!(lines(&latent, "Cost"), ["Karma: 5"]);
    }
}
