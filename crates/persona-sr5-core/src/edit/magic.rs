use super::*;

/// A new type keeps an aspect it allows, else takes its first, and the learned
/// formulae; it starts without free skills.
pub fn set_magic_type(rules: &Rules, c: &mut Character, kind: Option<String>) {
    if c.magic.as_ref().map(|m| &m.kind) == kind.as_ref() {
        return;
    }
    let kind = kind.and_then(|id| rules.magic_types.iter().find(|t| t.id == id));
    refit(rules, c, |c| {
        let old = c.magic.take().unwrap_or_default();
        c.magic = kind.map(|k| Magic {
            kind: k.id.clone(),
            aspect: old
                .aspect
                .filter(|a| k.aspects.contains(a))
                .or_else(|| k.aspects.first().cloned()),
            free_skills: Vec::new(),
            ..old
        });
    });
}

/// The special attribute and its starting rating. A type the magic priority
/// doesn't offer has no start, so it takes point-buy's; the report says so.
pub(super) fn magic_start(rules: &Rules, c: &Character) -> Option<(Attribute, u8)> {
    c.magic_start(rules).or_else(|| {
        let attribute = c.type_attribute(rules)?;
        Some((attribute, rules.point_buy.magic_type_rating))
    })
}

/// Applies a change of magic type, aspect, magic priority or method and keeps
/// `check` clean: only the type's (or a drake's) special attribute stays, moved to the new start
/// if it was still at the old one, else raised to it, with no more points than
/// ranks above the start, and a bought aspect group does not fall below its free
/// rating.
pub(super) fn refit(rules: &Rules, c: &mut Character, change: impl FnOnce(&mut Character)) {
    let before = magic_start(rules, c);
    let old = c.clone();
    change(c);
    let now = magic_start(rules, c);
    for a in [Attribute::Magic, Attribute::Resonance] {
        if now.map(|(attribute, _)| attribute) != Some(a) {
            c.attributes.remove(&a);
            c.attribute_points.remove(&a);
        }
    }
    let Some((attribute, start)) = now else {
        return;
    };
    let rating = match c.attributes.get(&attribute) {
        Some(&r) if before != Some((attribute, r)) => {
            // Another start loses another part of its rating to the Essence.
            c.set_natural(rules, attribute, old.natural(rules, attribute));
            c.attributes[&attribute].max(start)
        }
        _ => start,
    };
    c.attributes.insert(attribute, rating);
    let points = c.attribute_points.get(&attribute).copied().unwrap_or(0);
    set_or_remove(
        &mut c.attribute_points,
        attribute,
        points.min(rating.saturating_sub(start)),
    );
    if let Some(aspect) = c.magic.as_ref().and_then(|m| m.aspect.clone()) {
        let free = c.free_group_rating(rules, &aspect);
        if c.skill_groups.get(&aspect).is_some_and(|&r| r < free) {
            c.skill_groups.remove(&aspect);
        }
    }
}

/// The skill group an aspected magician uses, with its free rating.
pub fn set_aspect(rules: &Rules, c: &mut Character, aspect: String) {
    refit(rules, c, |c| {
        if let Some(m) = &mut c.magic {
            m.aspect = Some(aspect);
        }
    });
}

/// A new tradition drops the free power picks only the old one granted.
pub fn set_tradition(rules: &Rules, c: &mut Character, id: Option<String>) {
    if let Some(m) = &mut c.magic {
        m.tradition = id;
    }
    drop_lost_powers(rules, c);
}

/// Which mentors the quality brings, if any.
pub fn mentor_kind(rules: &Rules, pick: &QualityPick) -> Option<MentorKind> {
    rules.qualities.iter().find(|q| q.id == pick.id)?.mentor
}

/// Replaces the Way; the old one's discounts go with it, and a Way that brings a
/// mentor takes the place of the Mentor Spirit quality.
pub fn set_way(rules: &Rules, c: &mut Character, id: Option<&str>) {
    if id.is_some_and(|id| c.qualities.iter().any(|q| q.id == id)) {
        return;
    }
    c.qualities.retain(|q| !is_way(rules, q));
    if let Some(id) = id {
        let way = QualityPick {
            id: id.into(),
            ..Default::default()
        };
        if mentor_kind(rules, &way).is_some() {
            c.qualities.retain(|q| q.id != MENTOR_SPIRIT);
        }
        c.qualities.push(way);
    }
    drop_lost_powers(rules, c);
    for pick in c.magic.iter_mut().flat_map(|m| &mut m.powers) {
        pick.way = false;
    }
}

