use super::*;

/// Something dropped, where a line of `changes_in_words` may say the same.
pub(crate) struct Loss {
    pub(crate) text: String,
    pub(crate) gone: Option<Gone>,
}

/// What is no longer there, by its keys in the character's document.
#[derive(Debug, PartialEq)]
pub(crate) enum Gone {
    /// An entry of the list, by its label.
    Entry(String, String),
    /// A field of the table.
    Field(String, String),
    /// Whatever the table had.
    Table(String),
}

impl Gone {
    pub(crate) fn covers(&self, other: &Gone) -> bool {
        self == other || matches!((self, other), (Gone::Table(t), Gone::Field(of, _)) if t == of)
    }
}

impl From<String> for Loss {
    fn from(text: String) -> Self {
        Self { text, gone: None }
    }
}

impl Loss {
    fn entry(list: &str, label: String) -> Self {
        let gone = Gone::Entry(list.into(), label.clone());
        Self::from(label).with(gone)
    }

    fn field(table: &str, key: &str, text: String) -> Self {
        Self::from(text).with(Gone::Field(table.into(), key.into()))
    }

    fn with(self, gone: Gone) -> Self {
        Self {
            gone: Some(gone),
            ..self
        }
    }
}

/// What an edit dropped besides the entry it was made on, by name. A quality set
/// by a menu of its own (Way, mentor, drake) counts as that entry.
pub fn losses(rules: &Rules, before: &Character, after: &Character) -> Vec<String> {
    let lost = found_losses(rules, before, after).into_iter();
    lost.map(|loss| loss.text).collect()
}

