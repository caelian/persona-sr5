use super::details::with_custom;
use super::*;
use std::cell::RefCell;
use std::ops::RangeInclusive;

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

/// Button that adds an organization open to the character, or one of the player's own.
fn organization_menu(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let listed = rules.organizations.iter().filter_map(|o| {
        let contact = organization_contact(rules, character, Picked::listed(&*o.id), 0)?;
        let name = display_name(rules, "organizations", &o.id);
        let karma = tr!("{karma} Karma", karma = contact.karma(rules));
        Some((format!("{name} ({karma})"), o.id.clone()))
    });
    let mut options: Vec<_> = listed.collect();
    options.sort_by_cached_key(|(name, _)| sort_key(name));
    let add = |id: String| {
        played_action(Free::Given, move |r, c| {
            let new = organization_contact(r, c, Picked::listed(&*id), 0);
            c.contacts.extend(new);
        })
    };
    let playing = character.career.is_some();
    let custom: MenuAction = Rc::new(move |_, window, cx| {
        if playing {
            let ways = [
                (tr!("Pay Karma"), InPlay::Bought),
                (tr!("Given by the gamemaster"), InPlay::Given),
            ];
            ask_organization(ways, window, cx)
        } else {
            ask_organization([(tr!("Add"), InPlay::Edited)], window, cx)
        }
    });
    let items = with_custom(options, add, custom);
    menu(
        "organization-add",
        tr!("Add organization").into(),
        items,
        cx,
    )
}

/// Asks for an organization that isn't listed and its price; a button for each of the `ways` to
/// come by it.
fn ask_organization<const N: usize>(
    ways: [(&'static str, InPlay); N],
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let read = |[name, karma]: &[String; 2], _: &App| {
        if name.is_empty() && karma.is_empty() {
            return None;
        }
        Some(read_organization(name, karma).map(|_| String::new()))
    };
    ask_fields(
        tr!("Add organization"),
        (|_, _| None, [(tr!("Name"), ""), (tr!("Karma"), "")]),
        ways.map(|(label, _)| label),
        read,
        window,
        cx,
        move |this, window, cx, button, [name, karma]| {
            let Ok(karma) = read_organization(&name, &karma) else {
                return;
            };
            edit_with_rules(this, cx, |r, c| {
                let new = organization_contact(r, c, Picked::custom(name.clone()), karma);
                c.change_in_play(r, ways[button].1, |c| c.contacts.extend(new.clone()))
            });
            this.show_names(window, cx);
        },
    );
}

/// The Karma typed for an organization, or what is wrong with it or the name.
fn read_organization(name: &str, karma: &str) -> Result<u8, String> {
    if name.is_empty() {
        return Err(tr!("It needs a name").into());
    }
    read_rating(tr!("Karma"), karma, &(0..=u8::MAX))
}

/// What ties a contact to the character: an id, the name, and where it is kept.
type Tie = (&'static str, &'static str, fn(&mut Contact) -> &mut bool);

fn tie_kinds() -> [Tie; 2] {
    [
        ("family", tr!("Family"), |c| &mut c.family),
        ("blackmail", tr!("Blackmail"), |c| &mut c.blackmail),
    ]
}

/// "Chips owed to you: 3"
pub(super) fn chips_owed(chips: i16) -> String {
    let n = chips.unsigned_abs();
    match chips {
        0 => tr!("No chips owed").into(),
        1.. => tr!("Chips owed to you: {n}", n),
        _ => tr!("Chips you owe: {n}", n),
    }
}

/// The chips the contact and the character owe each other, and what they can do for Loyalty.
fn chips(
    i: usize,
    rules: &Rules,
    character: &Character,
    contact: &Contact,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    if !has_chips(character, contact) {
        return None;
    }
    let step = |label: &'static str, by: i16, cx: &mut Context<Persona>| {
        Button::new(SharedString::from(format!("contact-{i}-chips{label}")))
            .label(label)
            .small()
            .compact()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.edit(cx, |c| {
                    if let Some(contact) = c.contacts.get_mut(i) {
                        contact.chips = contact.chips.saturating_add(by)
                    }
                })
            }))
    };
    let amount = match contact.chips {
        0 => "0".to_owned(),
        n => format!("{n:+}"),
    };
    let amount = div().w(px(32.0)).text_center().child(amount);
    let owed = chips_owed(contact.chips);
    let balance = div()
        .h_flex()
        .gap_1()
        .child(note(tr!("Chips").into(), cx))
        .child(step("-", -1, cx))
        .child(with_tooltip(format!("contact-{i}-owed"), owed, amount))
        .child(step("+", 1, cx));
    let price = |surcharge| loyalty_price(rules, character, contact, surcharge);
    let improve = price(Surcharge::Karma).map(|least| {
        let button = Button::new(SharedString::from(format!("contact-{i}-improve")))
            .label(tr!("Improve relationship…"))
            .small()
            .disabled(contact.chips < least.chips)
            .on_click(cx.listener(move |this, _, window, cx| ask_improve(this, i, window, cx)));
        let about = improvement(contact.loyalty, least);
        with_tooltip(format!("contact-{i}-improve-price"), about, button)
    });
    Some(div().h_flex().gap_2p5().child(balance).children(improve))
}