/// Gives the quality this mentor; without one the Mentor Spirit quality goes, a
/// Way stays and the report asks for its mentor.
pub fn set_mentor(rules: &Rules, c: &mut Character, quality: &str, mentor: Option<String>) {
    let i = c.qualities.iter().position(|q| q.id == quality);
    let old = i.map(|i| &c.qualities[i]);
    if mentor.is_some() && old.is_some_and(|q| q.mentor == mentor) {
        return;
    }
    let new = QualityPick {
        id: quality.into(),
        side: old.and_then(|q| q.side),
        mentor,
        ..Default::default()
    };
    match i {
        Some(i) if new.mentor.is_none() && quality == MENTOR_SPIRIT => {
            c.qualities.remove(i);
        }
        Some(i) => c.qualities[i] = new,
        None if new.mentor.is_some() => c.qualities.push(new),
        None => {}
    }
    drop_lost_powers(rules, c);
}

/// A new side brings its own advantage and free powers.
pub fn set_mentor_side(rules: &Rules, c: &mut Character, quality: &str, side: Option<MentorSide>) {
    if let Some(q) = c.qualities.iter_mut().find(|q| q.id == quality) {
        q.side = side;
        let mut mentors = rules.mentor_spirits.iter();
        let mentor = mentors.find(|m| Some(&m.id) == q.mentor.as_ref());
        // One for every follower doesn't depend on the side.
        if mentor.is_none_or(|m| m.all_choice.is_empty()) {
            q.advantage = None;
        }
    }
    drop_lost_powers(rules, c);
}

/// Drops the free power picks neither the mentor nor the tradition grants any more.
fn drop_lost_powers(rules: &Rules, c: &mut Character) {
    let lost: Vec<PowerPick> = c.mentor_powers(rules).0.into_iter().cloned().collect();
    if let Some(m) = &mut c.magic {
        m.powers.retain(|p| !lost.contains(p));
    }
}

/// The pick if the Power Points left pay for it, with the Way's discount when they
/// only do so then.
pub fn affordable(rules: &Rules, character: &Character, pick: &PowerPick) -> Option<PowerPick> {
    let (spent, available) = character.power_points(rules);
    let pays = |p: &PowerPick| power_cost(rules, p).is_some_and(|cost| spent + cost <= available);
    if pays(pick) {
        return Some(pick.clone());
    }
    let powers = character.magic.iter().flat_map(|m| &m.powers);
    let discounted = PowerPick {
        way: true,
        ..pick.clone()
    };
    let discount = powers.filter(|p| p.way).count() < character.way_discount_max(rules)
        && character.way_discount_problem(rules, pick).is_none();
    (discount && pays(&discounted)).then_some(discounted)
}

/// Adds the power pick unless one it clashes with is listed, discounted if that is
/// what makes it affordable.
pub fn add_power(rules: &Rules, c: &mut Character, pick: PowerPick, per_level: bool) {
    let pick = affordable(rules, c, &pick).unwrap_or(pick);
    if let Some(m) = &mut c.magic
        && !m.powers.iter().any(|p| p.clashes(&pick, per_level))
    {
        m.powers.push(pick);
    }
}

/// Adds the pick unless that version is already learned.
pub fn learn<T: PartialEq>(c: &mut Character, list: fn(&mut Magic) -> &mut Vec<T>, pick: T) {
    if let Some(m) = &mut c.magic {
        let learned = list(m);
        if !learned.contains(&pick) {
            learned.push(pick);
        }
    }
}

/// Reaches the next initiate grade, with what it gives.
pub fn initiate(c: &mut Character, initiation: Initiation) {
    if let Some(m) = &mut c.magic {
        m.initiations.push(initiation);
    }
}

/// The grades that can be changed, and the newest taken back: in play none from creation.
pub fn initiation_range(rules: &Rules, c: &Character) -> RangeInclusive<u8> {
    let given = c
        .career
        .as_ref()
        .map_or(0, |career| career.grades_given(rules));
    given.saturating_add(1)..=c.initiate_grade()
}

/// As if the newest grade never was.
pub fn take_back_initiation(c: &mut Character) {
    if let Some(m) = &mut c.magic {
        m.initiations.pop();
    }
}

/// Changes what made a grade cheaper; its metamagic stays.
pub fn set_initiation(c: &mut Character, grade: u8, change: impl FnOnce(&mut Initiation)) {
    let place = usize::from(grade).checked_sub(1);
    let initiations = c.magic.as_mut().map(|m| &mut m.initiations);
    if let Some(initiation) = initiations.zip(place).and_then(|(all, i)| all.get_mut(i)) {
        change(initiation);
    }
}

/// Bonds the character to a magical group.
pub fn join_group(c: &mut Character, group: MagicalGroup) {
    if let Some(m) = &mut c.magic {
        m.groups.push(group);
    }
}

/// Changes what is known of a group; its bond stays.
pub fn set_group(c: &mut Character, place: usize, change: impl FnOnce(&mut MagicalGroup)) {
    let groups = c.magic.as_mut().map(|m| &mut m.groups);
    if let Some(group) = groups.and_then(|all| all.get_mut(place)) {
        change(group);
    }
}

pub fn leave_group(c: &mut Character, place: usize) {
    if let Some(m) = &mut c.magic
        && place < m.groups.len()
    {
        m.groups.remove(place);
    }
}

