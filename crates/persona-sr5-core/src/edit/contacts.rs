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
            if !allowed(rules, c, Category::Organizations, id)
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

/// Whether the contact and the character can owe each other chips: in play, but not an
/// organization, nor someone blackmailed (RF p.177-178 / SL-DE p.180-182).
pub fn has_chips(c: &Character, contact: &Contact) -> bool {
    c.career.is_some() && contact.organization.is_none() && !contact.blackmail
}

/// Whoever is blackmailed neither owes nor is owed anything.
pub fn settle_chips(contact: &mut Contact) {
    if contact.blackmail {
        contact.chips = 0;
    }
}

/// What the more a bad reputation makes it cost to improve a relationship is paid in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Surcharge {
    Karma,
    Chips,
}

/// What it costs to raise the Loyalty of a contact by 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoyaltyPrice {
    pub chips: i16,
    pub karma: u8,
    /// Spent with the contact.
    pub weeks: u8,
}

/// As many chips and weeks as the new Loyalty, 1 chip less for family; for every 2 points of
/// Notoriety above Street Cred 1 Karma or 2 chips more (RF p.176-179 / SL-DE p.180-183).
/// `None` if chips can't raise it.
pub fn loyalty_price(
    rules: &Rules,
    c: &Character,
    contact: &Contact,
    surcharge: Surcharge,
) -> Option<LoyaltyPrice> {
    if !has_chips(c, contact) || contact.loyalty >= rules.creation.loyalty_max {
        return None;
    }
    let weeks = contact.loyalty + 1;
    let infamy = c.notoriety(rules).total();
    let steps = infamy.saturating_sub(c.street_cred().total()) / 2;
    let (karma, more) = match surcharge {
        Surcharge::Karma => (steps, 0),
        Surcharge::Chips => (0, 2 * i16::from(steps)),
    };
    Some(LoyaltyPrice {
        chips: i16::from(weeks) - i16::from(contact.family) + more,
        karma,
        weeks,
    })
}

/// Spends chips to raise the Loyalty of the contact at this place by 1. Lowering it again
/// gives back what the log has for it.
pub fn improve_loyalty(
    rules: &Rules,
    c: &mut Character,
    place: usize,
    surcharge: Surcharge,
) -> Result<(), String> {
    let contact = c.contacts.get(place);
    let price = contact.and_then(|contact| loyalty_price(rules, c, contact, surcharge));
    let price = price.ok_or_else(|| tr!("Chips can't improve this relationship").to_owned())?;
    let contact = &mut c.contacts[place];
    if contact.chips < price.chips {
        return Err(tr!("It takes {n} chips", n = price.chips));
    }
    let before = contact.as_logged();
    contact.chips -= price.chips;
    contact.loyalty += 1;
    let advance = Advance::Contact {
        before: Some(before),
        after: Some(contact.as_logged()),
    };
    if let Some(career) = &mut c.career {
        career.log.push(Entry {
            karma: -i32::from(price.karma),
            chips: -i32::from(price.chips),
            advance: Some(advance),
            ..Entry::default()
        });
    }
    Ok(())
}
