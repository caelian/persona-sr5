use super::details::with_custom;
use super::*;
use std::cell::RefCell;

/// Menu of the listed roles, whatever book they are in, with one for own text.
fn role_menu(
    id: String,
    rules: &Rules,
    role: Option<&Picked>,
    cx: &mut Context<Persona>,
    set: impl Fn(Option<Picked>) -> MenuAction + Clone + 'static,
) -> AnyElement {
    let listed = rules.contact_roles.iter();
    let mut options: Vec<_> = listed
        .map(|r| (display_name(rules, "contact-roles", &r.id), r.id.clone()))
        .collect();
    options.sort_by_cached_key(|(name, _)| sort_key(name));
    let custom: MenuAction = {
        let set = set.clone();
        Rc::new(move |_, window, cx| {
            let set = set.clone();
            let apply = move |this: &mut Persona,
                              window: &mut Window,
                              cx: &mut Context<_>,
                              text: String| {
                set(Some(Picked::custom(text)))(this, window, cx)
            };
            ask_in(tr!("Role"), "", tr!("Apply"), |_| None, window, cx, apply)
        })
    };
    let mut items = with_custom(options, |id| set(Some(Picked::listed(id))), custom);
    if role.is_some() {
        items.insert(0, (tr!("None").into(), set(None)));
    }
    let label = role.map(|role| picked_name(rules, "contact-roles", role));
    menu(id, label.unwrap_or_else(|| tr!("None").into()), items, cx)
}

/// The places of the contacts by name, those still without one first.
pub(super) fn contact_order(character: &Character) -> Vec<usize> {
    let contacts = character.contacts.iter().enumerate();
    let contacts = by_name(contacts, |(_, contact)| contact.name.clone());
    contacts.into_iter().map(|(i, _)| i).collect()
}

/// At creation Connection and Loyalty together stay within a limit, in play each within its own.
pub(super) fn contacts(
    rules: &Rules,
    character: &Character,
    (order, names, notes): (&[usize], &[Entity<InputState>], &[Entity<TextareaState>]),
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let limits = &rules.creation;
    let playing = character.career.is_some();
    let sum = limits.contact_karma_max as u8;
    // The most of one rating beside the other.
    let max = |most: u8, other: u8| {
        if playing {
            most
        } else {
            sum.saturating_sub(other)
        }
    };
    let mut rows = Vec::new();
    if !character.contacts.is_empty() {
        let head = head_row(cx)
            .gap_2p5()
            .child(cell(ROLE).child(tr!("Role")))
            .child(div().flex_1().child(tr!("Name")))
            .child(cell(STEPPER).child(tr!("Connection")))
            .child(cell(STEPPER).child(tr!("Loyalty")))
            .child(cell(REMOVE));
        rows.push(head);
    }
    for &i in order {
        let row = (character.contacts.get(i), names.get(i), notes.get(i));
        let (Some(contact), Some(name), Some(notes)) = row else {
            continue;
        };
        let edit = |f: fn(&mut Contact, u8)| {
            move |_: &Rules, c: &mut Character, v: u8| {
                if let Some(contact) = c.contacts.get_mut(i) {
                    f(contact, v)
                }
            }
        };
        let set_role = move |role: Option<Picked>| {
            rules_action(move |_, c| {
                if let Some(contact) = c.contacts.get_mut(i) {
                    contact.role.clone_from(&role)
                }
            })
        };
        let role = contact.role.as_ref();
        let role = role_menu(format!("contact-{i}-role"), rules, role, cx, set_role);
        // Below the name.
        let notes = div()
            .h_flex()
            .items_start()
            .gap_2p5()
            .pb_1()
            .child(
                cell(ROLE)
                    .flex_none()
                    .child(note(tr!("Notes").into(), cx).text_right()),
            )
            .child(div().flex_1().min_w_0().child(Textarea::new(notes)));
        rows.push(
            div()
                .v_flex()
                .child(
                    ruled_row(cx)
                        .border_b_0()
                        .gap_2p5()
                        .child(cell(ROLE).flex_none().child(role))
                        .child(name_input_cell(name))
                        .child(cell(STEPPER).flex_none().child(stepper(
                            format!("contact-{i}-connection"),
                            contact.connection,
                            1..=max(limits.connection_max, contact.loyalty),
                            cx,
                            edit(|c, v| c.connection = v),
                        )))
                        .child(cell(STEPPER).flex_none().child(stepper(
                            format!("contact-{i}-loyalty"),
                            contact.loyalty,
                            1..=max(limits.loyalty_max, contact.connection),
                            cx,
                            edit(|c, v| c.loyalty = v),
                        )))
                        .child(cell(REMOVE).flex_none().child(remove_button(
                            format!("contact-{i}-remove"),
                            cx,
                            move |this, window, cx| {
                                let remove =
                                    move |_: &Rules, c: &mut Character| drop(c.contacts.remove(i));
                                played_action(Free::Lost, remove)(this, window, cx)
                            },
                        ))),
                )
                .child(notes)
                .border_b_1()
                .border_color(cx.theme().border),
        );
    }
    let label = if playing {
        tr!("Add contact…")
    } else {
        tr!("Add contact")
    };
    let most = (limits.connection_max, limits.loyalty_max);
    let add = add_button("contact-add", label, cx, move |this, window, cx| {
        if playing {
            return ask_contact(most, window, cx);
        }
        this.contact_names
            .push(new_row_input(CONTACT_NAME, window, cx));
        this.edit(cx, |c| {
            c.contacts.push(Contact {
                connection: 1,
                loyalty: 1,
                ..Contact::default()
            })
        });
        this.show_names(window, cx);
    });
    let about = if playing {
        tr!(
            "Connection at most {connection}, Loyalty at most {loyalty}",
            connection = limits.connection_max,
            loyalty = limits.loyalty_max
        )
    } else {
        tr!("Connection and Loyalty together at most {max}", max = sum)
    };
    let head = list_head(tr!("Contacts"), about, vec![add.into_any_element()], cx);
    magic_list(head, rows, tr!("No contacts added"), cx)
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
}

