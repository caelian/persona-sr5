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
    let knowledge = removed(&before.knowledge, &after.knowledge).map(|k| k.name.clone());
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

/// What an edit dropped besides the entry it was made on, by name. A quality set
/// by a menu of its own (Way, mentor, drake) counts as that entry.
pub(super) fn losses(rules: &Rules, before: &Character, after: &Character) -> Vec<String> {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let mut lost = Vec::new();

    let knows = |skill: &String| after.knowledge.iter().any(|k| k.name == *skill);
    for old in &before.qualities {
        let quality = name("qualities", &old.id);
        let Some(new) = after.qualities.iter().find(|q| q.id == old.id) else {
            let displaced = old.id == MENTOR_SPIRIT
                && after.qualities.iter().any(|q| {
                    let listed = rules.qualities.iter().find(|l| l.id == q.id);
                    listed.is_some_and(|l| l.mentor.is_some())
                });
            if displaced || old.knowledge.as_ref().is_some_and(|k| !knows(k)) {
                lost.push(quality);
            }
            if is_way(rules, old) {
                let mentors = old.mentor.iter();
                lost.extend(mentors.map(|m| format!("Mentor {}", name("mentor-spirits", m))));
            }
            lost.extend(old.element.iter().map(|e| name("elements", e)));
            lost.extend(old.drake_powers.keys().map(|p| name("drake-powers", p)));
            continue;
        };
        let powers = old.drake_powers.keys();
        let powers = powers.filter(|p| !new.drake_powers.contains_key(*p));
        lost.extend(powers.map(|p| name("drake-powers", p)));
        if (&old.mentor, old.side) != (&new.mentor, new.side) {
            if let Some(skill) = old.skill.as_ref().filter(|_| new.skill.is_none()) {
                lost.push(format!("{quality}: {}", name("skills", skill)));
            }
            if old.advantage.is_some() && new.advantage.is_none() {
                lost.push(format!("{quality}: magician advantage"));
            }
            if let Some(detail) = old.detail.as_ref().filter(|_| new.detail.is_none()) {
                lost.push(format!("{quality}: {detail}"));
            }
        }
    }

    let parts = lost_parts(&before.gear, &after.gear);
    lost.extend(parts.into_iter().map(|p| gear_label(rules, p)));

    if let Some(old) = &before.magic {
        lost.extend(magic_losses(rules, old, after.magic.as_ref()));
    }
    for a in [Attribute::Magic, Attribute::Resonance] {
        // At its start there is nothing the user raised.
        if let Some(rating) = before.attributes.get(&a)
            && !after.attributes.contains_key(&a)
            && magic_start(rules, before) != Some((a, *rating))
        {
            lost.push(format!("{a:?} {rating}"));
        }
    }

    // Point-buy has neither priorities nor a play level.
    if let Creation::Priority { level, .. } | Creation::SumToTen { level, .. } = before.creation
        && matches!(after.creation, Creation::PointBuy { .. })
    {
        lost.push("Priorities".into());
        lost.extend(level.map(|l| format!("Play level {l:?}")));
    }

    let fewer = |new: Option<&u8>, old: u8| new.copied().unwrap_or(0) < old;
    let mut points = before.attribute_points.iter();
    if before.metatype != after.metatype {
        // The start moves with the metatype; only ranks above it are the user's.
        for a in NATURAL {
            let (old, new) = [before, after].map(|c| attribute_ranks(rules, c, a)).into();
            if new < old {
                let max = after.attributes.get(&a).copied().unwrap_or(0);
                let ranks = counted((old - new).into(), "rank");
                lost.push(format!("{a:?}: {ranks} above the new maximum {max}"));
            }
        }
    } else if points.any(|(a, &n)| fewer(after.attribute_points.get(a), n)) {
        lost.push("Attribute points".into());
    }
    let sum = |c: &Character, points: fn(&SkillPick) -> u8| -> u32 {
        c.skills.iter().map(|p| u32::from(points(p))).sum()
    };
    for (label, points) in [
        ("Skill points", (|p| p.points) as fn(&SkillPick) -> u8),
        ("Specialization points", |p| p.specialization_points),
    ] {
        if sum(after, points) < sum(before, points) {
            lost.push(label.into());
        }
    }
    lost
}

