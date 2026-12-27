use super::*;

/// At creation Connection and Loyalty together stay within a limit, in play each within its own.
pub(super) fn contacts(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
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
            .child(div().flex_1().child(tr!("Name")))
            .child(cell(STEPPER).child(tr!("Connection")))
            .child(cell(STEPPER).child(tr!("Loyalty")))
            .child(cell(REMOVE));
        rows.push(head);
    }
    for (i, (contact, name)) in character.contacts.iter().zip(names).enumerate() {
        let edit = |f: fn(&mut Contact, u8)| {
            move |_: &Rules, c: &mut Character, v: u8| {
                if let Some(contact) = c.contacts.get_mut(i) {
                    f(contact, v)
                }
            }
        };
        rows.push(
            ruled_row(cx)
                .gap_2p5()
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
                        let remove = move |_: &Rules, c: &mut Character| drop(c.contacts.remove(i));
                        played_action(true, remove)(this, window, cx)
                    },
                ))),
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
                name: String::new(),
                connection: 1,
                loyalty: 1,
            })
        });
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
    ask_fields(
        tr!("Add contact"),
        [
            (tr!("Name"), ""),
            (tr!("Connection"), "1"),
            (tr!("Loyalty"), "1"),
        ],
        [tr!("Pay Karma"), tr!("Met in play")],
        move |texts| {
            Some(read_contact(texts, limits).map(|contact| {
                let karma = contact.karma();
                tr!("{karma} Karma, or none if met in play", karma)
            }))
        },
        window,
        cx,
        move |this, window, cx, button, texts| {
            let Ok(contact) = read_contact(&texts, limits) else {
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

#[cfg(test)]
mod tests {
    use super::*;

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