pub(crate) fn found_losses(rules: &Rules, before: &Character, after: &Character) -> Vec<Loss> {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let mut lost = Vec::new();

    let knows = |skill: &Picked| after.knowledge.iter().any(|k| k.name == *skill);
    for old in &before.qualities {
        let quality = name("qualities", &old.id);
        let Some(new) = after.qualities.iter().find(|q| q.id == old.id) else {
            let displaced = old.id == MENTOR_SPIRIT
                && after.qualities.iter().any(|q| {
                    let listed = rules.qualities.iter().find(|l| l.id == q.id);
                    listed.is_some_and(|l| l.mentor.is_some())
                });
            if displaced || old.knowledge.as_ref().is_some_and(|k| !knows(k)) {
                lost.push(Loss::entry("quality", quality));
            }
            if is_way(rules, old) {
                let mentors = old.mentor.iter();
                lost.extend(
                    mentors.map(|m| tr!("Mentor {name}", name = name("mentor-spirits", m)).into()),
                );
            }
            lost.extend(old.element.iter().map(|e| name("elements", e).into()));
            lost.extend(
                old.drake_powers
                    .keys()
                    .map(|p| name("drake-powers", p).into()),
            );
            continue;
        };
        let powers = old.drake_powers.keys();
        let powers = powers.filter(|p| !new.drake_powers.contains_key(*p));
        lost.extend(powers.map(|p| Loss::field("drake-powers", p, name("drake-powers", p))));
        if (&old.mentor, old.side) != (&new.mentor, new.side) {
            if let Some(skill) = old.skill.as_ref().filter(|_| new.skill.is_none()) {
                lost.push(format!("{quality}: {}", name("skills", skill)).into());
            }
            if old.advantage.is_some() && new.advantage.is_none() {
                lost.push(tr!("{quality}: chosen advantage", quality).into());
            }
            if let Some(detail) = old.detail.as_ref().filter(|_| new.detail.is_none()) {
                let detail = detail_name(rules, ("qualities", &old.id), detail);
                lost.push(format!("{quality}: {detail}").into());
            }
        }
    }

    let parts = lost_parts(&before.gear, &after.gear);
    let parts = parts.into_iter().map(|p| gear_label(rules, p));
    lost.extend(parts.map(|label| Loss::entry("with", label)));

    // What was removed is what the user asked for.
    if before.lifestyles.len() == after.lifestyles.len() {
        for (old, new) in before.lifestyles.iter().zip(&after.lifestyles) {
            if old.id == new.id {
                continue;
            }
            let options = gone(&old.options, &new.options);
            lost.extend(options.map(|id| name("lifestyle-options", id).into()));
            for pick in &old.entertainments {
                let mut kept = new.entertainments.iter();
                let same = kept.find(|e| e.id == pick.id && e.detail == pick.detail);
                if same.is_none() {
                    lost.push(entertainment_label(rules, pick).into());
                }
                let left = same.map_or(&[][..], |e| &e.options);
                let options = gone(&pick.options, left);
                lost.extend(options.map(|id| name("lifestyle-options", id).into()));
            }
            for (category, levels) in &old.raised {
                let left = new.raised.get(category).copied().unwrap_or(0);
                if let Some(fewer) = levels.checked_sub(left).filter(|n| *n > 0) {
                    let category = category.name();
                    let levels = match fewer {
                        1 => tr!("1 level of {category}", category),
                        _ => tr!("{fewer} levels of {category}", fewer, category),
                    };
                    lost.push(levels.into());
                }
            }
        }
    }

    if let Some(old) = &before.magic {
        lost.extend(magic_losses(rules, old, after.magic.as_ref()));
    }
    for a in [Attribute::Magic, Attribute::Resonance] {
        // At its start there is nothing the user raised.
        if let Some(rating) = before.attributes.get(&a)
            && !after.attributes.contains_key(&a)
            && magic_start(rules, before) != Some((a, *rating))
        {
            let key = if a == Attribute::Magic {
                "magic"
            } else {
                "resonance"
            };
            lost.push(Loss::field(
                "attributes",
                key,
                format!("{} {rating}", attribute_name(a)),
            ));
        }
    }

    // Point-buy has neither priorities nor a play level.
    if let Creation::Priority { level, .. } | Creation::SumToTen { level, .. } = before.creation
        && matches!(after.creation, Creation::PointBuy { .. })
    {
        let priorities = Loss::from(tr!("Priorities").to_owned());
        lost.push(priorities.with(Gone::Table("priorities".into())));
        lost.extend(level.map(|l| {
            let level = level_name(l);
            Loss::field("creation", "level", tr!("Play level {level}", level))
        }));
    }

    let fewer = |new: Option<&u8>, old: u8| new.copied().unwrap_or(0) < old;
    let mut points = before.attribute_points.iter();
    if before.metatype != after.metatype {
        // The start moves with the metatype; only ranks above it are the user's.
        for a in NATURAL {
            let (old, new) = [before, after].map(|c| attribute_ranks(rules, c, a)).into();
            if new < old {
                let max = after.attributes.get(&a).copied().unwrap_or(0);
                let attribute = attribute_name(a);
                let ranks = match old - new {
                    1 => tr!(
                        "{attribute}: 1 rank above the new maximum {max}",
                        attribute,
                        max
                    ),
                    ranks => tr!(
                        "{attribute}: {ranks} ranks above the new maximum {max}",
                        attribute,
                        ranks,
                        max
                    ),
                };
                lost.push(ranks.into());
            }
        }
    } else if points.any(|(a, &n)| fewer(after.attribute_points.get(a), n)) {
        let points = Loss::from(tr!("Attribute points").to_owned());
        lost.push(points.with(Gone::Table("attribute-points".into())));
    }
    let sum = |c: &Character, points: fn(&SkillPick) -> u8| -> u32 {
        c.skills.iter().map(|p| u32::from(points(p))).sum()
    };
    for (label, key, points) in [
        (
            tr!("Skill points"),
            "points",
            (|p| p.points) as fn(&SkillPick) -> u8,
        ),
        (tr!("Specialization points"), "specialization-points", |p| {
            p.specialization_points
        }),
    ] {
        if sum(after, points) < sum(before, points) {
            lost.push(Loss::field("skill", key, label.into()));
        }
    }
    lost
}

