use super::*;

/// The edits of allowed books, house rules and the creation method.
pub fn make(
    rules: &Rules,
    profiles: &Result<Profiles, String>,
    c: &mut Character,
    edit: &Edit,
) -> Result<(), String> {
    match edit {
        Edit::AllowBook { id, on } => {
            let book = rules.books.iter().find(|b| b.id == *id);
            let book = book.ok_or_else(|| format!("no `{id}` in books"))?;
            if book.translation_of.is_some() {
                return Err(format!("`{id}` is a translation, use the original"));
            }
            if id == CORE_BOOK {
                return Err("Core is always allowed".into());
            }
            c.rules.allow_book(id, *on);
        }
        Edit::SetRuleOption { id, choice } => {
            known(rules, Category::Options, id)?;
            if let Some(choice) = choice {
                rules.choice(id, choice)?;
            }
            edit::set_choice(&mut c.rules.choices, id, choice.clone());
        }
        Edit::SetProfile { name } => {
            c.rules.profile = match name {
                Some(name) => {
                    let profile = profiles.as_ref()?.get(name);
                    Some(
                        profile
                            .ok_or_else(|| format!("no profile `{name}`"))?
                            .clone(),
                    )
                }
                None => None,
            };
        }
        Edit::SetMetatype { id } => {
            known(rules, Category::Metatypes, id)?;
            edit::set_metatype(rules, c, id.clone());
        }
        Edit::SetMethod { method } => edit::set_method(rules, c, *method),
        Edit::SetLevel { level } => match edit::creation_parts(&mut c.creation) {
            (_, None) => return Err("point-buy has no play levels".into()),
            (own, _) => *own = Some(*level).filter(|l| *l != Level::Standard),
        },
        Edit::SetPriority { column, letter } => {
            if matches!(c.creation, Creation::PointBuy { .. }) {
                return Err("point-buy has no priorities".into());
            }
            let field = edit::PRIORITY_FIELDS[*column as usize];
            edit::set_priority(rules, c, field, *letter);
        }
        _ => unreachable!(
            "only called for the edits of allowed books, house rules and the creation method"
        ),
    }
    Ok(())
}
