use super::*;

/// The "Magic type" menu; "None" removes the magic.
pub(super) fn magic_type_menu(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let name = |id: &str| display_name(rules, "magic-types", id);
    let ids = rules
        .magic_types
        .iter()
        .filter(|t| allowed(rules, character, "magic-types", &t.id))
        .map(|t| &*t.id);
    let current = character.magic.as_ref().map(|m| &*m.kind);
    none_select("magic-type", name, ids, current, cx, set_magic_type)
}

/// The left column's width on the Magic tab.
pub(super) const FORM: f32 = 390.0;

/// The tradition, mentor and formulae, and the adept powers; `show_powers` picks one of
/// the two for a character with both.
pub(super) fn magic(
    rules: &Rules,
    character: &Character,
    show_powers: bool,
    cx: &mut Context<Persona>,
) -> Div {
    let Some(magic) = character.magic.as_ref() else {
        return div();
    };
    // Listed while set on another type too, so the report's error can be cleared.
    let has_powers = matches!(magic.kind.as_str(), ADEPT | MYSTIC_ADEPT)
        || !magic.powers.is_empty()
        || magic.power_points.is_some();
    let split = has_powers && magic.kind != ADEPT;
    let powers = has_powers && (show_powers || !split);
    let casting = !(split && powers);

    let way = way(rules, character, cx).filter(|_| powers || !split);
    let title = match (casting, way.is_some()) {
        (true, true) => "Tradition, Way and mentor",
        (true, false) => "Tradition and mentor",
        (false, true) => "Way and Power Points",
        (false, false) => "Power Points",
    };
    let mut form = div().v_flex().gap_2().child(heading(title, cx).text_base());
    if casting {
        form = tradition(rules, character, magic, form, cx);
    }
    form = form.children(way.map(|way| field("Way", way, cx)));
    if casting {
        form = mentor(rules, character, form, cx);
        form = priority_gifts(rules, character, magic, form, cx);
    }
    // An adept keeps those bought as a mystic adept until they are cleared here.
    if powers && (split || magic.power_points.is_some()) {
        form = form.child(field(
            "Power Points bought",
            bought_points(rules, character, cx),
            cx,
        ));
    }
    let mut left = div().v_flex().gap_6().child(form);
    let mut right = div().v_flex().gap_6();
    if powers {
        right = right.child(power_list(rules, character, &magic.powers, cx));
    }
    if casting {
        left = left
            .children(free_skills(rules, character, Attribute::Magic, cx))
            .children(tradition_values(rules, character, cx));
        right = right.children(formula_lists(rules, character, magic, cx));
    }
    if powers {
        left = left.children(power_bonuses(rules, character, &magic.powers, cx));
    }
    let page = columns(FORM, left, right).text_sm();
    if !split {
        return page;
    }
    let switch = view_switch(
        "magic-view",
        ["Spells and tradition", "Adept powers"].map(|l| TabItem::new().label(l)),
        usize::from(show_powers),
        cx,
        |this, i| this.show_powers = i == 1,
    );
    div()
        .v_flex()
        .gap_4()
        .child(div().h_flex().text_sm().child(switch))
        .child(page)
}

/// Aspect and tradition selects.
fn tradition(
    rules: &Rules,
    character: &Character,
    magic: &Magic,
    mut form: Div,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let kind = rules.magic_types.iter().find(|t| t.id == magic.kind);
    if let Some(kind) = kind.filter(|k| !k.aspects.is_empty()) {
        let aspects = kind
            .aspects
            .iter()
            .map(|a| {
                let aspect = a.clone();
                let action = rules_action(move |r, c| {
                    refit(r, c, |c| {
                        if let Some(m) = &mut c.magic {
                            m.aspect = Some(aspect.clone());
                        }
                    })
                });
                (name("skill-groups", a), action)
            })
            .collect();
        let label = magic
            .aspect
            .as_ref()
            .map_or("None".to_string(), |a| name("skill-groups", a));
        form = form.child(field("Aspect", menu("aspect", label, aspects, cx), cx));
    }
    // Listed while set on another type too, so the report's warning can be cleared.
    if !character.may_follow_tradition(rules) && magic.tradition.is_none() {
        return form;
    }
    let traditions = rules
        .traditions
        .iter()
        .filter(|t| allowed(rules, character, "traditions", &t.id))
        .map(|t| &*t.id);
    let select_tradition = none_select(
        "tradition",
        |id| name("traditions", id),
        traditions,
        magic.tradition.as_deref(),
        cx,
        set_tradition,
    );
    form.child(field("Tradition", select_tradition, cx))
}

/// What a caster's tradition sets: the Drain attributes and a spirit type per category.
fn tradition_values(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let tradition = character
        .tradition(rules)
        .filter(|_| character.follows_tradition(rules))?;
    let [a, b] = tradition.drain;
    let mut lines = vec![("Drain", format!("{a:?} + {b:?}"))];
    if let Some(spirits) = &tradition.spirits {
        let names = |ids: &[String]| {
            let names: Vec<_> = ids
                .iter()
                .map(|id| display_name(rules, "spirits", id))
                .collect();
            names.join(", ")
        };
        lines.extend([
            ("Combat", names(&spirits.combat)),
            ("Detection", names(&spirits.detection)),
            ("Health", names(&spirits.health)),
            ("Illusion", names(&spirits.illusion)),
            ("Manipulation", names(&spirits.manipulation)),
        ]);
    }
    let name = display_name(rules, "traditions", &tradition.id);
    let title = heading(format!("{name} tradition"), cx).text_base();
    Some(
        div().v_flex().child(title).children(
            lines
                .into_iter()
                .map(|(label, value)| line(label.into(), value, false, cx)),
        ),
    )
}