/// Asks for someone new in play, and whether Karma pays for them.
fn ask_contact(limits: (u8, u8), window: &mut Window, cx: &mut Context<Persona>) {
    let role = Rc::new(RefCell::new(None));
    let (chosen, entity) = (role.clone(), cx.entity());
    let role_field = move |place, cx: &mut App| {
        if place > 0 {
            return None;
        }
        let choose = {
            let chosen = chosen.clone();
            move |role: Option<Picked>| -> MenuAction {
                let chosen = chosen.clone();
                Rc::new(move |_, window, _| {
                    chosen.borrow_mut().clone_from(&role);
                    window.refresh();
                })
            }
        };
        let menu = entity.update(cx, |this, cx| {
            let rules = this.rules.clone().ok()?;
            let role = chosen.borrow().clone();
            Some(role_menu(
                "contact-role".into(),
                &rules,
                role.as_ref(),
                cx,
                choose,
            ))
        })?;
        Some(field(tr!("Role"), menu, cx).into_any_element())
    };
    ask_fields(
        tr!("Add contact"),
        (
            role_field,
            [
                (tr!("Name"), ""),
                (tr!("Connection"), "1"),
                (tr!("Loyalty"), "1"),
            ],
        ),
        [tr!("Pay Karma"), tr!("Met in play")],
        move |texts, _| {
            Some(read_contact(texts, limits).map(|contact| {
                let karma = contact.karma();
                tr!("{karma} Karma, or none if met in play", karma)
            }))
        },
        window,
        cx,
        move |this, window, cx, button, texts| {
            let Ok(mut contact) = read_contact(&texts, limits) else {
                return;
            };
            contact.role.clone_from(&role.borrow());
            let how = [InPlay::Bought, InPlay::Given][button];
            edit_with_rules(this, cx, |r, c| {
                c.change_in_play(r, how, |c| c.contacts.push(contact.clone()))
            });
            this.show_names(window, cx);
        },
    );
}

/// The contact typed, or what is wrong with it.
fn read_contact(
    [name, connection, loyalty]: &[String; 3],
    (connection_max, loyalty_max): (u8, u8),
) -> Result<Contact, String> {
    let rating = |what: &'static str, text: &str, max: u8| {
        let rating = text.parse().ok().filter(|n| (1..=max).contains(n));
        rating.ok_or_else(|| tr!("{what}: from 1 to {max}", what, max))
    };
    Ok(Contact {
        name: name.clone(),
        connection: rating(tr!("Connection"), connection, connection_max)?,
        loyalty: rating(tr!("Loyalty"), loyalty, loyalty_max)?,
        role: None,
        notes: String::new(),
    })
}

pub(super) const CONTACT_NAME: RowList = (
    |p| &p.contact_names,
    |c, i, value| {
        if let Some(k) = c.contacts.get_mut(i) {
            k.name = value
        }
    },
);

pub(super) const CONTACT_NOTES: RowList<TextareaState> = (
    |p| &p.contact_notes,
    |c, i, value| {
        if let Some(k) = c.contacts.get_mut(i) {
            k.notes = value
        }
    },
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contacts_go_by_name() {
        let (_, mut c) = rules_and_human();
        c.contacts = ["Zoë", "Änne", "", "bob"]
            .map(|name| Contact {
                name: name.into(),
                ..Contact::default()
            })
            .into();
        assert_eq!(contact_order(&c), [2, 1, 3, 0]);
    }

    #[test]
    fn a_contact_is_read_within_the_scale() {
        let read = |connection: &str, loyalty: &str| {
            read_contact(&["Fixer", connection, loyalty].map(str::to_owned), (12, 6))
        };
        assert_eq!(read("12", "6").map(|c| c.karma()), Ok(18));
        for (connection, loyalty) in [("0", "1"), ("13", "1"), ("1", "7"), ("", "1"), ("x", "1")] {
            assert!(read(connection, loyalty).is_err(), "{connection} {loyalty}");
        }
    }
}