/// The parts of the items that are gone, at every depth, without what they are sold with.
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
    parts.filter(|p| !p.factory).collect()
}

/// The same for the magic type's picks; without `new` all of them go.
fn magic_losses(rules: &Rules, old: &Magic, new: Option<&Magic>) -> Vec<Loss> {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let none = Magic::default();
    let kept = new.unwrap_or(&none);
    let mut lost = Vec::new();
    if let Some(aspect) = old.aspect.as_ref().filter(|_| kept.aspect.is_none()) {
        let text = tr!("Aspect {name}", name = name("skill-groups", aspect));
        lost.push(Loss::field("magic", "aspect", text));
    }
    if new.is_none() {
        let traditions = old.tradition.iter();
        let texts = traditions.map(|t| tr!("Tradition {name}", name = name("traditions", t)));
        lost.extend(texts.map(|text| Loss::field("magic", "tradition", text)));
    }
    let free_skills = gone(&old.free_skills, &kept.free_skills).map(|s| name("skills", s));
    lost.extend(free_skills.map(|skill| {
        let text = tr!("Free skill {skill}", skill);
        Loss::from(text).with(Gone::Entry("free-skills".into(), skill))
    }));
    let spells = gone(&old.spells, &kept.spells).map(|f| formula_label(rules, f));
    lost.extend(spells.map(|label| Loss::entry("spell", label)));
    let preparations = gone(&old.preparations, &kept.preparations);
    lost.extend(preparations.map(|f| formula_label(rules, f)).map(|label| {
        let text = tr!("Preparation {label}", label);
        Loss::from(text).with(Gone::Entry("preparation".into(), label))
    }));
    let rituals = gone(&old.rituals, &kept.rituals).map(|r| ritual_label(rules, r));
    lost.extend(rituals.map(|label| Loss::entry("ritual", label)));
    for (list, old, kept) in [
        ("enchantments", &old.enchantments, &kept.enchantments),
        ("enhancements", &old.enhancements, &kept.enhancements),
    ] {
        lost.extend(gone(old, kept).map(|id| Loss::entry(list, name(list, id))));
    }
    let forms = gone(&old.complex_forms, &kept.complex_forms).map(|f| form_label(rules, f));
    lost.extend(forms.map(|label| Loss::entry("complex-form", label)));
    // One with another number of tasks is still the same.
    let sprites = |m: &Magic| m.sprites.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    let [old_sprites, kept_sprites] = [old, kept].map(sprites);
    let sprites = gone(&old_sprites, &kept_sprites).map(|id| name("sprites", id));
    lost.extend(sprites.map(|label| Loss::entry("sprite", label)));
    for pick in &old.powers {
        let mut powers = kept.powers.iter();
        match powers.find(|p| p.same_choice(pick) && p.mentor == pick.mentor) {
            None => lost.push(Loss::entry("power", power_label(rules, pick))),
            Some(p) if pick.way && !p.way => {
                lost.push(tr!("Way discount on {power}", power = power_label(rules, pick)).into())
            }
            Some(_) => {}
        }
    }
    for initiation in old.initiations.iter().skip(kept.initiations.len()) {
        let label = name(initiation.category(), &initiation.metamagic);
        lost.push(Loss::entry("initiation", label));
    }
    let groups = |m: &Magic| {
        m.groups
            .iter()
            .map(|g| format!("\"{}\"", g.name))
            .collect::<Vec<_>>()
    };
    let [old_groups, kept_groups] = [old, kept].map(groups);
    let left = gone(&old_groups, &kept_groups);
    lost.extend(left.map(|group| Loss::entry("group", group.clone())));
    if old.power_points.is_some() && kept.power_points.is_none() {
        lost.push(tr!("Power Points bought").to_owned().into());
    }
    if old.swapped_spells > kept.swapped_spells {
        lost.push(tr!("Swapped spells").to_owned().into());
    }
    lost
}