/// The skill's pick rises to `rating` at least; its points stay within the ranks
/// above the free rating.
pub fn add_free_skill(c: &mut Character, id: String, rating: u8, free: u8) {
    match c.skills.iter_mut().find(|p| p.id == id) {
        Some(p) => {
            p.rating = p.rating.max(rating);
            p.points = p.points.min(p.rating - free);
        }
        None => c.skills.push(SkillPick {
            id: id.clone(),
            rating,
            ..SkillPick::default()
        }),
    }
    if let Some(m) = &mut c.magic {
        m.free_skills.push(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn way_and_mentor_edits() {
        let (rules, mut c) = rules_and_human();
        let mentor = |c: &Character| {
            let mut picks = c.qualities.iter().map(|q| (q.id.clone(), q.mentor.clone()));
            (picks.next(), picks.next())
        };
        let pick = |id: &str, mentor: Option<&str>| Some((id.into(), mentor.map(Into::into)));
        let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
        let power = |way, mentor| PowerPick {
            id: "adept-power/killing-hands".into(),
            way,
            mentor,
            ..Default::default()
        };
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            powers: vec![power(true, false), power(false, true)],
            ..Default::default()
        });
        // Without a mentor of its own a Way leaves the Mentor Spirit quality alone.
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        set_way(&rules, &mut c, Some("quality/warriors-way"));
        let kept = (
            pick(MENTOR_SPIRIT, Some("mentor/shark")),
            pick("quality/warriors-way", None),
        );
        assert_eq!(mentor(&c), kept);
        assert_eq!(powers(&c), [power(false, false), power(false, true)]);
        // One with a mentor replaces it, and the free powers go.
        set_way(&rules, &mut c, Some("quality/beasts-way"));
        assert_eq!(mentor(&c), (pick("quality/beasts-way", None), None));
        assert_eq!(powers(&c), [power(false, false)]);
        // Only the Mentor Spirit quality goes with its mentor.
        set_mentor(
            &rules,
            &mut c,
            "quality/beasts-way",
            Some("mentor/cat".into()),
        );
        assert_eq!(
            mentor(&c),
            (pick("quality/beasts-way", Some("mentor/cat")), None)
        );
        set_mentor(&rules, &mut c, "quality/beasts-way", None);
        assert_eq!(mentor(&c), (pick("quality/beasts-way", None), None));
        set_way(&rules, &mut c, None);
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/cat".into()));
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, None);
        assert_eq!(mentor(&c), (None, None));
    }

    #[test]
    fn tradition_edits() {
        let (rules, mut c) = rules_and_human();
        let free = |id: &str| PowerPick {
            id: id.into(),
            mentor: true,
            ..Default::default()
        };
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            ..Default::default()
        });
        // Shark grants Killing Hands, the tradition Berserk.
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        c.magic.as_mut().unwrap().powers = vec![
            free("adept-power/killing-hands"),
            free("adept-power/berserk"),
        ];
        let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
        set_tradition(&rules, &mut c, Some("tradition/norse-berserker".into()));
        assert_eq!(
            powers(&c),
            [
                free("adept-power/killing-hands"),
                free("adept-power/berserk")
            ]
        );
        // A new mentor drops only its predecessor's.
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/cat".into()));
        assert_eq!(powers(&c), [free("adept-power/berserk")]);
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("mentor/shark".into()));
        c.magic.as_mut().unwrap().powers = vec![
            free("adept-power/killing-hands"),
            free("adept-power/berserk"),
        ];
        set_tradition(&rules, &mut c, None);
        assert_eq!(powers(&c), [free("adept-power/killing-hands")]);
    }

    #[test]
    fn a_power_takes_the_discount_it_needs() {
        let (rules, mut c) = rules_and_human();
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            ..Default::default()
        });
        set_way(&rules, &mut c, Some("quality/warriors-way"));
        c.attributes.insert(Attribute::Magic, 2);
        let pick = |id: &str, level| PowerPick {
            id: id.into(),
            level,
            ..Default::default()
        };
        // 1.75 of the 2 Power Points.
        add_power(
            &rules,
            &mut c,
            pick("adept-power/combat-sense", Some(3)),
            true,
        );
        add_power(
            &rules,
            &mut c,
            pick("adept-power/enhanced-accuracy", None),
            false,
        );
        // The last 0.25 pays for one with the only discount, not for another.
        let last = pick("adept-power/killing-hands", None);
        let next = pick("adept-power/critical-strike", None);
        assert!(affordable(&rules, &c, &last).is_some_and(|p| p.way));
        add_power(&rules, &mut c, last, false);
        assert_eq!(affordable(&rules, &c, &next), None);
        add_power(&rules, &mut c, next, false);
        let powers = &c.magic.as_ref().unwrap().powers;
        let discounts: Vec<bool> = powers.iter().map(|p| p.way).collect();
        assert_eq!(discounts, [false, false, true, false]);
    }
}