/// "Loyalty 2 → 3: 3 chips, 3 weeks with the contact"
fn improvement(loyalty: u8, price: LoyaltyPrice) -> String {
    let about = tr!(
        "Loyalty {from} → {to}: {chips} chips, {weeks} weeks with the contact",
        from = loyalty,
        to = loyalty + 1,
        chips = price.chips,
        weeks = price.weeks
    );
    match price.karma {
        0 => about,
        karma => format!("{about}, {}", tr!("{karma} Karma", karma)),
    }
}

/// Asks whether to spend chips on the Loyalty of a contact, and how to pay for a bad reputation.
fn ask_improve(this: &mut Persona, i: usize, window: &mut Window, cx: &mut Context<Persona>) {
    let (Ok(rules), Some(character)) = (&this.rules, &this.character) else {
        return;
    };
    let Some(contact) = character.contacts.get(i) else {
        return;
    };
    let price = |surcharge| loyalty_price(rules, character, contact, surcharge);
    let Some(least) = price(Surcharge::Karma) else {
        return;
    };
    let mut ways = vec![(tr!("Improve"), Surcharge::Karma, least)];
    let mut detail = Vec::new();
    if least.karma > 0 {
        detail.push(
            tr!("Your Notoriety is above your Street Cred: it costs more Karma or chips.").into(),
        );
        ways[0].0 = tr!("Pay Karma");
        ways.extend(price(Surcharge::Chips).map(|p| (tr!("Pay chips"), Surcharge::Chips, p)));
    }
    ways.retain(|(_, _, price)| contact.chips >= price.chips);
    if ways.is_empty() {
        return;
    }
    detail.extend(
        ways.iter()
            .map(|(_, _, price)| improvement(contact.loyalty, *price)),
    );
    let actions = ways.into_iter().map(|(label, surcharge, _)| {
        let improve: MenuAction = Rc::new(move |this, _, cx| {
            edit_with_rules(this, cx, |r, c| {
                // What it costs was checked before it was offered.
                let _ = improve_loyalty(r, c, i, surcharge);
            })
        });
        (label, improve)
    });
    let actions = actions.collect();
    let title = tr!("Improve the relationship?");
    ask(title, detail, actions, tr!("Cancel"), window, cx);
}

/// Menu of `all`, or none of them, by their names.
fn one_of<T: Copy + 'static>(
    id: String,
    all: &[T],
    (chosen, name): (Option<T>, fn(T) -> &'static str),
    cx: &mut Context<Persona>,
    set: impl Fn(&mut Character, Option<T>) + 'static,
) -> AnyElement {
    let options = std::iter::once(None).chain(all.iter().copied().map(Some));
    let label = |one: Option<T>| one.map_or(tr!("None"), name).to_owned();
    let options = options.map(|one| (label(one), one)).collect();
    select(id, label(chosen), options, cx, move |_, c, one| set(c, one))
}

/// What goes below the name of a contact, with its title below the role.
fn below_name(title: &'static str, content: Div, cx: &App) -> Div {
    let title = note(title.into(), cx).text_right();
    div()
        .h_flex()
        .items_start()
        .gap_2p5()
        .pb_1()
        .child(cell(ROLE).flex_none().child(title))
        .child(content)
}