/// The parts of the items that are gone, at every depth.
fn lost_parts<'a>(before: &'a [GearPick], after: &[GearPick]) -> Vec<&'a GearPick> {
    if after.len() >= before.len() {
        let pairs = before.iter().zip(after);
        return pairs
            .flat_map(|(b, a)| lost_parts(&b.with, &a.with))
            .collect();
    }
    // One of two equal items may go.
    let mut kept: Vec<_> = after.iter().collect();
    let mut removed: Vec<_> = before.iter().collect();
    removed.retain(|p| match kept.iter().position(|k| k == p) {
        Some(i) => {
            kept.remove(i);
            false
        }
        None => true,
    });
    let parts = removed.iter().flat_map(|p| p.all().into_iter().skip(1));
    parts.collect()
}

/// The same for the magic type's picks; without `new` all of them go.
fn magic_losses(rules: &Rules, old: &Magic, new: Option<&Magic>) -> Vec<String> {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let none = Magic::default();
    let kept = new.unwrap_or(&none);
    let mut lost = Vec::new();
    if let Some(aspect) = old.aspect.as_ref().filter(|_| kept.aspect.is_none()) {
        lost.push(format!("Aspect {}", name("skill-groups", aspect)));
    }
    if new.is_none() {
        let traditions = old.tradition.iter();
        lost.extend(traditions.map(|t| format!("{} tradition", name("traditions", t))));
    }
    lost.extend(
        gone(&old.free_skills, &kept.free_skills)
            .map(|s| format!("Free skill {}", name("skills", s))),
    );
    lost.extend(gone(&old.spells, &kept.spells).map(|f| formula_label(rules, f)));
    lost.extend(
        gone(&old.preparations, &kept.preparations)
            .map(|f| format!("Preparation {}", formula_label(rules, f))),
    );
    lost.extend(gone(&old.rituals, &kept.rituals).map(|r| ritual_label(rules, r)));
    lost.extend(gone(&old.complex_forms, &kept.complex_forms).map(|f| form_label(rules, f)));
    for pick in &old.powers {
        let mut powers = kept.powers.iter();
        match powers.find(|p| p.same_choice(pick) && p.mentor == pick.mentor) {
            None => lost.push(power_label(rules, pick)),
            Some(p) if pick.way && !p.way => {
                lost.push(format!("Way discount on {}", power_label(rules, pick)))
            }
            Some(_) => {}
        }
    }
    if old.power_points.is_some() && kept.power_points.is_none() {
        lost.push("Power Points bought".into());
    }
    if old.swapped_spells > kept.swapped_spells {
        lost.push("Swapped spells".into());
    }
    lost
}

