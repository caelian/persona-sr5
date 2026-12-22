use super::*;

/// Connection and Loyalty together stay within the creation limit.
pub(super) fn contacts(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let max = rules.creation.contact_karma_max as u8;
    let mut page = div().v_flex().gap_1().child(
        div()
            .h_flex()
            .font_semibold()
            .child(cell(200.0).child("Name"))
            .child(cell(120.0).child("Connection"))
            .child(cell(120.0).child("Loyalty")),
    );
    for (i, (contact, name)) in character.contacts.iter().zip(names).enumerate() {
        let edit = |f: fn(&mut Contact, u8)| {
            move |_: &Rules, c: &mut Character, v: u8| {
                if let Some(contact) = c.contacts.get_mut(i) {
                    f(contact, v)
                }
            }
        };
        page = page.child(
            div()
                .h_flex()
                .child(cell(200.0).pr_2().child(Input::new(name)))
                .child(cell(120.0).child(stepper(
                    format!("contact-{i}-connection"),
                    contact.connection,
                    1..=max.saturating_sub(contact.loyalty),
                    cx,
                    edit(|c, v| c.connection = v),
                )))
                .child(cell(120.0).child(stepper(
                    format!("contact-{i}-loyalty"),
                    contact.loyalty,
                    1..=max.saturating_sub(contact.connection),
                    cx,
                    edit(|c, v| c.loyalty = v),
                )))
                .child(remove_button(
                    format!("contact-{i}-remove"),
                    cx,
                    move |this, _, cx| {
                        this.contact_names.remove(i);
                        this.edit(cx, |c| {
                            c.contacts.remove(i);
                        })
                    },
                )),
        );
    }
    page.child(add_button(
        "contact-add",
        "Add contact",
        cx,
        |this, window, cx| {
            this.contact_names
                .push(row_input(String::new(), CONTACT_NAME, window, cx));
            this.edit(cx, |c| {
                c.contacts.push(Contact {
                    name: String::new(),
                    connection: 1,
                    loyalty: 1,
                })
            });
        },
    ))
}

pub(super) const CONTACT_NAME: RowList = (
    |p| &p.contact_names,
    |c, i, value| {
        if let Some(k) = c.contacts.get_mut(i) {
            k.name = value
        }
    },
);