/// What the contact mostly does for the character and is paid with, what ties them to each
/// other, and who owes whom.
fn ties(
    i: usize,
    rules: &Rules,
    character: &Character,
    contact: &Contact,
    cx: &mut Context<Persona>,
) -> Div {
    let services = contact_services(contact);
    let service = one_of(
        format!("contact-{i}-service"),
        services,
        (contact.service, ContactService::name),
        cx,
        move |c, service| {
            if let Some(contact) = c.contacts.get_mut(i) {
                contact.service = service
            }
        },
    );
    let payment = one_of(
        format!("contact-{i}-payment"),
        &ContactPayment::ALL,
        (contact.payment, ContactPayment::name),
        cx,
        move |c, payment| {
            if let Some(contact) = c.contacts.get_mut(i) {
                contact.payment = payment
            }
        },
    );
    let payment = div()
        .h_flex()
        .gap_2p5()
        .child(note(tr!("Payment").into(), cx))
        .child(payment);
    // Too much for one line of a narrow window.
    let row = div()
        .h_flex()
        .flex_wrap()
        .flex_1()
        .min_w_0()
        .gap_2p5()
        .child(service)
        .child(payment);
    if contact.organization.is_some() {
        // In play it may have come for free.
        let price = character.career.is_none().then(|| contact.karma(rules));
        let row = row.children(price.map(|karma| note(tr!("{karma} Karma", karma), cx)));
        return below_name(tr!("Service"), row, cx);
    }
    let row = row.children(tie_kinds().map(|(id, name, tie)| {
        let id = format!("contact-{i}-{id}");
        let mut tied = contact.clone();
        let on = *tie(&mut tied);
        *tie(&mut tied) = true;
        let karma = tied.karma(rules);
        let [connections, loyalties] = contact_ranges(rules, character, &tied);
        let fits = connections.contains(&tied.connection) && loyalties.contains(&tied.loyalty);
        *tie(&mut tied) = false;
        let more = karma - tied.karma(rules);
        let check = checkbox(id.clone(), on, cx, move |_, c, on| {
            if let Some(contact) = c.contacts.get_mut(i) {
                *tie(contact) = on;
                settle_chips(contact)
            }
        });
        let check = check.label(name).disabled(!on && !fits);
        if character.career.is_some() {
            return check.into_any_element();
        }
        let price = if on || fits {
            tr!("{karma} Karma more", karma = more)
        } else {
            tr!(
                "{karma} Karma more, but a contact costs at most {max}",
                karma = more,
                max = rules.creation.contact_karma_max
            )
        };
        with_tooltip(format!("{id}-price"), price, check).into_any_element()
    }));
    let row = row.children(chips(i, rules, character, contact, cx));
    below_name(tr!("Service"), row, cx)
}

/// The places of the contacts by name, those still without one first.
pub(super) fn contact_order(character: &Character) -> Vec<usize> {
    let contacts = character.contacts.iter().enumerate();
    let contacts = by_name(contacts, |(_, contact)| contact.name.clone());
    contacts.into_iter().map(|(i, _)| i).collect()
}