/// A mystic adept's stepper for the Power Points bought with Karma.
fn bought_points(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> AnyElement {
    let points = character.magic.as_ref().and_then(|m| m.power_points);
    let max = character.natural(rules, Attribute::Magic);
    stepper(
        "power-points".into(),
        points.unwrap_or(0),
        0..=max,
        cx,
        |_, c, v| {
            if let Some(m) = &mut c.magic {
                m.power_points = (v > 0).then_some(v);
            }
        },
    )
    .into_any_element()
}

/// The free spells swapped for Karma and the free skill group.
fn priority_gifts(
    rules: &Rules,
    character: &Character,
    magic: &Magic,
    mut form: Div,
    cx: &mut Context<Persona>,
) -> Div {
    // Only mastery qualities use the Karma; listed while set, so the report's error
    // or warning can be cleared.
    let mastery = character.qualities.iter().any(|q| is_mastery(rules, q));
    let spells = character.magic_option(rules).map_or(0, |o| o.spells);
    if magic.swapped_spells > 0 || spells > 0 && mastery {
        let max = u8::try_from(spells).unwrap_or(u8::MAX);
        let swapped = stepper(
            "swapped-spells".into(),
            magic.swapped_spells,
            0..=max,
            cx,
            |_, c, v| {
                if let Some(m) = &mut c.magic {
                    m.swapped_spells = v;
                }
            },
        );
        form = form.child(field(
            "Free spells swapped for mastery Karma",
            swapped.into_any_element(),
            cx,
        ));
    }
    if let Some(aspect) = &magic.aspect {
        let free = character.free_group_rating(rules, aspect);
        if free > 0 {
            let group = display_name(rules, "skill-groups", aspect);
            form = form.child(field("Free skill group", format!("{group} {free}"), cx));
        }
    }
    form
}

/// How many formulae are learned, then the spells, rituals and preparations.
fn formula_lists(
    rules: &Rules,
    character: &Character,
    magic: &Magic,
    cx: &mut Context<Persona>,
) -> Vec<Div> {
    // Ruling (user): each list needs the skill that uses it; learned ones stay
    // listed after a type change so they can be removed.
    let available = |skill: &str| character.skill_id_available(rules, skill);
    let mut lists = Vec::new();
    let spells = available("spellcasting");
    if spells || !magic.spells.is_empty() {
        let labels = ["Spells", "spell-add", "Add spell", "No spells learned"];
        let learned = &magic.spells;
        lists.push(formulae(
            rules, character, labels, spells, learned, SPELLS, cx,
        ));
    }
    let rituals = available("ritual-spellcasting");
    if rituals || !magic.rituals.is_empty() {
        lists.push(ritual_list(rules, character, rituals, &magic.rituals, cx));
    }
    let preparations = available("alchemy");
    if preparations || !magic.preparations.is_empty() {
        let labels = [
            "Preparations",
            "preparation-add",
            "Add preparation",
            "No preparations learned",
        ];
        let learned = &magic.preparations;
        lists.push(formulae(
            rules,
            character,
            labels,
            preparations,
            learned,
            PREPARATIONS,
            cx,
        ));
    }
    if !lists.is_empty() {
        let (free, max) = character.formula_limits(rules);
        let learned = character.formulae();
        let about = format!("{learned} formulae learned: {free} free, at most {max}");
        lists.insert(0, muted(about, cx));
    }
    lists
}

/// Way select, listed while an allowed book offers the character one.
fn way(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<AnyElement> {
    let name = |id: &str| display_name(rules, "qualities", id);
    let ways: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| q.way.is_some())
        .filter(|q| character.meets_requires(rules, q.requires.as_ref()))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .map(|q| &*q.id)
        .collect();
    let current = character.qualities.iter().find(|q| is_way(rules, q));
    // Listed while set on another type too, so the report's error can be cleared.
    if ways.is_empty() && current.is_none() {
        return None;
    }
    let current = current.map(|q| &*q.id);
    Some(none_select("way", name, ways, current, cx, |r, c, id| {
        set_way(r, c, id.as_deref())
    }))
}

/// Replaces the Way; the old one's discounts go with it, and a Way that brings a
/// mentor takes the place of the Mentor Spirit quality.
pub(super) fn set_way(rules: &Rules, c: &mut Character, id: Option<&str>) {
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

/// A new tradition drops the free power picks only the old one granted.
fn set_tradition(rules: &Rules, c: &mut Character, id: Option<String>) {
    if let Some(m) = &mut c.magic {
        m.tradition = id;
    }
    drop_lost_powers(rules, c);
}

/// Which mentors the quality brings, if any.
fn mentor_kind(rules: &Rules, pick: &QualityPick) -> Option<MentorKind> {
    rules.qualities.iter().find(|q| q.id == pick.id)?.mentor
}

/// Mentor select (the Mentor Spirit quality's or the Way's), a mystic adept's
/// advantage side, and the mentor's skill choice; a new mentor or side
/// drops the free power picks it no longer grants.
fn mentor(rules: &Rules, character: &Character, mut form: Div, cx: &mut Context<Persona>) -> Div {
    let pick = character
        .qualities
        .iter()
        .find(|q| mentor_kind(rules, q).is_some());
    if pick.is_none() && character.magic_attribute(rules) != Some(Attribute::Magic) {
        return form;
    }
    let animals = pick.and_then(|p| mentor_kind(rules, p)) == Some(MentorKind::Animal);
    let ids = rules
        .mentor_spirits
        .iter()
        .filter(|m| m.animal || !animals)
        .filter(|m| allowed(rules, character, "mentor-spirits", &m.id))
        .filter(|m| character.meets_requires(rules, m.requires.as_ref()))
        .map(|m| &*m.id);
    let current = pick.and_then(|p| p.mentor.as_deref());
    let quality = pick.map_or(MENTOR_SPIRIT, |p| &p.id).to_owned();
    let id = quality.clone();
    let select_mentor = none_select(
        "mentor",
        |id| display_name(rules, "mentor-spirits", id),
        ids,
        current,
        cx,
        move |r, c, mentor| set_mentor(r, c, &id, mentor),
    );
    form = form.child(field("Mentor spirit", select_mentor, cx));
    let Some(pick) = pick else {
        return form;
    };
    let mystic = character
        .magic
        .as_ref()
        .is_some_and(|m| m.kind == MYSTIC_ADEPT);
    if mystic && !is_way(rules, pick) || pick.side.is_some() {
        let side_name = |s: Option<MentorSide>| match s {
            None => "None",
            Some(MentorSide::Magician) => "Magician",
            Some(MentorSide::Adept) => "Adept",
        };
        let options = [None, Some(MentorSide::Magician), Some(MentorSide::Adept)]
            .map(|s| (side_name(s).to_string(), s))
            .into();
        let id = quality.clone();
        let side = select(
            "mentor-side",
            side_name(pick.side).into(),
            options,
            cx,
            move |r, c, s| {
                if let Some(q) = c.qualities.iter_mut().find(|q| q.id == id) {
                    q.side = s;
                    q.advantage = None;
                }
                drop_lost_powers(r, c);
            },
        );
        form = form.child(field("Mentor advantage", side, cx));
    }
    let mentor = character.mentor(rules, pick);
    let magician = character
        .mentor_sides(rules, pick)
        .contains(&MentorSide::Magician);
    let alternatives = mentor.filter(|m| magician && !m.magician_choice.is_empty());
    if alternatives.is_some() || pick.advantage.is_some() {
        let mentor = pick.mentor.as_deref().unwrap_or_default();
        let name = |id: &str| choice_name(rules, "mentor-spirits", mentor, id);
        let ids = alternatives
            .iter()
            .flat_map(|m| m.magician_choice.keys())
            .map(String::as_str);
        let id = quality.clone();
        let advantage = none_select(
            "mentor-magician-advantage",
            name,
            ids,
            pick.advantage.as_deref(),
            cx,
            move |_, c, advantage| {
                if let Some(q) = c.qualities.iter_mut().find(|q| q.id == id) {
                    q.advantage = advantage;
                }
            },
        );
        form = form.child(field("Magician advantage", advantage, cx));
    }
    if mentor.is_some_and(|m| !m.skill_choice.is_empty()) || pick.skill.is_some() {
        // shortcut: no exotic skill is offered yet, so none needs a detail.
        let offered = rules
            .skills
            .iter()
            .filter(|s| !s.specific && mentor.is_some_and(|m| mentor_offers_skill(m, s)))
            .filter(|s| allowed(rules, character, "skills", &s.id))
            .map(|s| &*s.id);
        let current = pick.skill.as_deref();
        let skill = none_select(
            "mentor-skill",
            |id| display_name(rules, "skills", id),
            offered,
            current,
            cx,
            move |_, c, id| {
                if let Some(q) = c.qualities.iter_mut().find(|q| q.id == quality) {
                    q.skill = id;
                }
            },
        );
        form = form.child(field("Mentor skill", skill, cx));
    }
    form
}

/// Gives the quality this mentor; without one the Mentor Spirit quality goes, a
/// Way stays and the report asks for its mentor.
pub(super) fn set_mentor(rules: &Rules, c: &mut Character, quality: &str, mentor: Option<String>) {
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

/// Drops the free power picks neither the mentor nor the tradition grants any more.
fn drop_lost_powers(rules: &Rules, c: &mut Character) {
    let lost: Vec<PowerPick> = c.mentor_powers(rules).0.into_iter().cloned().collect();
    if let Some(m) = &mut c.magic {
        m.powers.retain(|p| !lost.contains(p));
    }
}

/// The power's name with its choice.
pub(super) fn power_label(rules: &Rules, pick: &PowerPick) -> String {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let choice = pick
        .attribute
        .map(|a| format!("{a:?}"))
        .or(pick
            .skill
            .as_deref()
            .map(|s| skill_label(rules, s, &pick.detail)))
        .or(pick.limit.map(|l| format!("{l:?}")))
        .or(pick.element.as_deref().map(|e| name("elements", e)))
        .or(pick.detail.clone());
    // Book names like "Improved Ability (Skill)" name the choice; the pick fills it in.
    let power = name("adept-powers", &pick.id);
    match choice {
        Some(c) => {
            let base = power.strip_suffix(')').and_then(|p| p.rsplit_once(" ("));
            format!("{} ({c})", base.map_or(power.as_str(), |(b, _)| b))
        }
        None => power,
    }
}

/// What the powers alone add, and which of them the app can't work out.
fn power_bonuses(
    rules: &Rules,
    character: &Character,
    picks: &[PowerPick],
    cx: &App,
) -> Option<Div> {
    let (mut always, mut situational) = (Vec::new(), Vec::new());
    for bonus in character.power_bonuses(rules) {
        let order = match bonus.to {
            BonusTo::Attribute(_) => 0,
            BonusTo::Limit(_) | BonusTo::Stat(_) => 1,
            BonusTo::Pool(_) | BonusTo::Situation => 2,
            BonusTo::Skill(_) => 3,
        };
        let text = bonus_text(rules, &bonus);
        match bonus.when {
            Some(_) => situational.push(text),
            None => always.push((order, text)),
        }
    }
    always.sort();
    situational.sort();
    let mut missing: Vec<_> = picks
        .iter()
        .filter(|p| {
            let power = rules.adept_powers.iter().find(|a| a.id == p.id);
            power.is_some_and(|a| a.unmodelled)
        })
        .map(|p| power_label(rules, p))
        .collect();
    missing.sort();
    missing.dedup();
    let outdone = picks
        .iter()
        .filter_map(|p| outdone_text(rules, character, p));
    let outdone: Vec<_> = outdone.collect();
    if always.is_empty() && situational.is_empty() && missing.is_empty() && outdone.is_empty() {
        return None;
    }
    let block = div()
        .v_flex()
        .child(heading("Power bonuses", cx).text_base())
        .children(
            always
                .into_iter()
                .map(|(_, (label, value))| line(label, value, false, cx)),
        )
        .children(
            situational
                .into_iter()
                .map(|(label, value)| long_line(label, value, cx)),
        )
        .children(outdone.into_iter().map(|text| muted(text, cx).pt_2()));
    Some(if missing.is_empty() {
        block
    } else {
        block.child(muted(format!("Not calculated: {}", missing.join(", ")), cx).pt_2())
    })
}

/// "Improved Reflexes gives way to Wired reflexes, which is in use", for a power that would
/// raise Reaction or Initiative beside an implant.
fn outdone_text(rules: &Rules, character: &Character, pick: &PowerPick) -> Option<String> {
    let implant = character.outdone_by(rules, pick)?;
    let (power, implant) = (power_label(rules, pick), gear_label(rules, implant));
    Some(format!("{power} gives way to {implant}, which is in use"))
}

/// A `line` whose label may wrap.
fn long_line(label: String, value: String, cx: &App) -> Div {
    ruled_row(cx)
        .gap_4()
        .py_1()
        .child(muted(label, cx).flex_1().min_w_0())
        .child(div().flex_none().child(value))
}

/// What the bonus goes to, or its condition, and how much it is.
pub(super) fn bonus_text(rules: &Rules, bonus: &SourceBonus) -> (String, String) {
    let by = match bonus.to {
        // There is no amount to it.
        BonusTo::Stat(Stat::NoWoundModifiers) => String::new(),
        _ => by_text(bonus.kind, bonus.by),
    };
    // Conditions name their tests themselves.
    let label = match (bonus.when, &bonus.to) {
        (Some(condition), _) => display_name(rules, "conditions", condition),
        (None, BonusTo::Attribute(a)) => format!("{a:?}"),
        (None, BonusTo::Limit(l)) => format!("{l:?} limit"),
        (None, BonusTo::Stat(stat)) => match stat {
            Stat::InitiativeDice => "Initiative dice".into(),
            Stat::ConditionMonitors => "Both condition monitors".into(),
            Stat::WoundBoxesIgnored => "Ignored for wound modifiers".into(),
            Stat::FreeSpells => "Free spells".into(),
            Stat::NoWoundModifiers => "No wound modifiers".into(),
            stat => format!("{stat:?}"),
        },
        (None, BonusTo::Skill(SkillKey::Active(id, detail))) => {
            skill_label(rules, id, &detail.map(str::to_owned))
        }
        (None, BonusTo::Skill(SkillKey::Knowledge(name))) => (*name).to_owned(),
        (None, BonusTo::Pool(PoolTarget::Test(test))) => match test {
            Test::ToxinResistance => "Toxin Resistance".into(),
            Test::DamageResistance => "Damage Resistance".into(),
            test => format!("{test:?}"),
        },
        (None, BonusTo::Pool(pool)) => format!("{pool:?}"),
        (None, BonusTo::Situation) => "Situational".into(),
    };
    (label, by)
}

/// Column widths of the powers; the name takes the rest.
const COST: f32 = 36.0;
const DISCOUNT: f32 = 52.0;

/// The table of adept powers and an "Add power" picker that hides choices already taken.
fn power_list(
    rules: &Rules,
    character: &Character,
    picks: &[PowerPick],
    cx: &mut Context<Persona>,
) -> Div {
    let (spent, available) = character.power_points(rules);
    let mut about = format!("{spent} of {available} Power Points");
    let discounts = picks.iter().filter(|p| p.way).count();
    let max_discounts = character.way_discount_max(rules);
    // Listed while set without a Way too, so the check's error can be cleared.
    let discounted = character.way(rules).is_some() || discounts > 0;
    let mut header = head_row(cx)
        .gap_2p5()
        .pl_2()
        .child(div().flex_1().child("Power"))
        .child(cell(STEPPER).child("Level"))
        .child(cell(COST).child("Cost"));
    if discounted {
        about += &format!(", {discounts} of {max_discounts} discounts");
        header = header.child(cell(DISCOUNT).child("Discount"));
    }
    let mut rows = Vec::new();
    if !picks.is_empty() {
        rows.push(header.child(cell(REMOVE)));
    }
    for (i, pick) in picks.iter().enumerate() {
        let level = match pick.level {
            // Free levels are fixed by their source; bought ones stack on a separate pick.
            Some(value) if pick.mentor => muted(value.to_string(), cx).w(px(STEPPER)),
            Some(value) => {
                let max = character.power_level_max(rules, pick);
                cell(STEPPER).child(stepper(
                    format!("power-{i}-level"),
                    value,
                    1..=max,
                    cx,
                    move |_, c, v| {
                        if let Some(p) = c.magic.as_mut().and_then(|m| m.powers.get_mut(i)) {
                            p.level = Some(v);
                        }
                    },
                ))
            }
            None => cell(STEPPER),
        };
        let cost = if pick.mentor {
            "free".into()
        } else {
            power_cost(rules, pick).map_or(String::new(), |cost| cost.to_string())
        };
        let mut row = ruled_row(cx)
            .gap_2p5()
            .pl_2()
            .child(name_cell(
                power_label(rules, pick),
                String::new(),
                false,
                cx,
            ))
            .child(level)
            .child(muted(cost, cx).w(px(COST)));
        if discounted {
            let mut discount = cell(DISCOUNT);
            if pick.way || character.way_discount_problem(rules, pick).is_none() {
                let toggle = checkbox(format!("power-{i}-way"), pick.way, cx, move |_, c, on| {
                    if let Some(p) = c.magic.as_mut().and_then(|m| m.powers.get_mut(i)) {
                        p.way = on;
                    }
                })
                .disabled(!pick.way && discounts >= max_discounts);
                discount = discount.child(with_tooltip(
                    format!("power-{i}-way-about"),
                    "The Way halves the cost of one level",
                    toggle,
                ));
            }
            row = row.child(discount);
        }
        let remove = remove_magic(format!("power-{i}"), cx, move |m| {
            m.powers.remove(i);
        });
        rows.push(row.child(cell(REMOVE).child(remove)));
    }
    let powers = rules
        .adept_powers
        .iter()
        .filter(|power| character.meets_requires(rules, power.requires.as_ref()))
        .filter_map(|power| {
            let base = PowerPick {
                id: power.id.clone(),
                level: power.cost.is_none().then_some(1),
                ..Default::default()
            };
            power_offer(rules, character, power, base)
        })
        .collect();
    let free = character.mentor_powers(rules).1;
    let mut ids: Vec<&String> = free.iter().flat_map(|f| f.powers).collect();
    ids.sort();
    ids.dedup();
    let free_powers = ids
        .into_iter()
        .filter_map(|id| rules.adept_powers.iter().find(|p| p.id == *id))
        .flat_map(|power| {
            let mut levels: Vec<Option<u8>> = free
                .iter()
                .filter(|f| f.powers.contains(&power.id))
                .flat_map(|f| f.levels(power))
                .collect();
            levels.sort();
            levels.dedup();
            levels.into_iter().map(move |level| (power, level))
        })
        .filter_map(|(power, level)| {
            let base = PowerPick {
                id: power.id.clone(),
                level,
                mentor: true,
                ..Default::default()
            };
            power_offer(rules, character, power, base)
        })
        .collect();
    let add_free = picker("mentor-power-add", "Add free power", free_powers, cx);
    let add = picker("power-add", "Add power", powers, cx);
    let add = add_free.into_iter().chain(add).collect();
    let head = list_head("Adept powers", about, add, cx);
    magic_list(head, rows, "No powers chosen", cx)
}

/// Whether the pick can be added beside those listed; a free one also has to be granted.
fn power_open(rules: &Rules, character: &Character, power: &AdeptPower, pick: &PowerPick) -> bool {
    let mut listed = character.magic.iter().flat_map(|m| &m.powers);
    let clash = listed.any(|p| p.clashes(pick, power.per_level.is_some()));
    let granted = |pick| {
        let (_, free) = character.mentor_powers(rules);
        free.iter().any(|f| f.grants(rules, pick))
    };
    !clash && (!pick.mentor || granted(pick))
}

/// A power's entry in a picker; `None` when none of its choices is left.
fn power_offer(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    base: PowerPick,
) -> Option<Offer> {
    if !allowed(rules, character, "adept-powers", &power.id) {
        return None;
    }
    let picks: Vec<PowerPick> = power_choices(rules, character, power, &base)
        .into_iter()
        .map(|(_, pick)| pick)
        .collect();
    if picks.is_empty() {
        return None;
    }
    let price = match (power.cost_at(Some(1)), base.mentor) {
        (_, true) => "free".into(),
        (Some(cost), _) if power.per_level.is_some() => format!("{cost} per level"),
        (Some(cost), _) if !power.levels.is_empty() => format!("{cost} and up"),
        (Some(cost), _) => cost.to_string(),
        (None, _) => String::new(),
    };
    let mut label = display_name(rules, "adept-powers", &power.id);
    if let (true, Some(level)) = (base.mentor, base.level) {
        label = format!("{label} {level}");
    }
    // The Way may list, and so discount, only some of the choices.
    let way = |p: &PowerPick| character.way_discount_problem(rules, p).is_none();
    let pays = |p: &PowerPick| affordable(rules, character, p).is_some();
    Some(Offer {
        note: price,
        tag: picks
            .iter()
            .any(way)
            .then_some(("Way", "The Way can halve the cost of one level")),
        affordable: (!base.mentor).then(|| picks.iter().any(pays)),
        ..Offer::new(
            label,
            Pick::Show {
                select: Rc::new(move |this, _, _| this.power_draft = Some(base.clone())),
                details: Rc::new(power_details),
            },
        )
    })
}

/// `base` with each of the power's choices still open, by name; as it is for a power
/// without one, or with one to type.
fn power_choices(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    base: &PowerPick,
) -> Vec<(String, PowerPick)> {
    let choices: Vec<(String, PowerPick)> = match power.choice {
        None | Some(PowerChoice::Detail) => vec![(String::new(), base.clone())],
        Some(PowerChoice::Attribute) => {
            enum_choices(AttributeKind::Physical.attributes(), |a| PowerPick {
                attribute: Some(a),
                ..base.clone()
            })
        }
        Some(PowerChoice::Limit) => enum_choices(&LIMITS, |l| PowerPick {
            limit: Some(l),
            ..base.clone()
        }),
        Some(PowerChoice::Element) => rules
            .elements
            .iter()
            .filter(|e| power.allows_element(e) && allowed(rules, character, "elements", &e.id))
            .map(|e| {
                let pick = PowerPick {
                    element: Some(e.id.clone()),
                    ..base.clone()
                };
                (display_name(rules, "elements", &e.id), pick)
            })
            .collect(),
        Some(PowerChoice::Skill) => {
            skill_options(rules, character, |s| power_allows_skill(power, s))
                .into_iter()
                .map(|(skill, detail)| {
                    let label = skill_label(rules, &skill, &detail);
                    let pick = PowerPick {
                        skill: Some(skill),
                        detail,
                        ..base.clone()
                    };
                    (label, pick)
                })
                .collect()
        }
    };
    let open = |(_, pick): &(String, PowerPick)| power_open(rules, character, power, pick);
    choices.into_iter().filter(open).collect()
}

/// The character with the power added, unless it is listed already, and the pick as
/// it is added: at most at the highest level it can have.
fn with_power(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    mut pick: PowerPick,
) -> (Character, PowerPick) {
    let per_level = power.per_level.is_some();
    let add = |pick: &PowerPick| {
        let mut after = character.clone();
        add_power(rules, &mut after, pick.clone(), per_level);
        after
    };
    let max = add(&pick).power_level_max(rules, &pick);
    pick.level = pick.level.map(|level| level.min(max));
    let added = affordable(rules, character, &pick).unwrap_or(pick);
    (add(&added), added)
}

/// The selected power's level, choice, cost and bonuses, and the button that adds it.
fn power_details(
    this: &Persona,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Option<Details> {
    let rules = this.rules.as_ref().as_ref().ok()?;
    let character = this.character.as_ref()?;
    let mut pick = this.power_draft.clone()?;
    let power = rules.adept_powers.iter().find(|p| p.id == pick.id)?;
    let title = display_name(rules, "adept-powers", &power.id);
    let mut body = div().v_flex().child(div().font_semibold().child(title));
    let mut missing = None;
    match power.choice {
        None => {}
        Some(PowerChoice::Detail) => {
            body = body.child(text_line("Name".into(), text, cx));
            let typed = text.read(cx).value().trim().to_string();
            if typed.is_empty() {
                missing = Some(not_typed("Name"));
            } else {
                pick.detail = Some(typed);
                if !power_open(rules, character, power, &pick) {
                    missing = Some("Already listed".into());
                }
            }
        }
        Some(choice) => {
            let title = format!("{choice:?}");
            let choices = power_choices(rules, character, power, &pick);
            let chosen = choices.iter().find(|(_, p)| p.same_choice(&pick));
            if chosen.is_none() {
                missing = Some(not_chosen(&title));
            }
            let label = chosen.map_or("Choose…".into(), |(label, _)| label.clone());
            let items = choices.into_iter().map(|(label, pick)| {
                let set: MenuAction = Rc::new(move |this, _, cx| {
                    this.power_draft = Some(pick.clone());
                    cx.notify();
                });
                (label, set)
            });
            let choice = menu("draft-choice", label, items.collect(), cx);
            body = body.child(line(title, choice, false, cx));
        }
    }
    let (after, pick) = with_power(rules, character, power, pick);
    if let Some(level) = pick.level.filter(|_| !pick.mentor) {
        let max = after.power_level_max(rules, &pick);
        let steps = steps("draft-level".into(), level, 1..=max, cx, |this, cx, n| {
            if let Some(draft) = &mut this.power_draft {
                draft.level = Some(n);
                cx.notify();
            }
        });
        body = body.child(line("Level".into(), steps, false, cx));
    }
    if missing.is_none() {
        // Of this power alone.
        let mut alone = after.clone();
        if let Some(m) = &mut alone.magic {
            m.powers = vec![pick.clone()];
        }
        let bonuses = alone.power_bonuses(rules);
        let bonuses = bonuses.iter().map(|bonus| bonus_text(rules, bonus));
        body = body.children(bonuses.map(|(label, by)| long_line(label, by, cx)));
        let outdone = outdone_text(rules, &after, &pick);
        body = body.children(outdone.map(|text| muted(text, cx).py_1()));
    }
    if power.unmodelled {
        body = body.child(muted("Not calculated by the app", cx).py_1());
    }
    if pick.mentor {
        body = body.child(line("Cost".into(), "free", false, cx));
    } else {
        let cost = power_cost(rules, &pick).map_or(String::new(), |cost| cost.to_string());
        let label = if pick.way {
            "Cost, discounted by the Way"
        } else {
            "Cost"
        };
        let (spent, available) = after.power_points(rules);
        let left = available - spent;
        body = body.child(line(label.into(), cost, false, cx)).child(line(
            "Power Points left after".into(),
            left.to_string(),
            left < 0.0,
            cx,
        ));
    }
    let source = source_text(rules, "adept-powers", &power.id);
    let body = body.children(source.map(|(label, s)| line(label.into(), s, false, cx)));
    let per_level = power.per_level.is_some();
    let add: MenuAction = Rc::new(move |this, _, cx| {
        edit_with_rules(this, cx, |r, c| add_power(r, c, pick.clone(), per_level))
    });
    Some(Details {
        body: body.into_any_element(),
        button: "Add",
        action: missing.map_or(Ok(add), Err),
    })
}

/// The pick if the Power Points left pay for it, with the Way's discount when they
/// only do so then.
fn affordable(rules: &Rules, character: &Character, pick: &PowerPick) -> Option<PowerPick> {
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

/// A label and pick for each value.
fn enum_choices<T: Copy + std::fmt::Debug>(
    values: &[T],
    pick: impl Fn(T) -> PowerPick,
) -> Vec<(String, PowerPick)> {
    values
        .iter()
        .map(|&v| (format!("{v:?}"), pick(v)))
        .collect()
}

/// Adds the power pick unless one it clashes with is listed, discounted if that is
/// what makes it affordable.
fn add_power(rules: &Rules, c: &mut Character, pick: PowerPick, per_level: bool) {
    let pick = affordable(rules, c, &pick).unwrap_or(pick);
    if let Some(m) = &mut c.magic
        && !m.powers.iter().any(|p| p.clashes(&pick, per_level))
    {
        m.powers.push(pick);
    }
}

/// The magic option's free skills, with Add and Remove, in the tab of the
/// type's special `attribute`.
pub(super) fn free_skills(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    if character.magic_attribute(rules)? != attribute {
        return None;
    }
    let magic = character.magic.as_ref()?;
    let choice = character.magic_option(rules)?.free_skills.as_ref()?;
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let about = format!(
        "{} of {} at rating {}",
        magic.free_skills.len(),
        choice.count,
        choice.rating
    );
    let rows: Vec<_> = magic
        .free_skills
        .iter()
        .enumerate()
        .map(|(i, skill)| {
            let id = format!("free-skill-{i}");
            magic_row(name("skills", skill), String::new(), id, cx, move |m| {
                m.free_skills.remove(i);
            })
        })
        .collect();
    // A free skill names one pick, so an exotic skill needs exactly one detail.
    let free = choice.rating;
    let mut candidates: Vec<_> = rules
        .skills
        .iter()
        .filter(|s| {
            character.free_skill_allowed(rules, &s.id)
                && allowed(rules, character, "skills", &s.id)
                && (!s.specific || character.skills.iter().filter(|p| p.id == s.id).count() == 1)
        })
        .map(|s| {
            let rating = free.max(character.skill_rating(rules, &s.id, None));
            (name("skills", &s.id), (s.id.clone(), rating))
        })
        .collect();
    candidates.sort_by_cached_key(|(name, _)| name.to_lowercase());
    let mut add = Vec::new();
    if !candidates.is_empty() {
        add.push(select(
            "free-skill-add",
            "Add free skill".to_string(),
            candidates,
            cx,
            move |_, c, (id, rating)| add_free_skill(c, id, rating, free),
        ));
    }
    let head = list_head("Free skills", about, add, cx);
    Some(magic_list(head, rows, "No free skills chosen", cx))
}

type FormulaList = fn(&mut Magic) -> &mut Vec<Formula>;
const SPELLS: FormulaList = |m| &mut m.spells;
const PREPARATIONS: FormulaList = |m| &mut m.preparations;

/// Learned spells or preparations; each version of a spell is learned on its own.
fn formulae(
    rules: &Rules,
    character: &Character,
    [title, add_id, add_label, none]: [&'static str; 4],
    available: bool,
    learned: &[Formula],
    list: FormulaList,
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "spells", id);
    let rows: Vec<_> = learned
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let spell = rules.spells.iter().find(|s| s.id == f.id);
            let category = spell.map_or(String::new(), |s| format!("{:?}", s.category));
            let label = formula_label(rules, f);
            magic_row(label, category, format!("{title}-{i}"), cx, move |m| {
                list(m).remove(i);
            })
        })
        .collect();
    let spells = rules
        .spells
        .iter()
        .filter(|s| available && allowed(rules, character, "spells", &s.id))
        .filter(|s| character.meets_requires(rules, s.requires.as_ref()))
        .filter_map(|s| {
            let known = |attribute, detail: Option<&str>| {
                learned.iter().any(|f| {
                    f.id == s.id && f.attribute == attribute && f.detail.as_deref() == detail
                })
            };
            let id = s.id.clone();
            let add: Learn = Rc::new(move |c, attribute, detail| {
                let id = id.clone();
                learn(
                    c,
                    list,
                    Formula {
                        id,
                        attribute,
                        detail,
                    },
                )
            });
            let category = format!("{:?}", s.category);
            let offer = version_offer(rules, character, name(&s.id), s.version, known, add)?;
            let source = source_text(rules, "spells", &s.id);
            Some(Offer {
                note: category.clone(),
                about: [("Category", category.clone())]
                    .into_iter()
                    .chain(source)
                    .collect(),
                group: Some(category),
                ..offer
            })
        })
        .collect();
    let add = picker(add_id, add_label, spells, cx).into_iter().collect();
    let head = list_head(title, learned.len().to_string(), add, cx);
    magic_list(head, rows, none, cx)
}

/// Learns a spell or ritual in the given version (attribute, detail).
type Learn = Rc<dyn Fn(&mut Character, Option<Attribute>, Option<String>)>;

/// The picker entry for a spell or ritual with its unlearned versions; `None` when
/// nothing is left.
fn version_offer(
    rules: &Rules,
    character: &Character,
    label: String,
    version: Option<SpellVersion>,
    known: impl Fn(Option<Attribute>, Option<&str>) -> bool,
    add: Learn,
) -> Option<Offer> {
    let item = |attribute: Option<Attribute>, detail: Option<String>| -> MenuAction {
        let add = add.clone();
        Rc::new(move |this, _, cx| {
            let detail = detail.clone();
            this.edit(cx, |c| add(c, attribute, detail))
        })
    };
    let pick = match version {
        None => (!known(None, None)).then(|| Pick::Add(item(None, None)))?,
        Some(SpellVersion::Attribute) => {
            let open = |a: &Attribute| *a != Attribute::Edge && !known(Some(*a), None);
            let versions = NATURAL.into_iter().filter(open);
            let versions = versions.map(|a| (format!("{a:?}"), item(Some(a), None)));
            Pick::Choose("Attribute", versions.collect())
        }
        Some(SpellVersion::Spirit) => {
            let spirits = rules.spirits.iter();
            let versions = spirits
                .filter(|s| allowed(rules, character, "spirits", &s.id))
                .filter(|s| !known(None, Some(&s.id)))
                .map(|s| {
                    let name = display_name(rules, "spirits", &s.id);
                    (name, item(None, Some(s.id.clone())))
                });
            Pick::Choose("Spirit", versions.collect())
        }
        Some(SpellVersion::Detail) => Pick::Name(
            asked_version(&label),
            Rc::new(move |this, cx, detail| {
                let add = add.clone();
                this.edit(cx, |c| add(c, None, Some(detail)))
            }),
        ),
    };
    let none = matches!(&pick, Pick::Choose(_, versions) if versions.is_empty());
    (!none).then(|| Offer::new(label, pick))
}

/// What the brackets of a name such as "Detect [Life Form]" ask for.
fn asked_version(name: &str) -> String {
    let inside = name
        .split_once('[')
        .and_then(|(_, rest)| rest.split_once(']'));
    inside.map_or("Version", |(asked, _)| asked).to_string()
}

/// "Name (version)" for a learned spell, ritual or complex form.
pub(super) fn versioned(name: String, version: Option<String>) -> String {
    match version {
        Some(v) => format!("{name} ({v})"),
        None => name,
    }
}

pub(super) fn formula_label(rules: &Rules, f: &Formula) -> String {
    let version = f.attribute.map(|a| format!("{a:?}")).or(f.detail.clone());
    versioned(display_name(rules, "spells", &f.id), version)
}

pub(super) fn ritual_label(rules: &Rules, pick: &RitualPick) -> String {
    let detail = match ritual_spirit(rules, pick) {
        Some(spirit) => Some(display_name(rules, "spirits", spirit)),
        None => pick.detail.clone(),
    };
    versioned(display_name(rules, "rituals", &pick.id), detail)
}

/// Adds the pick unless that version is already learned.
pub(super) fn learn<T: PartialEq>(c: &mut Character, list: fn(&mut Magic) -> &mut Vec<T>, pick: T) {
    if let Some(m) = &mut c.magic {
        let learned = list(m);
        if !learned.contains(&pick) {
            learned.push(pick);
        }
    }
}

fn ritual_list(
    rules: &Rules,
    character: &Character,
    available: bool,
    learned: &[RitualPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "rituals", id);
    let rows: Vec<_> = learned
        .iter()
        .enumerate()
        .map(|(i, pick)| {
            let label = ritual_label(rules, pick);
            magic_row(label, String::new(), format!("ritual-{i}"), cx, move |m| {
                m.rituals.remove(i);
            })
        })
        .collect();
    let rituals = rules
        .rituals
        .iter()
        .filter(|r| available && allowed(rules, character, "rituals", &r.id))
        .filter(|r| character.meets_requires(rules, r.requires.as_ref()))
        .filter_map(|r| {
            let known = |_, detail: Option<&str>| {
                learned
                    .iter()
                    .any(|p| p.id == r.id && p.detail.as_deref() == detail)
            };
            let id = r.id.clone();
            let add: Learn = Rc::new(move |c, _, detail| {
                let id = id.clone();
                learn(c, |m| &mut m.rituals, RitualPick { id, detail })
            });
            let offer = version_offer(rules, character, name(&r.id), r.version, known, add)?;
            let source = source_text(rules, "rituals", &r.id);
            Some(Offer {
                about: source.into_iter().collect(),
                ..offer
            })
        })
        .collect();
    let add = picker("ritual-add", "Add ritual", rituals, cx);
    let add = add.into_iter().collect();
    let head = list_head("Rituals", learned.len().to_string(), add, cx);
    magic_list(head, rows, "No rituals learned", cx)
}

/// A list under its title line; `none` stands in for the rows of an empty one.
pub(super) fn magic_list(head: Div, rows: Vec<Div>, none: &'static str, cx: &App) -> Div {
    let list = div().v_flex().child(head);
    if rows.is_empty() {
        list.child(muted(none, cx).pt_2())
    } else {
        list.children(rows)
    }
}

/// A magic list row: name, a note and Remove.
pub(super) fn magic_row(
    label: String,
    about: String,
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Magic) + 'static,
) -> Div {
    ruled_row(cx)
        .gap_2p5()
        .pl_2()
        .child(name_cell(label, about, false, cx))
        .child(remove_magic(id, cx, remove))
}

fn remove_magic(
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&mut Magic) + 'static,
) -> impl IntoElement {
    remove_button(format!("{id}-remove"), cx, move |this, _, cx| {
        this.edit(cx, |c| {
            if let Some(m) = &mut c.magic {
                remove(m);
            }
        })
    })
}

/// A new type keeps an aspect it allows, else takes its first, and the learned
/// formulae; it starts without free skills.
pub(super) fn set_magic_type(rules: &Rules, c: &mut Character, kind: Option<String>) {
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

/// The skill's pick rises to `rating` at least; its points stay within the ranks
/// above the free rating.
fn add_free_skill(c: &mut Character, id: String, rating: u8, free: u8) {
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
    fn power_bonuses_are_named() {
        let (rules, mut c) = rules_and_human();
        let mut texts = |id: &str, level| {
            let pick = PowerPick {
                id: id.into(),
                level,
                attribute: Some(Attribute::Agility),
                skill: Some("pistols".into()),
                limit: Some(Limit::Mental),
                ..Default::default()
            };
            c.magic = Some(Magic {
                kind: ADEPT.into(),
                powers: vec![pick],
                ..Default::default()
            });
            let mut texts: Vec<_> = c
                .power_bonuses(&rules)
                .iter()
                .map(|b| (b.when.is_some(), bonus_text(&rules, b)))
                .collect();
            texts.sort();
            texts
        };
        for (id, level, label, value) in [
            ("improved-physical-attribute", 2, "Agility", "+2"),
            ("improved-potential", 1, "Mental limit", "+1"),
            ("improved-reflexes", 2, "Initiative dice", "+2D6"),
            ("improved-ability", 1, "Pistols", "+1 die"),
            ("combat-sense", 2, "Defense", "+2 dice"),
            ("flexibility", 2, "Escape Artist", "-2 threshold"),
            ("mystic-armor", 3, "Armor", "+3"),
        ] {
            let first = texts(id, Some(level)).remove(0);
            assert_eq!(first, (false, (label.into(), value.into())));
        }
        // None falls back to the name in the code, such as `Category(Social)`.
        for power in &rules.adept_powers {
            for (conditional, (label, _)) in texts(&power.id, None) {
                assert!(conditional || !label.contains('('), "{}: {label}", power.id);
            }
        }
    }

    #[test]
    fn a_power_names_the_implant_it_gives_way_to() {
        let (rules, mut c) = rules_and_human();
        let pick = PowerPick {
            id: "improved-reflexes".into(),
            level: Some(1),
            ..Default::default()
        };
        assert_eq!(outdone_text(&rules, &c, &pick), None);
        let implant = "[[gear]]\nid = \"wired-reflexes\"\nrating = 1\n";
        c = Character::from_toml(&(c.to_toml().unwrap() + implant)).unwrap();
        assert_eq!(
            outdone_text(&rules, &c, &pick).unwrap(),
            "Improved Reflexes gives way to Wired reflexes, which is in use"
        );
    }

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
            id: "killing-hands".into(),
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
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        set_way(&rules, &mut c, Some("warriors-way"));
        let kept = (
            pick(MENTOR_SPIRIT, Some("shark")),
            pick("warriors-way", None),
        );
        assert_eq!(mentor(&c), kept);
        assert_eq!(powers(&c), [power(false, false), power(false, true)]);
        // One with a mentor replaces it, and the free powers go.
        set_way(&rules, &mut c, Some("beasts-way"));
        assert_eq!(mentor(&c), (pick("beasts-way", None), None));
        assert_eq!(powers(&c), [power(false, false)]);
        // Only the Mentor Spirit quality goes with its mentor.
        set_mentor(&rules, &mut c, "beasts-way", Some("cat".into()));
        assert_eq!(mentor(&c), (pick("beasts-way", Some("cat")), None));
        set_mentor(&rules, &mut c, "beasts-way", None);
        assert_eq!(mentor(&c), (pick("beasts-way", None), None));
        set_way(&rules, &mut c, None);
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("cat".into()));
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
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        c.magic.as_mut().unwrap().powers = vec![free("killing-hands"), free("berserk")];
        let powers = |c: &Character| c.magic.as_ref().unwrap().powers.clone();
        set_tradition(&rules, &mut c, Some("norse-berserker".into()));
        assert_eq!(powers(&c), [free("killing-hands"), free("berserk")]);
        // A new mentor drops only its predecessor's.
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("cat".into()));
        assert_eq!(powers(&c), [free("berserk")]);
        set_mentor(&rules, &mut c, MENTOR_SPIRIT, Some("shark".into()));
        c.magic.as_mut().unwrap().powers = vec![free("killing-hands"), free("berserk")];
        set_tradition(&rules, &mut c, None);
        assert_eq!(powers(&c), [free("killing-hands")]);
    }

    #[test]
    fn a_power_takes_the_discount_it_needs() {
        let (rules, mut c) = rules_and_human();
        c.magic = Some(Magic {
            kind: ADEPT.into(),
            ..Default::default()
        });
        set_way(&rules, &mut c, Some("warriors-way"));
        c.attributes.insert(Attribute::Magic, 2);
        let pick = |id: &str, level| PowerPick {
            id: id.into(),
            level,
            ..Default::default()
        };
        // 1.75 of the 2 Power Points.
        add_power(&rules, &mut c, pick("combat-sense", Some(3)), true);
        add_power(&rules, &mut c, pick("enhanced-accuracy", None), false);
        // The last 0.25 pays for one with the only discount, not for another.
        let last = pick("killing-hands", None);
        let next = pick("critical-strike", None);
        assert!(affordable(&rules, &c, &last).is_some_and(|p| p.way));
        add_power(&rules, &mut c, last, false);
        assert_eq!(affordable(&rules, &c, &next), None);
        add_power(&rules, &mut c, next, false);
        let powers = &c.magic.as_ref().unwrap().powers;
        let discounts: Vec<bool> = powers.iter().map(|p| p.way).collect();
        assert_eq!(discounts, [false, false, true, false]);
    }

    #[test]
    fn a_new_method_keeps_the_rating_left_by_essence_loss() {
        let (rules, human) = rules_and_human();
        let implants = "[[gear]]\nid = \"control-rig\"\nrating = 2\n";
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + implants)).unwrap();
        c.magic = Some(Magic {
            kind: "adept".into(),
            ..Magic::default()
        });
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::A,
                attributes: Priority::B,
                magic: Priority::D,
                skills: Priority::C,
                resources: Priority::E,
            },
        };
        let magic = Attribute::Magic;
        // Start 2, lost 2, raised to 3 with Karma.
        c.attributes.insert(magic, 5);
        assert_eq!(c.natural(&rules, magic), 3);
        set_method(&rules, &mut c, CreationMethod::PointBuy);
        // Point-buy starts at 1, so the loss takes less off what was bought.
        assert_eq!((c.natural(&rules, magic), c.attributes[&magic]), (3, 4));
    }
}

