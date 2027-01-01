use super::*;

/// The edits of contacts and organizations.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::AddContact {
            role,
            name,
            connection,
            loyalty,
            notes,
            ..
        } => {
            let new = Contact {
                role: some_role(role),
                name: name.clone(),
                connection: *connection,
                loyalty: *loyalty,
                notes: notes.clone(),
                ..Contact::default()
            };
            check_contact(rules, c, &new)?;
            c.contacts.push(new);
        }
        Edit::AddOrganization {
            organization,
            karma,
            name,
            ..
        } => {
            if organization.stored().is_empty() {
                return Err("the organization needs a name".into());
            }
            if organization.id().is_some() && *karma > 0 {
                return Err("a listed organization has its own price".into());
            }
            let new = edit::organization_contact(rules, c, organization.clone(), *karma);
            let new = new.ok_or_else(|| {
                let id = organization.stored();
                format!("`{id}` is not in organizations, or not open to the character")
            })?;
            c.contacts.push(Contact {
                name: name.clone(),
                ..new
            });
        }
        Edit::SetContact {
            contact: place,
            role,
            name,
            connection,
            loyalty,
            service,
            family,
            blackmail,
            payment,
            chips,
            notes,
        } => {
            let old = at(&c.contacts, *place, "contact")?;
            let mut new = Contact {
                role: match role {
                    Some(_) => some_role(role),
                    None => old.role.clone(),
                },
                name: name.as_ref().unwrap_or(&old.name).clone(),
                connection: connection.unwrap_or(old.connection),
                loyalty: loyalty.unwrap_or(old.loyalty),
                notes: notes.as_ref().unwrap_or(&old.notes).clone(),
                service: service.or(old.service),
                family: family.unwrap_or(old.family),
                blackmail: blackmail.unwrap_or(old.blackmail),
                payment: payment.or(old.payment),
                chips: chips.unwrap_or(old.chips),
                ..old.clone()
            };
            if chips.is_none() {
                edit::settle_chips(&mut new);
            }
            check_contact(rules, c, &new)?;
            c.contacts[*place] = new;
        }
        Edit::ImproveLoyalty { contact, surcharge } => {
            career_of(c)?;
            at(&c.contacts, *contact, "contact")?;
            edit::improve_loyalty(rules, c, *contact, *surcharge)?;
        }
        Edit::RemoveContact { contact, .. } => {
            at(&c.contacts, *contact, "contact")?;
            c.contacts.remove(*contact);
        }
        _ => unreachable!("only called for the edits of contacts and organizations"),
    }
    Ok(())
}

/// Own text that is empty stands for none.
fn some_role(role: &Option<Picked>) -> Option<Picked> {
    role.clone().filter(|role| !role.stored().is_empty())
}

fn check_contact(rules: &Rules, c: &Character, contact: &Contact) -> Result<(), String> {
    if let Some(id) = contact.role.as_ref().and_then(Picked::id) {
        known(rules, Category::ContactRoles, id)?;
    }
    if contact.organization.is_some()
        && (contact.role.is_some() || contact.family || contact.blackmail)
    {
        return Err("an organization has no role, and is neither family nor blackmailed".into());
    }
    if let Some(service) = contact.service
        && !edit::contact_services(contact).contains(&service)
    {
        return Err("an organization only helps with legwork and networking".into());
    }
    if contact.chips != 0 && !edit::has_chips(c, contact) {
        return Err("chips are for play, without organizations and those blackmailed".into());
    }
    let [connections, loyalties] = edit::contact_ranges(rules, c, contact);
    within("connection", contact.connection, connections)?;
    within("loyalty", contact.loyalty, loyalties)
}
