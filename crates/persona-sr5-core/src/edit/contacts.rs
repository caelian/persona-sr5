use super::*;

/// The Connection and the Loyalty the contact can have, each beside its other rating. At
/// creation both together stay within a limit, but for those of a high Connection that Friends
/// in High Places pays for; in play each stays within its own.
pub fn contact_ranges(rules: &Rules, c: &Character, contact: &Contact) -> [RangeInclusive<u8>; 2] {
    let limits = &rules.creation;
    let beside = |other: u8| {
        let left = limits.contact_karma_max.saturating_sub(other.into());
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