#[test]
fn a_power_is_set_up_within_its_limits_before_it_is_added() {
    let (rules, mut c) = rules_and_human();
    set_magic_type(&rules, &mut c, Some("adept".into()));
    c.attributes.insert(Attribute::Magic, 3);
    let power = |id: &str| rules.adept_powers.iter().find(|p| p.id == id).unwrap();
    let attribute = power("improved-physical-attribute");
    let base = PowerPick {
        id: attribute.id.clone(),
        level: Some(9),
        ..Default::default()
    };
    let choices = power_choices(&rules, &c, attribute, &base);
    let (after, pick) = with_power(&rules, &c, attribute, choices[0].1.clone());
    // Magic caps the level.
    assert_eq!(pick.level, Some(3));
    assert_eq!(after.power_points(&rules).0, 3.0);
    // Its choice is gone then, the others are not.
    let left = power_choices(&rules, &after, attribute, &base);
    assert_eq!(left.len(), choices.len() - 1);
    assert!(!power_open(&rules, &after, attribute, &pick));
    // One listed already is still shown as itself, not as the last of the list.
    let mut listed = after.clone();
    let other = PowerPick {
        id: "improved-sense".into(),
        ..Default::default()
    };
    listed.magic.as_mut().unwrap().powers.push(other);
    let shown = with_power(&rules, &listed, attribute, pick.clone()).1;
    assert_eq!(shown.id, pick.id);
}
