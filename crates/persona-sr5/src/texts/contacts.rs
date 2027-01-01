use persona_sr5_core::tr;

/// "Chips owed to you: 3"
pub(crate) fn chips_owed(chips: i16) -> String {
    let n = chips.unsigned_abs();
    match chips {
        0 => tr!("No chips owed").into(),
        1.. => tr!("Chips owed to you: {n}", n),
        _ => tr!("Chips you owe: {n}", n),
    }
}