pub(super) fn contacts(
    rules: &Rules,
    character: &Character,
    (order, names, notes): (&[usize], &[Entity<InputState>], &[Entity<TextareaState>]),
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let limits = &rules.creation;
    let playing = character.career.is_some();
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
        let [connections, loyalties] = contact_ranges(rules, character, contact);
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
        let role = match &contact.organization {
            Some(organization) => div()
                .child(picked_name(rules, "organizations", organization))
                .into_any_element(),
            None => {
                let id = format!("contact-{i}-role");
                role_menu(id, rules, contact.role.as_ref(), cx, set_role)
            }
        };
        let connection = stepper(
            format!("contact-{i}-connection"),
            contact.connection,
            connections,
            cx,
            edit(|c, v| c.connection = v),
        );
        let connection = match contact.organization {
            Some(_) => {
                let bonus = tr!("Bonus dice on legwork and networking");
                with_tooltip(format!("contact-{i}-bonus"), bonus, connection).into_any_element()
            }
            None => connection.into_any_element(),
        };
        let notes = div().flex_1().min_w_0().child(Textarea::new(notes));
        let notes = below_name(tr!("Notes"), notes, cx);
        rows.push(
            div()
                .v_flex()
                .child(
                    ruled_row(cx)
                        .border_b_0()
                        .gap_2p5()
                        .child(cell(ROLE).flex_none().child(role))
                        // Narrower than elsewhere, or the row is too wide for the smallest window.
                        .child(name_input_cell(name).min_w(px(100.0)))
                        .child(cell(STEPPER).flex_none().child(connection))
                        .child(cell(STEPPER).flex_none().child(stepper(
                            format!("contact-{i}-loyalty"),
                            contact.loyalty,
                            loyalties,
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
                .child(ties(i, rules, character, contact, cx))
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
    } else if character.high_contact_karma(rules) > 0 {
        tr!(
            "Connection and Loyalty together at most {max}, except from Connection 8 up",
            max = limits.contact_karma_max
        )
    } else {
        tr!(
            "Connection and Loyalty together at most {max}",
            max = limits.contact_karma_max
        )
    };
    let add = vec![
        add.into_any_element(),
        organization_menu(rules, character, cx),
    ];
    let head = list_head(tr!("Contacts"), about, add, cx);
    magic_list(head, rows, tr!("No contacts added"), cx)
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
}

/// Asks for someone new in play, and whether Karma pays for them.
fn ask_contact(limits: (u8, u8), window: &mut Window, cx: &mut Context<Persona>) {
    // Its role and ties; the rest is typed.
    let picked = Rc::new(RefCell::new(Contact::default()));
    let (chosen, entity) = (picked.clone(), cx.entity());
    let choices = move |place, cx: &mut App| {
        if place == TYPED {
            let checks = entity.update(cx, |_, cx| {
                tie_kinds().map(|(id, name, tie)| {
                    let on = *tie(&mut chosen.borrow_mut());
                    let chosen = chosen.clone();
                    let set =
                        move |_: &mut Persona, window: &mut Window, _: &mut Context<_>, on| {
                            *tie(&mut chosen.borrow_mut()) = on;
                            window.refresh();
                        };
                    toggle(format!("contact-{id}"), on, cx, set).label(name)
                })
            });
            return Some(div().h_flex().gap_4().children(checks).into_any_element());
        }
        if place > 0 {
            return None;
        }
        let choose = {
            let chosen = chosen.clone();
            move |role: Option<Picked>| -> MenuAction {
                let chosen = chosen.clone();
                Rc::new(move |_, window, _| {
                    chosen.borrow_mut().role.clone_from(&role);
                    window.refresh();
                })
            }
        };
        let menu = entity.update(cx, |this, cx| {
            let rules = this.rules.clone().ok()?;
            let role = chosen.borrow().role.clone();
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
    let (ties, entity) = (picked.clone(), cx.entity());
    ask_fields(
        tr!("Add contact"),
        (
            choices,
            [
                (tr!("Name"), ""),
                (tr!("Connection"), "1"),
                (tr!("Loyalty"), "1"),
            ],
        ),
        [tr!("Pay Karma"), tr!("Met in play")],
        move |texts, cx| {
            let rules = entity.read(cx).rules.as_ref().ok()?;
            Some(read_contact(texts, limits, &ties.borrow()).map(|contact| {
                let karma = contact.karma(rules);
                tr!("{karma} Karma, or none if met in play", karma)
            }))
        },
        window,
        cx,
        move |this, window, cx, button, texts| {
            let Ok(contact) = read_contact(&texts, limits, &picked.borrow()) else {
                return;
            };
            let how = [InPlay::Bought, InPlay::Given][button];
            edit_with_rules(this, cx, |r, c| {
                c.change_in_play(r, how, |c| c.contacts.push(contact.clone()))
            });
            this.show_names(window, cx);
        },
    );
}

/// How many texts are typed for a new contact.
const TYPED: usize = 3;

/// The whole number typed, or the range it isn't in.
fn read_rating(what: &str, text: &str, range: &RangeInclusive<u8>) -> Result<u8, String> {
    let rating = text.parse().ok().filter(|n| range.contains(n));
    let (min, max) = (range.start(), range.end());
    rating.ok_or_else(|| tr!("{what}: from {min} to {max}", what, min, max))
}

/// The contact typed, with what is `picked` besides, or what is wrong with it.
fn read_contact(
    [name, connection, loyalty]: &[String; TYPED],
    (connection_max, loyalty_max): (u8, u8),
    picked: &Contact,
) -> Result<Contact, String> {
    Ok(Contact {
        name: name.clone(),
        connection: read_rating(tr!("Connection"), connection, &(1..=connection_max))?,
        loyalty: read_rating(tr!("Loyalty"), loyalty, &(1..=loyalty_max))?,
        ..picked.clone()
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
            let picked = Contact {
                family: true,
                ..Contact::default()
            };
            let texts = ["Fixer", connection, loyalty].map(str::to_owned);
            read_contact(&texts, (12, 6), &picked)
        };
        assert_eq!(
            read("12", "6").map(|c| (c.connection, c.loyalty, c.family)),
            Ok((12, 6, true))
        );
        for (connection, loyalty) in [("0", "1"), ("13", "1"), ("1", "7"), ("", "1"), ("x", "1")] {
            assert!(read(connection, loyalty).is_err(), "{connection} {loyalty}");
        }
    }

    #[test]
    fn an_organization_needs_a_name_and_a_price() {
        let read = |name: &str, karma: &str| read_organization(name, karma).ok();
        assert_eq!(read("Draco Foundation", "0"), Some(0));
        assert_eq!(read("Draco Foundation", "25"), Some(25));
        for (name, karma) in [
            ("", "5"),
            ("Draco Foundation", ""),
            ("Draco Foundation", "-1"),
        ] {
            assert_eq!(read(name, karma), None, "{name} {karma}");
        }
    }
}