fn gone<'a, T: PartialEq>(old: &'a [T], new: &'a [T]) -> impl Iterator<Item = &'a T> {
    old.iter().filter(|t| !new.contains(t))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_for_the_change_by_name() {
        let (rules, c) = rules_and_human();
        let mut after = c.clone();
        set_metatype(&rules, &mut after, "troll".into());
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
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        let way = |c: &mut Character| set_way(&rules, c, Some("beasts-way"));
        let name = display_name(&rules, "qualities", "beasts-way");
        assert_eq!(title(&c, &way), format!("Change the Way to {name}?"));
        let mentor = |c: &mut Character| set_mentor(&rules, c, MENTOR_SPIRIT, None);
        assert_eq!(title(&c, &mentor), "Change the mentor spirit to None?");
        let drake = |c: &mut Character| set_dracomorphosis(&rules, c, Some("drake"));
        let name = display_name(&rules, "qualities", "drake");
        assert_eq!(
            title(&c, &drake),
            format!("Change the drake quality to {name}?")
        );
        let free =
            |c: &mut Character| c.magic.as_mut().unwrap().free_skills = vec!["pistols".into()];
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
        let part = gear("sim-module");
        let part_name = gear_label(&rules, &part);
        c.gear = vec![gear("renraku-sensei")];
        c.gear[0].with = vec![part];
        let remove_part = |c: &mut Character| drop(c.gear[0].with.remove(0));
        assert_eq!(title(&c, &remove_part), format!("Remove {part_name}?"));
        // One of two equal items.
        c.gear.push(c.gear[0].clone());
        let item_name = gear_label(&rules, &c.gear[0]);
        let remove_item = |c: &mut Character| drop(c.gear.remove(1));
        assert_eq!(title(&c, &remove_item), format!("Remove {item_name}?"));
        c.qualities.push(QualityPick {
            id: "aptitude".into(),
            ..Default::default()
        });
        let remove_quality = |c: &mut Character| drop(c.qualities.pop());
        assert_eq!(title(&c, &remove_quality), "Remove Aptitude?");
    }

    #[test]
    fn names_what_an_edit_drops() {
        let (rules, mut c) = rules_and_human();
        let lost = |c: &Character, set: &dyn Fn(&mut Character)| {
            let mut after = c.clone();
            set(&mut after);
            losses(&rules, c, &after)
        };
        c.knowledge.push(KnowledgePick {
            name: "Law".into(),
            kind: KnowledgeKind::Academic,
            rating: Some(4),
            points: 0,
            native: false,
        });
        assert!(lost(&c, &|c| remove_knowledge(c, 0)).is_empty());
        c.qualities.push(QualityPick {
            id: "aptitude".into(),
            knowledge: Some("Law".into()),
            ..Default::default()
        });
        assert_eq!(lost(&c, &|c| remove_knowledge(c, 0)), ["Aptitude"]);
        // Removing the quality itself is what the user asked for.
        assert!(lost(&c, &|c| drop(c.qualities.remove(0))).is_empty());

        // A new type keeps the spells, no type drops them.
        set_magic_type(&rules, &mut c, Some(ADEPT.into()));
        assert!(lost(&c, &|c| set_magic_type(&rules, c, None)).is_empty());
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        let magic = c.magic.as_mut().unwrap();
        magic.spells.push(Formula {
            id: "fireball".into(),
            ..Default::default()
        });
        magic.powers = vec![PowerPick {
            id: "killing-hands".into(),
            mentor: true,
            ..Default::default()
        }];
        let kind = |c: &mut Character| set_magic_type(&rules, c, Some(MYSTIC_ADEPT.into()));
        assert!(lost(&c, &kind).is_empty());
        let none = lost(&c, &|c| set_magic_type(&rules, c, None));
        assert_eq!(none, ["Fireball", "Killing Hands"]);
        let mentor = |c: &mut Character| set_mentor(&rules, c, MENTOR_SPIRIT, None);
        assert_eq!(lost(&c, &mentor), ["Killing Hands"]);
        // A Way replaces another on purpose, but not the Mentor Spirit.
        set_way(&rules, &mut c, Some("warriors-way"));
        let way = |c: &mut Character| set_way(&rules, c, Some("beasts-way"));
        assert_eq!(lost(&c, &way), ["Mentor Spirit", "Killing Hands"]);
        set_way(&rules, &mut c, Some("beasts-way"));
        set_mentor(&rules, &mut c, "beasts-way", Some("cat".into()));
        let way = |c: &mut Character| set_way(&rules, c, None);
        assert_eq!(lost(&c, &way), ["Mentor Cat"]);

        // A new metatype asks about ranks above its maximum, not about a lower start.
        c.attributes.insert(Attribute::Agility, 2);
        c.attribute_points.insert(Attribute::Agility, 1);
        let elf = |c: &mut Character| set_metatype(&rules, c, "elf".into());
        assert!(lost(&c, &elf).is_empty());
        c.attributes.insert(Attribute::Logic, 6);
        let troll = |c: &mut Character| set_metatype(&rules, c, "troll".into());
        assert_eq!(lost(&c, &troll), ["Logic: 1 rank above the new maximum 5"]);
        let mut from_troll = c.clone();
        troll(&mut from_troll);
        let human = |c: &mut Character| set_metatype(&rules, c, "human".into());
        assert!(lost(&from_troll, &human).is_empty());
        c.attribute_points.clear();

        // Point-buy has no points.
        c.attribute_points.insert(Attribute::Body, 1);
        c.creation = Creation::Priority {
            level: Some(Level::Street),
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::A,
                magic: Priority::C,
                skills: Priority::B,
                resources: Priority::E,
            },
        };
        let method = |c: &mut Character| set_method(&rules, c, CreationMethod::PointBuy);
        assert_eq!(
            lost(&c, &method),
            ["Priorities", "Play level Street", "Attribute points"]
        );
        // A new magic letter brings its own free skills.
        c.magic.as_mut().unwrap().free_skills = vec!["pistols".into()];
        let letter = |c: &mut Character| set_priority(&rules, c, |p| &mut p.magic, Priority::B);
        assert_eq!(lost(&c, &letter), ["Free skill Pistols"]);

        let power = &rules.drake_powers[0].id;
        c.qualities = vec![QualityPick {
            id: "drake".into(),
            drake_type: Some("western".into()),
            drake_powers: [(power.clone(), 1)].into(),
            ..Default::default()
        }];
        let drake = |c: &mut Character| set_dracomorphosis(&rules, c, None);
        assert_eq!(
            lost(&c, &drake),
            [display_name(&rules, "drake-powers", power)]
        );
    }
}
