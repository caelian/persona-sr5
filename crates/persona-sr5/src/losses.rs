use super::*;

/// Runs `apply`, after asking when the edit `set` would drop more than what the
/// user changes with it.
pub(super) fn confirm_losses(
    this: &mut Persona,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character),
    apply: impl Fn(&mut Persona, &mut Window, &mut Context<Persona>) + 'static,
) {
    let (Ok(rules), Some(before)) = (this.rules.as_ref(), &this.character) else {
        return;
    };
    let mut after = before.clone();
    set(rules, &mut after);
    let lost = losses(rules, before, &after);
    if lost.is_empty() {
        return apply(this, window, cx);
    }
    let (title, button) = change_title(rules, before, &after);
    let apply: MenuAction = Rc::new(move |this, window, cx| apply(this, window, cx));
    let detail = std::iter::once(tr!("This also removes:").to_string()).chain(lost);
    ask(
        title,
        detail.collect(),
        vec![(button, apply)],
        tr!("Cancel"),
        window,
        cx,
    );
}

/// What a menu sets, by the noun its loss dialog uses, with the name of what is set.
/// The first that differs is the one the user changed; the later ones may follow from it.
type Named = (&'static str, fn(&Rules, &Character) -> Option<String>);

fn named_choices() -> [Named; 10] {
    [
        (tr!("metatype"), |r, c| {
            Some(display_name(r, Category::Metatypes, &c.metatype))
        }),
        (tr!("creation method"), |_, c| {
            Some(method_name(c.creation.method()).into())
        }),
        (tr!("magic type"), |r, c| {
            Some(display_name(
                r,
                Category::MagicTypes,
                &c.magic.as_ref()?.kind,
            ))
        }),
        (tr!("Way"), |r, c| {
            let way = c.qualities.iter().find(|q| is_way(r, q))?;
            Some(display_name(r, Category::Qualities, &way.id))
        }),
        (tr!("mentor spirit"), |r, c| {
            let mentor = c.qualities.iter().find_map(|q| q.mentor.as_ref())?;
            Some(display_name(r, Category::MentorSpirits, mentor))
        }),
        (tr!("mentor advantage"), |_, c| {
            let side = c.qualities.iter().find_map(|q| q.side)?;
            Some(mentor_side_name(side).to_owned())
        }),
        (tr!("drake quality"), |r, c| {
            let mut qualities = c.qualities.iter();
            let drake = qualities.find(|q| is_dracomorphosis(r, &q.id))?;
            Some(display_name(r, Category::Qualities, &drake.id))
        }),
        (tr!("drake type"), |r, c| {
            let kind = c.qualities.iter().find_map(|q| q.drake_type.as_ref())?;
            Some(display_name(r, Category::DrakeTypes, kind))
        }),
        (tr!("tradition"), |r, c| {
            let tradition = c.magic.as_ref()?.tradition.as_ref()?;
            Some(display_name(r, Category::Traditions, tradition))
        }),
        (tr!("aspect"), |r, c| {
            let aspect = c.magic.as_ref()?.aspect.as_ref()?;
            Some(display_name(r, Category::SkillGroups, aspect))
        }),
    ]
}

/// Asks for the edit by what it changes, and the button that makes it.
fn change_title(rules: &Rules, before: &Character, after: &Character) -> (String, &'static str) {
    for (noun, name) in named_choices() {
        let new = name(rules, after);
        if new != name(rules, before) {
            let new = new.unwrap_or(tr!("None").into());
            return (tr!("Change the {noun} to {new}?", noun, new), tr!("Change"));
        }
    }
    if let Some(title) = priority_title(before, after) {
        return (title, tr!("Change"));
    }
    let free = |c: &Character| c.magic.clone().map_or(Vec::new(), |m| m.free_skills);
    if let Some(skill) = gone(&free(after), &free(before)).next() {
        let skill = display_name(rules, Category::Skills, skill);
        return (tr!("Make {skill} a free skill?", skill), tr!("Change"));
    }
    let knowledge = removed(&before.knowledge, &after.knowledge).map(|k| skill_name(rules, k));
    let name = knowledge
        .or_else(|| removed_gear(&before.gear, &after.gear).map(|p| gear_label(rules, p)))
        .or_else(|| {
            let quality = removed(&before.qualities, &after.qualities)?;
            Some(display_name(rules, Category::Qualities, &quality.id))
        });
    match name {
        Some(name) => (tr!("Remove {name}?", name), tr!("Remove")),
        None => (tr!("Make this change?").into(), tr!("Change")),
    }
}

/// The Priority method swaps two letters, Sum to Ten changes one.
fn priority_title(before: &Character, after: &Character) -> Option<String> {
    let [mut old, mut new] = [before.creation.clone(), after.creation.clone()];
    let [(_, Some(old)), (_, Some(new))] = [&mut old, &mut new].map(creation_parts) else {
        return None;
    };
    let changed: Vec<_> = PRIORITY_COLUMNS
        .into_iter()
        .filter_map(|(label, letter_of, _)| {
            let [old, new] = [*letter_of(old), *letter_of(new)];
            (old != new).then_some((label, new))
        })
        .collect();
    let named = |(label, letter)| format!("{} {letter:?}", text(label));
    match changed[..] {
        [(label, letter)] => Some(tr!(
            "Change the {column} priority to {letter}?",
            column = text(label),
            letter = format!("{letter:?}")
        )),
        [one, other] => Some(tr!(
            "Swap the priorities to {one} and {other}?",
            one = named(one),
            other = named(other)
        )),
        _ => None,
    }
}

/// The entry that was taken out of the list; of two equal ones either.
fn removed<'a, T: PartialEq>(before: &'a [T], after: &[T]) -> Option<&'a T> {
    let mut entries = before.iter().enumerate();
    let gone = entries.find(|(i, entry)| after.get(*i) != Some(*entry));
    gone.filter(|_| after.len() < before.len()).map(|(_, e)| e)
}

/// The same for an item or, at any depth, a part.
fn removed_gear<'a>(before: &'a [GearPick], after: &[GearPick]) -> Option<&'a GearPick> {
    removed(before, after).or_else(|| {
        let mut pairs = before.iter().zip(after);
        pairs.find_map(|(b, a)| removed_gear(&b.with, &a.with))
    })
}

#[cfg(test)]
mod tests;