pub fn gone<'a, T: PartialEq>(old: &'a [T], new: &'a [T]) -> impl Iterator<Item = &'a T> {
    old.iter().filter(|t| !new.contains(t))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Formula;

    #[test]
    fn names_what_an_edit_drops() {
        let (rules, mut c) = rules_and_human();
        let lost = |c: &Character, set: &dyn Fn(&mut Character)| {
            let mut after = c.clone();
            set(&mut after);
            losses(&rules, c, &after)
        };
        c.knowledge.push(KnowledgePick {
            name: Picked::listed("knowledge-skill/law"),
            kind: KnowledgeKind::Academic,
            rating: Some(4),
            ..Default::default()
        });
        assert!(lost(&c, &|c| remove_knowledge(c, 0)).is_empty());
        c.qualities.push(QualityPick {
            id: "quality/aptitude".into(),
            knowledge: Some(Picked::listed("knowledge-skill/law")),
            ..Default::default()
        });
        assert_eq!(lost(&c, &|c| remove_knowledge(c, 0)), ["Aptitude"]);
        // Removing the quality itself is what the user asked for.
        assert!(lost(&c, &|c| drop(c.qualities.remove(0))).is_empty());

        // A new number of tasks loses no sprite.
        let sprite = |tasks| SpritePick {
            id: "sprite/data".into(),
            tasks,
        };
        c.magic = Some(Magic {
            kind: "magic-type/technomancer".into(),
            sprites: vec![sprite(2)],
            ..Default::default()
        });
        let tasks = |c: &mut Character| c.magic.as_mut().unwrap().sprites = vec![sprite(1)];
        assert!(lost(&c, &tasks).is_empty());
        let mundane = |c: &mut Character| set_magic_type(&rules, c, None);
        assert_eq!(lost(&c, &mundane), ["Data Sprite"]);
        c.magic = None;

        // A new type keeps the spells, no type drops them.
        set_magic_type(&rules, &mut c, Some(ADEPT.into()));
        assert!(lost(&c, &|c| set_magic_type(&rules, c, None)).is_empty());
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        let magic = c.magic.as_mut().unwrap();
        magic.spells.push(Formula {
            id: "spell/fireball".into(),
            ..Default::default()
        });
        magic.powers = vec![PowerPick {
            id: "adept-power/killing-hands".into(),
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
        set_way(&rules, &mut c, Some("quality/warriors-way"));
        let way = |c: &mut Character| set_way(&rules, c, Some("quality/beasts-way"));
        assert_eq!(lost(&c, &way), ["Mentor Spirit", "Killing Hands"]);
        set_way(&rules, &mut c, Some("quality/beasts-way"));
        set_mentor(
            &rules,
            &mut c,
            "quality/beasts-way",
            Some("mentor/cat".into()),
        );
        let way = |c: &mut Character| set_way(&rules, c, None);
        assert_eq!(lost(&c, &way), ["Mentor Cat"]);

        // A new metatype asks about ranks above its maximum, not about a lower start.
        c.attributes.insert(Attribute::Agility, 2);
        c.attribute_points.insert(Attribute::Agility, 1);
        let elf = |c: &mut Character| set_metatype(&rules, c, "metatype/elf".into());
        assert!(lost(&c, &elf).is_empty());
        c.attributes.insert(Attribute::Logic, 6);
        let troll = |c: &mut Character| set_metatype(&rules, c, "metatype/troll".into());
        assert_eq!(lost(&c, &troll), ["Logic: 1 rank above the new maximum 5"]);
        let mut from_troll = c.clone();
        troll(&mut from_troll);
        let human = |c: &mut Character| set_metatype(&rules, c, "metatype/human".into());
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
        c.magic.as_mut().unwrap().free_skills = vec!["skill/pistols".into()];
        let letter = |c: &mut Character| set_priority(&rules, c, |p| &mut p.magic, Priority::B);
        assert_eq!(lost(&c, &letter), ["Free skill Pistols"]);

        let power = &rules.drake_powers[0].id;
        c.qualities = vec![QualityPick {
            id: "quality/drake".into(),
            drake_type: Some("drake-type/western".into()),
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
