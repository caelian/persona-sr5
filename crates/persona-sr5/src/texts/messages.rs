use persona_sr5_core::rules::Rules;
use persona_sr5_core::tr;

/// A budget's number and what it says: ("5", "left of 25") or ("3", "over 25").
pub(crate) fn left_of(left: i64, budget: String, show: fn(u64) -> String) -> (String, String) {
    let about = if left < 0 {
        tr!("over {budget}", budget)
    } else {
        tr!("left of {budget}", budget)
    };
    (show(left.unsigned_abs()), about)
}

/// A core message with the names of the ids it quotes; what has none stays quoted.
pub(crate) fn with_names(rules: &Rules, message: &str) -> String {
    let mut shown = String::new();
    let mut rest = message;
    while let Some((before, after)) = rest.split_once('`')
        && let Some((id, after)) = after.split_once('`')
    {
        shown += before;
        shown += &name_of(rules, id).map_or(quoted(id), String::clone);
        rest = after;
    }
    shown + rest
}

/// The name of any entry: its id says what kind it is, so no two share one.
fn name_of<'a>(rules: &'a Rules, id: &str) -> Option<&'a String> {
    let book = rules.books.iter().find(|b| b.id == id).map(|b| &b.name);
    let mut categories = rules.texts["en"].keys();
    book.or_else(|| categories.find_map(|category| Some(&rules.text(*category, id)?.name)))
}

/// Text of the player's own within one of the app's.
pub(crate) fn quoted(text: &str) -> String {
    format!("\"{text}\"")
}

#[cfg(test)]
mod tests;
