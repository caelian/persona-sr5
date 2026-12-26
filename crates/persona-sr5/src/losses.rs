use super::*;

/// Runs `apply`, after asking when the edit `set` would drop more than what the
/// user changes with it.
pub(super) fn confirm_losses(
    this: &mut Persona,
    window: &mut Window,
    cx: &mut Context<Persona>,
    set: impl Fn(&Rules, &mut Character),
    apply: impl Fn(&mut Persona, &mut Context<Persona>) + 'static,
) {
    let (Ok(rules), Some(before)) = (this.rules.as_ref(), &this.character) else {
        return;
    };
    let mut after = before.clone();
    set(rules, &mut after);
    let lost = losses(rules, before, &after);
    if lost.is_empty() {
        return apply(this, cx);
    }
    let (title, button) = change_title(rules, before, &after);
    let apply: MenuAction = Rc::new(move |this, _, cx| apply(this, cx));
    let detail = std::iter::once("This also removes:".to_string()).chain(lost);
    ask(
        title,
        detail.collect(),
        vec![(button, apply)],
        "Cancel",
        window,
        cx,
    );
}

/// What a menu sets, by the noun its loss dialog uses, with the name of what is set.
/// The first that differs is the one the user changed; the later ones may follow from it.
type Named = (&'static str, fn(&Rules, &Character) -> Option<String>);

const NAMED_CHOICES: [Named; 10] = [
    ("metatype", |r, c| {
        Some(display_name(r, "metatypes", &c.metatype))
    }),
    ("creation method", |_, c| {
        Some(method_name(c.creation.method()).into())
    }),
    ("magic type", |r, c| {
        Some(display_name(r, "magic-types", &c.magic.as_ref()?.kind))
    }),
    ("Way", |r, c| {
        let way = c.qualities.iter().find(|q| is_way(r, q))?;
        Some(display_name(r, "qualities", &way.id))
    }),
    ("mentor spirit", |r, c| {
        let mentor = c.qualities.iter().find_map(|q| q.mentor.as_ref())?;
        Some(display_name(r, "mentor-spirits", mentor))
    }),
    ("mentor advantage", |_, c| {
        let side = c.qualities.iter().find_map(|q| q.side)?;
        Some(format!("{side:?}"))
    }),
    ("drake quality", |r, c| {
        let mut qualities = c.qualities.iter();
        let drake = qualities.find(|q| is_dracomorphosis(r, &q.id))?;
        Some(display_name(r, "qualities", &drake.id))
    }),
    ("drake type", |r, c| {
        let kind = c.qualities.iter().find_map(|q| q.drake_type.as_ref())?;
        Some(display_name(r, "drake-types", kind))
    }),
    ("tradition", |r, c| {
        let tradition = c.magic.as_ref()?.tradition.as_ref()?;
        Some(display_name(r, "traditions", tradition))
    }),
    ("aspect", |r, c| {
        let aspect = c.magic.as_ref()?.aspect.as_ref()?;
        Some(display_name(r, "skill-groups", aspect))
    }),
];

/// Asks for the edit by what it changes, and the button that makes it.
fn change_title(rules: &Rules, before: &Character, after: &Character) -> (String, &'static str) {
    for (noun, name) in NAMED_CHOICES {
        let new = name(rules, after);
        if new != name(rules, before) {
            let new = new.unwrap_or("None".into());
            return (format!("Change the {noun} to {new}?"), "Change");
        }
    }
    if let Some(title) = priority_title(before, after) {
        return (title, "Change");
    }
    let free = |c: &Character| c.magic.clone().map_or(Vec::new(), |m| m.free_skills);
    if let Some(skill) = gone(&free(after), &free(before)).next() {
        let skill = display_name(rules, "skills", skill);
        return (format!("Make {skill} a free skill?"), "Change");
    }
    let knowledge = removed(&before.knowledge, &after.knowledge).map(|k| skill_name(rules, k));
    let name = knowledge
        .or_else(|| removed_gear(&before.gear, &after.gear).map(|p| gear_label(rules, p)))
        .or_else(|| {
            let quality = removed(&before.qualities, &after.qualities)?;
            Some(display_name(rules, "qualities", &quality.id))
        });
    match name {
        Some(name) => (format!("Remove {name}?"), "Remove"),
        None => ("Make this change?".into(), "Change"),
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
    match changed[..] {
        [(label, letter)] => Some(format!("Change the {label} priority to {letter:?}?")),
        [(a, to_a), (b, to_b)] => Some(format!(
            "Swap the priorities to {a} {to_a:?} and {b} {to_b:?}?"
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
mod tests {
    use super::*;
    use persona_sr5_core::edit::gear::new_pick;

    #[test]
    fn asks_for_the_change_by_name() {
        let (rules, c) = rules_and_human();
        let mut after = c.clone();
        set_metatype(&rules, &mut after, "metatype/troll".into());
        let (title, _) = change_title(&rules, &c, &after);
        assert_eq!(title, "Change the metatype to Troll?");
        set_magic_type(&rules, &mut after, Some(ADEPT.into()));
        let mut none = after.clone();
        set_magic_type(&rules, &mut none, None);
        let (title, _) = change_title(&rules, &after, &none);
        assert_eq!(title, "Change the magic type to None?");

        let title = |c: &Character, set: &dyn Fn(&mut Character)| {
            let mut after = c.clone();
            set(&mut after);
            change_title(&rules, c, &after).0
        };
        let mut c = c.clone();
        set_magic_type(&rules, &mut c, Some(ADEPT.into()));
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        let way = |c: &mut Character| set_way(&rules, c, Some("quality/beasts-way"));
        let name = display_name(&rules, "qualities", "quality/beasts-way");
        assert_eq!(title(&c, &way), format!("Change the Way to {name}?"));
        let mentor = |c: &mut Character| set_mentor(&rules, c, MENTOR_SPIRIT, None);
        assert_eq!(title(&c, &mentor), "Change the mentor spirit to None?");
        let drake = |c: &mut Character| set_dracomorphosis(&rules, c, Some("quality/drake"));
        let name = display_name(&rules, "qualities", "quality/drake");
        assert_eq!(
            title(&c, &drake),
            format!("Change the drake quality to {name}?")
        );
        let free = |c: &mut Character| {
            c.magic.as_mut().unwrap().free_skills = vec!["skill/pistols".into()]
        };
        assert_eq!(title(&c, &free), "Make Pistols a free skill?");

        let priorities = Priorities {
            metatype: Priority::D,
            attributes: Priority::A,
            magic: Priority::C,
            skills: Priority::B,
            resources: Priority::E,
        };
        let level = None;
        let letter = |c: &mut Character| set_priority(&rules, c, |p| &mut p.magic, Priority::B);
        c.creation = Creation::Priority { level, priorities };
        assert_eq!(
            title(&c, &letter),
            "Swap the priorities to Magic B and Skills C?"
        );
        c.creation = Creation::SumToTen { level, priorities };
        assert_eq!(title(&c, &letter), "Change the Magic priority to B?");

        let gear = |id| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
        let part = gear("device/sim-module");
        let part_name = gear_label(&rules, &part);
        c.gear = vec![gear("device/renraku-sensei")];
        c.gear[0].with = vec![part];
        let remove_part = |c: &mut Character| drop(c.gear[0].with.remove(0));
        assert_eq!(title(&c, &remove_part), format!("Remove {part_name}?"));
        // One of two equal items.
        c.gear.push(c.gear[0].clone());
        let item_name = gear_label(&rules, &c.gear[0]);
        let remove_item = |c: &mut Character| drop(c.gear.remove(1));
        assert_eq!(title(&c, &remove_item), format!("Remove {item_name}?"));
        c.qualities.push(QualityPick {
            id: "quality/aptitude".into(),
            ..Default::default()
        });
        let remove_quality = |c: &mut Character| drop(c.qualities.pop());
        assert_eq!(title(&c, &remove_quality), "Remove Aptitude?");
    }
}
