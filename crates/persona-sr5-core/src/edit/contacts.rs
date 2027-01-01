use super::*;

/// The Connection and the Loyalty the contact can have, each beside its other rating. At
/// creation both together stay within a limit, but for those of a high Connection that Friends
/// in High Places pays for; in play each stays within its own.
pub fn contact_ranges(rules: &Rules, c: &Character, contact: &Contact) -> [RangeInclusive<u8>; 2] {
    if contact.organization.is_some() {
        return contact.organization_ranges(rules);
    }
    let limits = &rules.creation;
    let beside = |other: u8| {
        // Being family or blackmailed counts too.
        let extra =
            contact.karma(rules) - u32::from(contact.connection) - u32::from(contact.loyalty);
        let left = u32::from(limits.contact_karma_max).saturating_sub(extra + u32::from(other));
        u8::try_from(left).unwrap_or(u8::MAX).max(1)
    };
    let playing = c.career.is_some();
    let connection = match playing || c.high_contact_karma(rules) > 0 {
        true => limits.connection_max,
        false => beside(contact.loyalty),
    };
    let loyalty = match playing || c.is_high_contact(rules, contact) {
        true => limits.loyalty_max,
        false => beside(contact.connection),
    };
    [1..=connection, 1..=loyalty]
}

/// An organization as a contact, with the ratings it starts with; `None` if it isn't open to the
/// character. One that isn't listed costs Karma the player and the gamemaster agree on.
pub fn organization_contact(
    rules: &Rules,
    c: &Character,
    organization: Picked,
    karma: u8,
) -> Option<Contact> {
    let (connection, loyalty, organization_karma) = match organization.id() {
        Some(id) => {
            let listed = rules.organization(id)?;
            if !allowed(rules, c, "organizations", id)
                || !c.meets_requires(rules, listed.requires.as_ref())
            {
                return None;
            }
            (listed.connection, listed.loyalty, None)
        }
        None => (1, 1, Some(karma)),
    };
    Some(Contact {
        connection,
        loyalty,
        organization: Some(organization),
        organization_karma,
        ..Contact::default()
    })
}

/// What the contact can mostly do for the character.
pub fn contact_services(contact: &Contact) -> &'static [ContactService] {
    match contact.organization {
        Some(_) => &ContactService::OF_ORGANIZATIONS,
        None => &ContactService::ALL,
    }
}
