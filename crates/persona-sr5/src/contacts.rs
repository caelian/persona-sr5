use super::*;

/// Connection and Loyalty together stay within the creation limit.
pub(super) fn contacts(
    rules: &Rules,
    character: &Character,
    names: &[Entity<InputState>],
    cx: &mut Context<Persona>,
) -> impl IntoElement {
    let max = rules.creation.contact_karma_max as u8;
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
                    1..=max.saturating_sub(contact.loyalty),
                    cx,
                    edit(|c, v| c.connection = v),
                )))
                .child(cell(STEPPER).flex_none().child(stepper(
                    format!("contact-{i}-loyalty"),
                    contact.loyalty,
                    1..=max.saturating_sub(contact.connection),
                    cx,
                    edit(|c, v| c.loyalty = v),
                )))
                .child(cell(REMOVE).flex_none().child(remove_button(
                    format!("contact-{i}-remove"),
                    cx,
                    move |this, _, cx| {
                        this.contact_names.remove(i);
                        this.edit(cx, |c| {
                            c.contacts.remove(i);
                        })
                    },
                ))),
        );
    }
    let add = add_button("contact-add", tr!("Add contact"), cx, |this, window, cx| {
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
    let about = tr!("Connection and Loyalty together at most {max}", max);
    let head = list_head(tr!("Contacts"), about, vec![add.into_any_element()], cx);
    magic_list(head, rows, tr!("No contacts added"), cx)
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
}

pub(super) const CONTACT_NAME: RowList = (
    |p| &p.contact_names,
    |c, i, value| {
        if let Some(k) = c.contacts.get_mut(i) {
            k.name = value
        }
    },
);
