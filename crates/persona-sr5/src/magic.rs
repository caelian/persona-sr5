use super::*;
use persona_sr5_core::character::{Initiation, MagicalGroup, Stricture};
use persona_sr5_core::rules::{SpellDuration, SpellType, Technique};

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
    let has_powers =
        character.is_adept() || !magic.powers.is_empty() || magic.power_points.is_some();
    let split = has_powers && magic.kind != ADEPT;
    let powers = has_powers && (show_powers || !split);
    let casting = !(split && powers);

    let way = way(rules, character, cx).filter(|_| powers || !split);
    let title = match (casting, way.is_some()) {
        (true, true) => tr!("Tradition, Way and mentor"),
        (true, false) => tr!("Tradition and mentor"),
        (false, true) => tr!("Way and Power Points"),
        (false, false) => tr!("Power Points"),
    };
    let mut form = div().v_flex().gap_2().child(heading(title, cx).text_base());
    if casting {
        form = tradition(rules, character, magic, form, cx);
    }
    form = form.children(way.map(|way| field(tr!("Way"), way, cx)));
    if casting {
        form = mentor(rules, character, form, cx);
        if character.career.is_none() {
            form = priority_gifts(rules, character, magic, form, cx);
        }
    }
    // An adept keeps those bought as a mystic adept until they are cleared here.
    if powers && (split || magic.power_points.is_some()) {
        form = form.child(field(
            tr!("Power Points bought"),
            bought_points(rules, character, cx),
            cx,
        ));
    }
    let mut left = div().v_flex().gap_6().child(form);
    let mut right = div().v_flex().gap_6();
    if powers {
        right = right.child(power_list(rules, character, &magic.powers, cx));
        let labels = [
            tr!("Enhancements"),
            "enhancement-add",
            tr!("Add enhancement"),
        ];
        right = right.children(technique_list(
            rules,
            character,
            (labels, Character::enhancement_price(rules)),
            ("enhancements", &rules.enhancements),
            |m| &mut m.enhancements,
            cx,
        ));
    }
    if casting {
        left = left
            .children(free_skills(rules, character, Attribute::Magic, cx))
            .children(tradition_values(rules, character, cx));
        right = right.children(formula_lists(rules, character, magic, cx));
    }
    if powers {
        left = left.children(power_bonuses(rules, character, cx));
    }
    if character.may_have_initiations(rules) || !magic.initiations.is_empty() {
        right = right.child(initiation_list(rules, character, cx));
    }
    if character.magic_attribute(rules) == Some(Attribute::Magic) || !magic.groups.is_empty() {
        right = right.child(group_list(rules, character, cx));
    }
    let page = columns(FORM, left, right).text_sm();
    if !split {
        return page;
    }
    let switch = view_switch(
        "magic-view",
        [tr!("Spells and tradition"), tr!("Adept powers")].map(|l| TabItem::new().label(l)),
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
                let action = rules_action(move |r, c| set_aspect(r, c, aspect.clone()));
                (name("skill-groups", a), action)
            })
            .collect();
        let label = magic
            .aspect
            .as_ref()
            .map_or(tr!("None").to_string(), |a| name("skill-groups", a));
        let aspect = match character.career {
            // Chosen for good.
            Some(_) => label.into_any_element(),
            None => menu("aspect", label, aspects, cx),
        };
        form = form.child(field(tr!("Aspect"), aspect, cx));
    }
    // Listed while set on another type too, so the report's warning can be cleared.
    if !character.may_follow_tradition(rules) && magic.tradition.is_none() {
        return form;
    }
    let traditions = rules
        .traditions
        .iter()
        .filter(|t| allowed(rules, character, "traditions", &t.id));
    let current = magic.tradition.as_deref();
    let select_tradition = tradition_chooser(rules, character, traditions, current, cx);
    form.child(field(tr!("Tradition"), select_tradition, cx))
}

/// What a caster's tradition sets: the Drain attributes and a spirit type per category.
fn tradition_values(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let tradition = character
        .tradition(rules)
        .filter(|_| character.follows_tradition(rules))?;
    let name = display_name(rules, "traditions", &tradition.id);
    let title = heading(tr!("{name} tradition", name), cx).text_base();
    let lines = tradition_lines(rules, tradition).into_iter();
    let lines = lines.chain(further_spirits(rules, character));
    let lines = lines.map(|(label, value)| line(label.into(), value, false, cx));
    let more = notes(rules, "traditions", &tradition.id);
    let more = (!more.is_empty()).then(|| notes_block(tr!("Also"), more, cx).pt_2());
    Some(div().v_flex().child(title).children(lines).children(more))
}

/// The spirits of other traditions that metamagics let the character summon.
pub(super) fn further_spirits(
    rules: &Rules,
    character: &Character,
) -> Option<(&'static str, String)> {
    let spirits = character.further_spirits(rules).into_iter();
    let names: Vec<_> = spirits
        .map(|id| display_name(rules, "spirits", id))
        .collect();
    (!names.is_empty()).then(|| (tr!("Further spirits"), names.join(", ")))
}

/// The Drain attributes and the spirits of a tradition.
pub(super) fn tradition_lines(rules: &Rules, tradition: &Tradition) -> Vec<(&'static str, String)> {
    let [a, b] = tradition.drain;
    let mut lines = vec![(tr!("Drain"), [a, b].map(attribute_name).join(" + "))];
    if let Some(spirits) = &tradition.spirits {
        let names = |ids: &[String]| {
            let names: Vec<_> = ids
                .iter()
                .map(|id| match id == ANY_SPIRIT {
                    true => tr!("Any").into(),
                    false => display_name(rules, "spirits", id),
                })
                .collect();
            names.join(", ")
        };
        lines.extend([
            (tr!("Combat"), names(&spirits.combat)),
            (tr!("Detection"), names(&spirits.detection)),
            (tr!("Health"), names(&spirits.health)),
            (tr!("Illusion"), names(&spirits.illusion)),
            (tr!("Manipulation"), names(&spirits.manipulation)),
        ]);
    }
    lines
}

/// A mystic adept's stepper for the Power Points bought with Karma.
fn bought_points(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> AnyElement {
    let points = character.magic.as_ref().and_then(|m| m.power_points);
    let points = points.unwrap_or(0);
    let range = character.bought_points_range(rules);
    let playing = character.career.is_some();
    if playing && range.start() == range.end() {
        return div().child(points.to_string()).into_any_element();
    }
    let price = playing.then(|| rules.creation.power_point_in_play.into());
    priced_stepper(
        "power-points".into(),
        points,
        range,
        price,
        cx,
        |_, c, v| {
            if let Some(m) = &mut c.magic {
                m.power_points = (v > 0).then_some(v);
            }
        },
    )
    .into_any_element()
}

/// The initiate grades with what they gave and what made them cheaper; the newest can go.
fn initiation_list(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let name = |id: &str| display_name(rules, "metamagics", id);
    let grade = character.initiate_grade();
    let changeable = initiation_range(rules, character);
    let discounts: [(&str, &str, Discount); 3] = [
        ("group", tr!("Group"), |i| &mut i.group),
        ("ordeal", tr!("Ordeal"), |i| &mut i.ordeal),
        ("schooling", tr!("Schooling"), |i| &mut i.schooling),
    ];
    let discount =
        |place: u8, i: &Initiation, (id, label, field): (&str, &str, Discount), cx: &mut _| {
            let mut only = Initiation::default();
            *field(&mut only) = true;
            let percent = rules.creation.initiation_discount_percent;
            let about = match only.nuyen(rules) {
                0 => tr!("{percent} % less Karma", percent),
                price => {
                    let price = signed_nuyen(price.into());
                    tr!("{percent} % less Karma for {price}", percent, price)
                }
            };
            let needs_group = id == "group";
            let id = format!("initiation-{place}-{id}");
            let on = *field(&mut i.clone());
            let tick = checkbox(id.clone(), on, cx, move |_, c, on| {
                set_initiation(c, place, |i| *field(i) = on)
            });
            let tick = tick.label(label.to_owned());
            let alone = needs_group && !on && !character.had_magical_group();
            let tick = tick.disabled(alone || !changeable.contains(&place));
            let about = match alone {
                true => tr!("needs the bond to a magical group").to_owned(),
                false => about,
            };
            with_tooltip(format!("{id}-about"), about, tick)
        };
    let rows = (1..=grade).zip(character.initiations());
    let rows = rows.map(|(place, i)| {
        let last = place == grade && changeable.contains(&place);
        let remove = last.then(|| {
            remove_button(format!("initiation-{place}-remove"), cx, |this, _, cx| {
                this.edit(cx, take_back_initiation)
            })
        });
        let name = format!("{place}: {}", name(&i.metamagic));
        ruled_row(cx)
            .gap_1p5()
            .pl_2()
            // Narrower than usual, or the row is too wide in German.
            .child(name_cell(name, String::new(), false, cx).min_w(px(140.0)))
            .children(discounts.map(|d| discount(place, i, d, cx)))
            .child(cell(REMOVE).flex_none().children(remove))
    });
    let rows: Vec<_> = rows.collect();
    let problem = character.initiation_problem(rules);
    let offers = rules
        .metamagics
        .iter()
        .filter(|m| problem.is_none() && allowed(rules, character, "metamagics", &m.id))
        .filter(|m| character.may_learn_metamagic(rules, m))
        .map(|m| {
            let metamagic = m.id.clone();
            let add = rules_action(move |_, c| {
                let metamagic = metamagic.clone();
                initiate(
                    c,
                    Initiation {
                        metamagic,
                        ..Initiation::default()
                    },
                )
            });
            let ritual = m.ritual.iter();
            let ritual = ritual.map(|id| (tr!("Ritual"), display_name(rules, "rituals", id)));
            Offer {
                about: ritual
                    .chain(what_it_does(
                        rules,
                        ("metamagics", &m.id),
                        &m.effects,
                        grade.saturating_add(1),
                        m.unmodelled,
                    ))
                    .chain(source_text(rules, "metamagics", &m.id))
                    .collect(),
                ..Offer::new(name(&m.id), Pick::Add(add))
            }
        });
    let add = picker("initiation-add", tr!("Initiate"), offers.collect(), cx);
    let about = match problem {
        Some(problem) => problem.to_owned(),
        None => {
            let karma = Initiation::default().karma(rules, grade.saturating_add(1));
            tr!("next grade: {karma} Karma", karma)
        }
    };
    let head = list_head(tr!("Initiation"), about, add.into_iter().collect(), cx);
    magic_list(head, rows, tr!("No initiate yet"), cx)
}

/// What a play sheet says of a magical group: its dues and strictures.
pub(super) fn group_lines(character: &Character, group: &MagicalGroup) -> Vec<String> {
    let broken = character.broken_strictures(group);
    let strictures = group.strictures.keys().map(|s| match broken.contains(s) {
        true => tr!("{stricture} (broken)", stricture = stricture_name(*s)),
        false => stricture_name(*s).to_owned(),
    });
    let strictures = strictures.collect::<Vec<_>>().join(", ");
    let drain = i32::try_from(broken.len()).unwrap_or(i32::MAX);
    let drain = (drain > 0).then(|| tr!("+{drain} Drain for broken strictures", drain));
    let lines = [dues_text(group), strictures].into_iter().chain(drain);
    lines.filter(|line| !line.is_empty()).collect()
}

/// The magical groups with their dues, and below each its strictures.
fn group_list(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let groups = character.magical_groups();
    let mut rows = Vec::new();
    for (i, group) in groups.iter().enumerate() {
        let change = Button::new(SharedString::from(format!("group-{i}-change")))
            .label(tr!("Change…"))
            .small()
            .compact()
            .on_click(cx.listener(move |this, _, window, cx| ask_group(this, Some(i), window, cx)));
        let missing = Stricture::ALL.into_iter();
        let missing = missing.filter(|s| !group.strictures.contains_key(s));
        let offers = missing.map(|stricture| {
            let add = rules_action(move |_, c| {
                set_group(c, i, |g| {
                    g.strictures.insert(stricture, false);
                })
            });
            Offer::new(stricture_name(stricture).to_owned(), Pick::Add(add))
        });
        let add = picker(
            format!("group-{i}-stricture"),
            tr!("Add stricture"),
            offers.collect(),
            cx,
        );
        let leave = remove_button(format!("group-{i}-remove"), cx, move |this, window, cx| {
            played_action(true, move |_, c| leave_group(c, i))(this, window, cx)
        });
        rows.push(
            ruled_row(cx)
                .gap_1p5()
                .pl_2()
                .child(name_cell(group.name.clone(), dues_text(group), false, cx))
                .children(add)
                .child(change)
                .child(cell(REMOVE).flex_none().child(leave)),
        );
        let broken = character.broken_strictures(group);
        for (&stricture, &marked) in &group.strictures {
            let id = format!("group-{i}-{stricture:?}");
            let is_broken = broken.contains(&stricture);
            let tick = checkbox(format!("{id}-broken"), is_broken, cx, move |_, c, on| {
                set_group(c, i, |g| {
                    g.strictures.insert(stricture, on);
                })
            });
            // Another group breaks it, whatever is ticked.
            let tick = tick.label(tr!("Broken")).disabled(is_broken && !marked);
            let about = tr!("until atoned for by an initiation ordeal: +1 Drain");
            let remove = remove_button(format!("{id}-remove"), cx, move |this, _, cx| {
                this.edit(cx, |c| {
                    set_group(c, i, |g| {
                        g.strictures.remove(&stricture);
                    })
                })
            });
            let name = stricture_name(stricture).to_owned();
            rows.push(
                ruled_row(cx)
                    .gap_1p5()
                    .pl_6()
                    .child(name_cell(name, String::new(), false, cx))
                    .child(with_tooltip(format!("{id}-about"), about, tick))
                    .child(cell(REMOVE).flex_none().child(remove)),
            );
        }
    }
    let about = match character.stricture_drain() {
        0 => {
            let karma = rules.creation.group_bond;
            tr!("joining one: {karma} Karma", karma)
        }
        // Short, as German leaves little room beside the buttons.
        drain => tr!("+{drain} Drain", drain),
    };
    let join = tr!("Join group…");
    let join = add_button("group-add", join, cx, |this, window, cx| {
        ask_group(this, None, window, cx)
    });
    let societies = rules.magical_societies.iter();
    let societies = societies.filter(|s| allowed(rules, character, "magical-societies", &s.id));
    let offers = societies.filter_map(|society| {
        let group = MagicalGroup::of_society(rules, society);
        let problem = character.magical_group_problem(rules, &group.name, None);
        if problem.is_some() {
            return None;
        }
        let notes = notes(rules, "magical-societies", &society.id).iter();
        let notes = notes.map(|n| (tr!("Also"), n.clone()));
        let source = source_text(rules, "magical-societies", &society.id);
        Some(Offer {
            note: dues_text(&group),
            about: notes.chain(source).collect(),
            ..Offer::new(
                group.name.clone(),
                Pick::Add(rules_action(move |_, c| join_group(c, group.clone()))),
            )
        })
    });
    let society = picker("society-add", tr!("Join society"), offers.collect(), cx);
    let join = society.into_iter().chain([join.into_any_element()]);
    let head = list_head(tr!("Magical groups"), about, join.collect(), cx);
    magic_list(head, rows, tr!("In no magical group"), cx)
}

/// "100¥ a year"; nothing without dues.
fn dues_text(group: &MagicalGroup) -> String {
    let dues = nuyen(group.dues);
    match (group.dues, group.dues_per_year) {
        (0, _) => String::new(),
        (_, true) => tr!("{dues} a year", dues),
        (_, false) => tr!("{dues} a month", dues),
    }
}

/// Asks for the name and the dues of a group to join, or of the one at a place.
fn ask_group(this: &Persona, place: Option<usize>, window: &mut Window, cx: &mut Context<Persona>) {
    let (Ok(rules), Some(character)) = (this.rules.clone(), this.character.clone()) else {
        return;
    };
    let group = place.and_then(|i| character.magical_groups().get(i));
    let group = group.cloned().unwrap_or_default();
    let title = match place {
        Some(_) => tr!("Magical group"),
        None => tr!("Join a magical group"),
    };
    let dues = match group.dues {
        0 => String::new(),
        dues => dues.to_string(),
    };
    // Enter takes the first.
    let mut buttons = [(tr!("Dues per month"), false), (tr!("Dues per year"), true)];
    if group.dues_per_year {
        buttons.reverse();
    }
    let present = group.clone();
    ask_fields(
        title,
        [(tr!("Name"), &present.name), (tr!("Dues in nuyen"), &dues)],
        buttons.map(|(label, _)| label),
        move |[name, dues]| {
            let problem = character.magical_group_problem(&rules, name, place);
            let problem = problem.or(read_dues(dues).is_none().then(whole_nuyen));
            problem.map(|p| Err(p.to_owned()))
        },
        window,
        cx,
        move |this, _, cx, button, [name, dues]| {
            let Some(dues) = read_dues(&dues) else {
                return;
            };
            let group = MagicalGroup {
                name,
                dues,
                dues_per_year: buttons[button].1,
                ..group.clone()
            };
            this.edit(cx, |c| match place {
                Some(place) => set_group(c, place, |g| *g = group),
                None => join_group(c, group),
            });
        },
    );
}

/// The amount typed; none is 0.
fn read_dues(text: &str) -> Option<u32> {
    match text {
        "" => Some(0),
        text => parse_nuyen(text),
    }
}

/// What something an initiate learns adds at the grade, and its rules that no value shows.
fn what_it_does(
    rules: &Rules,
    (category, id): (&'static str, &str),
    effects: &[Effect],
    grade: u8,
    unmodelled: bool,
) -> Vec<(&'static str, String)> {
    let source = Source::learned(category, id, grade);
    let bonuses = effect_lines(rules, effects, source, &[]).into_iter();
    let bonuses = bonuses.map(|(to, by)| (tr!("Bonus"), format!("{to}: {by}")));
    let notes = notes(rules, category, id);
    let unnoted = unmodelled && notes.is_empty();
    let unnoted = unnoted.then(|| tr!("Does more, not calculated by the app").to_owned());
    let also = notes.iter().cloned().chain(unnoted);
    bonuses.chain(also.map(|n| (tr!("Also"), n))).collect()
}

/// What an initiation has of one thing that makes it cheaper.
type Discount = fn(&mut Initiation) -> &mut bool;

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
            tr!("Free spells swapped for mastery Karma"),
            swapped.into_any_element(),
            cx,
        ));
    }
    if let Some(aspect) = &magic.aspect {
        let free = character.free_group_rating(rules, aspect);
        if free > 0 {
            let group = display_name(rules, "skill-groups", aspect);
            form = form.child(field(
                tr!("Free skill group"),
                format!("{group} {free}"),
                cx,
            ));
        }
    }
    form
}

/// How many formulae are learned, then the spells, rituals, preparations and enchantments.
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
    let full = rules.point_buy.spell;
    let spells = available("skill/spellcasting");
    if spells || !magic.spells.is_empty() {
        let labels = [
            tr!("Spells"),
            "spell-add",
            tr!("Add spell"),
            tr!("No spells learned"),
        ];
        let learned = &magic.spells;
        let labels = (labels, character.spell_price(rules));
        lists.push(formulae(
            rules,
            character,
            labels,
            spells,
            learned,
            (SPELLS, |s: &Spell| character.spellcasting_drain(rules, s)),
            cx,
        ));
    }
    let mut performable = rules.rituals.iter();
    // Known ones too, even if only a grade gave them.
    let known = !character.rituals(rules).is_empty();
    if known || performable.any(|r| character.can_perform(rules, r)) {
        lists.push(ritual_list(rules, character, &magic.rituals, cx));
    }
    let preparations = available("skill/alchemy");
    if preparations || !magic.preparations.is_empty() {
        let labels = [
            tr!("Preparations"),
            "preparation-add",
            tr!("Add preparation"),
            tr!("No preparations learned"),
        ];
        let learned = &magic.preparations;
        lists.push(formulae(
            rules,
            character,
            (labels, full),
            preparations,
            learned,
            (PREPARATIONS, |s: &Spell| character.preparation_drain(s)),
            cx,
        ));
    }
    let labels = [
        tr!("Enchantments"),
        "enchantment-add",
        tr!("Add enchantment"),
    ];
    lists.extend(technique_list(
        rules,
        character,
        (labels, full),
        ("enchantments", &rules.enchantments),
        |m| &mut m.enchantments,
        cx,
    ));
    if !lists.is_empty() && character.career.is_none() {
        let (free, max) = character.formula_limits(rules);
        let learned = character.limited_formulae();
        let about = tr!(
            "{learned} formulae learned: {free} free, at most {max}",
            learned,
            free,
            max
        );
        // An adept without the quality for spells has none to count.
        if learned.max(max) > 0 {
            lists.insert(0, muted(about, cx));
        }
    }
    lists
}

/// Way select, listed while an allowed book offers the character one.
fn way(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<AnyElement> {
    let ways: Vec<_> = rules
        .qualities
        .iter()
        .filter(|q| q.way.is_some())
        .filter(|q| character.meets_requires(rules, q.requires.as_ref()))
        .filter(|q| allowed(rules, character, "qualities", &q.id))
        .collect();
    let current = character.qualities.iter().find(|q| is_way(rules, q));
    // Listed while set on another type too, so the report's error can be cleared.
    if ways.is_empty() && current.is_none() {
        return None;
    }
    let current = current.map(|q| &*q.id);
    Some(way_chooser(rules, character, ways, current, cx))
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
    let mentors = rules
        .mentor_spirits
        .iter()
        .filter(|m| m.animal || !animals)
        .filter(|m| allowed(rules, character, "mentor-spirits", &m.id))
        .filter(|m| character.meets_requires(rules, m.requires.as_ref()));
    let current = pick.and_then(|p| p.mentor.as_deref());
    let quality = pick.map_or(MENTOR_SPIRIT, |p| &p.id).to_owned();
    let select_mentor = mentor_chooser(rules, &quality, mentors, current, cx);
    // In play each new one costs the same.
    let other = QualityPick {
        id: quality.clone(),
        mentor: Some(String::new()),
        ..Default::default()
    };
    let price = match character.career {
        Some(_) => character.quality_price(character, rules, pick, Some(&other)),
        None => 0,
    };
    let price = (price > 0).then(|| {
        let about = match pick {
            Some(_) => tr!("{price} Karma for another", price),
            None => tr!("{karma} Karma", karma = price),
        };
        note(about, cx)
    });
    let select_mentor = div().h_flex().gap_2().child(select_mentor).children(price);
    form = form.child(field(tr!("Mentor spirit"), select_mentor, cx));
    let Some(pick) = pick else {
        return form;
    };
    let mystic = character
        .magic
        .as_ref()
        .is_some_and(|m| m.kind == MYSTIC_ADEPT);
    if mystic && !is_way(rules, pick) || pick.side.is_some() {
        let side_name = |s: Option<MentorSide>| match s {
            None => tr!("None"),
            Some(MentorSide::Magician) => tr!("Magician"),
            Some(MentorSide::Adept) => tr!("Adept"),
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
            move |r, c, s| set_mentor_side(r, c, &id, s),
        );
        form = form.child(field(tr!("Mentor advantage"), side, cx));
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
        form = form.child(field(tr!("Magician advantage"), advantage, cx));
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
        form = form.child(field(tr!("Mentor skill"), skill, cx));
    }
    form
}

/// What the powers alone add, and what else they do.
fn power_bonuses(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let active = character.active_powers(rules);
    let picks = || active.iter().map(|p| p.pick);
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
    // By name; the levels a mentor or a focus gives are a pick of their own.
    let noted = picks().map(|p| {
        let notes = notes(rules, "adept-powers", &p.id);
        (power_label(rules, p), notes)
    });
    let mut noted: BTreeMap<_, _> = noted.collect();
    noted.retain(|_, notes| !notes.is_empty());
    let outdone = picks().filter_map(|p| outdone_text(rules, character, p));
    let outdone: std::collections::BTreeSet<_> = outdone.collect();
    if always.is_empty() && situational.is_empty() && noted.is_empty() && outdone.is_empty() {
        return None;
    }
    let block = div()
        .v_flex()
        .child(heading(tr!("Power bonuses"), cx).text_base())
        .children(
            always
                .into_iter()
                .map(|(_, (label, value))| long_line(label, value, cx)),
        )
        .children(
            situational
                .into_iter()
                .map(|(label, value)| long_line(label, value, cx)),
        )
        .children(outdone.into_iter().map(|text| muted(text, cx).pt_2()));
    let noted = noted.into_iter();
    Some(block.children(noted.map(|(power, notes)| notes_block(power, notes, cx).pt_2())))
}

/// "Improved Reflexes gives way to Wired reflexes, which is in use", for a power that would
/// raise Reaction or Initiative beside an implant.
fn outdone_text(rules: &Rules, character: &Character, pick: &PowerPick) -> Option<String> {
    let implant = character.outdone_by(rules, pick)?;
    let (power, implant) = (power_label(rules, pick), gear_label(rules, implant));
    Some(tr!(
        "{power} gives way to {implant}, which is in use",
        power,
        implant
    ))
}

/// A `line` whose label may wrap.
pub(super) fn long_line(label: String, value: String, cx: &App) -> Div {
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
        BonusTo::Stat(
            Stat::NoWoundModifiers
            | Stat::UnarmedPhysical
            | Stat::UnarmedEither
            | Stat::SecondArms
            | Stat::ReducedToOne(_),
        ) => String::new(),
        BonusTo::Stat(Stat::LifestyleCost | Stat::ClothingCost) => format!("{:+}%", bonus.by),
        BonusTo::Stat(Stat::Upkeep) => format!("+{}", nuyen(bonus.by.unsigned_abs())),
        _ => by_text(bonus.kind, bonus.by),
    };
    // Conditions name their tests themselves.
    let label = match (bonus.when, &bonus.to) {
        (Some(condition), _) => display_name(rules, "conditions", condition),
        (None, BonusTo::Attribute(a)) => attribute_name(*a).into(),
        (None, BonusTo::Limit(l)) => tr!("{limit} limit", limit = limit_name(*l)),
        (None, BonusTo::Stat(stat)) => match stat {
            Stat::InitiativeDice => tr!("Initiative dice").into(),
            Stat::ConditionMonitors => tr!("Both condition monitors").into(),
            Stat::ReducedToOne(a) => tr!(
                "{attribute} is reduced to 1",
                attribute = attribute_name(*a)
            ),
            Stat::AllLimits => tr!("All limits").into(),
            Stat::HighPainTolerance => {
                tr!("Ignored for wound modifiers (High Pain Tolerance)").into()
            }
            Stat::WoundBoxesIgnored => tr!("Ignored for wound modifiers").into(),
            Stat::WoundBoxesShared => tr!("Ignored for wound modifiers, on either monitor").into(),
            Stat::FreeSpells => tr!("Free spells").into(),
            Stat::NoWoundModifiers => tr!("No wound modifiers").into(),
            Stat::BowStrength => tr!("Strength for the Rating of a bow").into(),
            Stat::ThrowingRange => tr!("Strength for throwing range").into(),
            Stat::UnarmedAp => tr!("Unarmed AP").into(),
            Stat::UnarmedDamage => tr!("Unarmed damage").into(),
            Stat::UnarmedPhysical => tr!("Unarmed attacks do Physical damage").into(),
            Stat::UnarmedEither => tr!("Unarmed attacks do Physical or Stun damage").into(),
            Stat::SpiritServices(_) => tr!("Services of each spirit").into(),
            Stat::FocusAddiction => tr!("Magic against focus addiction").into(),
            Stat::WeaponModifications => tr!("Points to modify one weapon").into(),
            Stat::ToxinPower => tr!("Power of toxins").into(),
            Stat::HiddenItems => tr!("Concealability of hidden items").into(),
            Stat::LifestyleCost => tr!("Lifestyle cost").into(),
            Stat::Stigma => tr!("Social stigma, every third is -1 Social limit").into(),
            Stat::Upkeep => tr!("a month unless a lifestyle is High or better").into(),
            Stat::Matrix(a) => matrix_attribute_name(*a).into(),
            Stat::ProgramSlots => tr!("Programs at the same time").into(),
            Stat::Armor => tr!("Armor").into(),
            Stat::HardenedArmor => tr!("Hardened armor").into(),
            Stat::HardenedMysticArmor => tr!("Hardened mystic armor").into(),
            Stat::BiofeedbackFiltering => tr!("Biofeedback filtering").into(),
            Stat::Reach => tr!("Reach").into(),
            Stat::Notoriety => tr!("Notoriety").into(),
            Stat::Overflow => tr!("Overflow").into(),
            Stat::PhysicalMonitor => tr!("Physical monitor").into(),
            Stat::WalkRate => tr!("Walk rate").into(),
            Stat::RunRate => tr!("Run rate").into(),
            Stat::SprintPerHit => tr!("Sprint, per hit").into(),
            Stat::ClothingCost => tr!("Cost of clothing and armor").into(),
            Stat::SecondArms => tr!("A second pair of arms").into(),
            Stat::KickDamage => tr!("Kick damage").into(),
            stat => format!("{stat:?}"),
        },
        (None, BonusTo::Skill(SkillKey::Active(id, detail))) => {
            skill_label(rules, id, &detail.map(str::to_owned))
        }
        (None, BonusTo::Skill(SkillKey::Knowledge(name))) => {
            picked_name(rules, "knowledge-skills", name)
        }
        (None, BonusTo::Pool(pool)) => pool_name(rules, pool),
        (None, BonusTo::Situation) => tr!("Situational").into(),
    };
    (label, by)
}

/// The tests of a pool other than one skill's.
fn pool_name(rules: &Rules, pool: &PoolTarget) -> String {
    let spirits = |id: &str| display_name(rules, "spirits", id);
    match pool {
        PoolTarget::Test(test) => test_name(*test).into(),
        PoolTarget::All => tr!("All tests").into(),
        PoolTarget::Actions => tr!("All actions").into(),
        PoolTarget::Attributes(kind) => match kind {
            AttributeKind::Physical => tr!("Tests with a Physical attribute").into(),
            AttributeKind::Mental => tr!("Tests with a Mental attribute").into(),
        },
        PoolTarget::Dependency => tr!("Tests withdrawal affects").into(),
        PoolTarget::Attribute(a) => tr!("Tests with {attribute}", attribute = attribute_name(*a)),
        PoolTarget::Knowledge => tr!("Knowledge skills").into(),
        PoolTarget::Language => tr!("Languages").into(),
        PoolTarget::Category(category) => skills_name(*category).into(),
        PoolTarget::SpellCategory(category) => spells_name(*category).into(),
        PoolTarget::ChosenSpells(skill) => {
            tr!(
                "{skill} (chosen spells)",
                skill = display_name(rules, "skills", skill)
            )
        }
        PoolTarget::Spirit {
            skill,
            spirit,
            except,
        } => {
            let skill = display_name(rules, "skills", skill);
            match spirit {
                Some(SkillRef::Id(id)) => format!("{skill} ({})", spirits(id)),
                Some(SkillRef::Chosen) => tr!("{skill} (chosen spirit)", skill),
                None => {
                    let except: Vec<_> = except.iter().map(|id| spirits(id)).collect();
                    tr!(
                        "{skill} (all but {spirits})",
                        skill,
                        spirits = except.join(", ")
                    )
                }
            }
        }
        PoolTarget::MatrixAction(SkillRef::Id(id)) => display_name(rules, "matrix-actions", id),
        pool => format!("{pool:?}"),
    }
}

/// Column widths of the powers; the name takes the rest.
const COST: f32 = 46.0;
const DISCOUNT: f32 = 52.0;

/// The table of adept powers and an "Add power" picker that hides choices already taken.
fn power_list(
    rules: &Rules,
    character: &Character,
    picks: &[PowerPick],
    cx: &mut Context<Persona>,
) -> Div {
    let (spent, available) = character.power_points(rules);
    let about = tr!(
        "{spent} of {available} Power Points",
        spent = decimal(spent),
        available = decimal(available)
    );
    let discounts = picks.iter().filter(|p| p.way).count();
    let max_discounts = character.way_discount_max(rules);
    // Listed while set without a Way too, so the check's error can be cleared.
    let discounted = character.way(rules).is_some() || discounts > 0;
    let mut header = head_row(cx)
        .gap_2p5()
        .pl_2()
        .child(div().flex_1().child(tr!("Power")))
        .child(cell(STEPPER).child(tr!("Level")))
        .child(cell(COST).child(tr!("Cost")));
    if discounted {
        let title = tr!(
            "Discount {discounts}/{max_discounts}",
            discounts,
            max_discounts
        );
        // Runs on above the Remove buttons, which have no title.
        header = header.child(cell(DISCOUNT).whitespace_nowrap().child(title));
    }
    let mut rows = Vec::new();
    let active = character.active_powers(rules);
    if !active.is_empty() {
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
            tr!("free").into()
        } else {
            power_cost(rules, pick).map_or(String::new(), decimal)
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
                    tr!("The Way halves the cost of one level"),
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
    // Those of qi foci are changed on the Gear tab.
    for power in active.iter().filter(|p| p.focus.is_some()) {
        let level = power.level.map_or(String::new(), |n| n.to_string());
        let mut row = ruled_row(cx)
            .gap_2p5()
            .pl_2()
            .child(name_cell(
                power_label(rules, power.pick),
                String::new(),
                false,
                cx,
            ))
            .child(muted(level, cx).w(px(STEPPER)))
            .child(muted(tr!("focus"), cx).w(px(COST)));
        if discounted {
            row = row.child(cell(DISCOUNT));
        }
        rows.push(row.child(cell(REMOVE)));
    }
    let powers = rules
        .adept_powers
        .iter()
        .filter(|power| character.may_buy_power(rules, power))
        .filter_map(|power| power_offer(rules, character, power, lowest_power(power)))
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
    let add_free = picker("mentor-power-add", tr!("Add free power"), free_powers, cx);
    let add = picker("power-add", tr!("Add power"), powers, cx);
    let add = add_free.into_iter().chain(add).collect();
    let head = list_head(tr!("Adept powers"), about, add, cx);
    magic_list(head, rows, tr!("No powers chosen"), cx)
}

/// The power at its first level, without its choice.
pub(super) fn lowest_power(power: &AdeptPower) -> PowerPick {
    PowerPick {
        id: power.id.clone(),
        level: power.cost.is_none().then_some(1),
        ..Default::default()
    }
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
        (_, true) => tr!("free").into(),
        (Some(cost), _) if power.per_level.is_some() => {
            tr!("{cost} per level", cost = decimal(cost))
        }
        (Some(cost), _) if !power.levels.is_empty() => tr!("{cost} and up", cost = decimal(cost)),
        (Some(cost), _) => decimal(cost),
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
            .then_some((tr!("Way"), tr!("The Way can halve the cost of one level"))),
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

/// Those of `all_power_choices` still open.
fn power_choices(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    base: &PowerPick,
) -> Vec<(String, PowerPick)> {
    let open = |(_, pick): &(String, PowerPick)| power_open(rules, character, power, pick);
    let choices = all_power_choices(rules, character, power, base);
    choices.into_iter().filter(open).collect()
}

/// `base` with each of the power's choices, by name; as it is for a power without one, or
/// with one to type.
pub(super) fn all_power_choices(
    rules: &Rules,
    character: &Character,
    power: &AdeptPower,
    base: &PowerPick,
) -> Vec<(String, PowerPick)> {
    match power.choice {
        None | Some(PowerChoice::Detail) => vec![(String::new(), base.clone())],
        Some(PowerChoice::Attribute) => {
            enum_choices(AttributeKind::Physical.attributes(), attribute_name, |a| {
                PowerPick {
                    attribute: Some(a),
                    ..base.clone()
                }
            })
        }
        Some(PowerChoice::Limit) => enum_choices(&LIMITS, limit_name, |l| PowerPick {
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
    }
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
    let rules = this.rules.as_ref().ok()?;
    let character = this.character.as_ref()?;
    let mut pick = this.power_draft.clone()?;
    let power = pick.power(rules)?;
    let title = display_name(rules, "adept-powers", &power.id);
    let mut body = div().v_flex().child(div().font_semibold().child(title));
    let mut missing = None;
    match power.choice {
        None => {}
        Some(PowerChoice::Detail) => {
            body = body.child(text_line(tr!("Name").into(), text, cx));
            body = body.children(power_names(rules, power, text, cx));
            let typed = text.read(cx).value().trim().to_string();
            if typed.is_empty() {
                missing = Some(not_typed(tr!("Name")));
            } else {
                pick.detail = Some(power_detail(rules, power, &typed));
                if !power_open(rules, character, power, &pick) {
                    missing = Some(tr!("Already listed").into());
                }
            }
        }
        Some(choice) => {
            let title = choice_title(choice);
            let choices = power_choices(rules, character, power, &pick);
            let chosen = choices.iter().find(|(_, p)| p.same_choice(&pick));
            if chosen.is_none() {
                missing = Some(not_chosen(title));
            }
            let label = chosen.map_or(tr!("Choose…").into(), |(label, _)| label.clone());
            let items = choices.into_iter().map(|(label, pick)| {
                let set: MenuAction = Rc::new(move |this, _, cx| {
                    this.power_draft = Some(pick.clone());
                    cx.notify();
                });
                (label, set)
            });
            let choice = menu("draft-choice", label, items.collect(), cx);
            body = body.child(line(title.into(), choice, false, cx));
        }
    }
    let (after, pick) = with_power(rules, character, power, pick);
    if let Some(level) = pick.level.filter(|_| !pick.mentor) {
        let max = after.power_level_max(rules, &pick);
        let steps = steps(
            "draft-level".into(),
            level,
            1..=max,
            cx,
            |this, _, cx, n| {
                if let Some(draft) = &mut this.power_draft {
                    draft.level = Some(n);
                    cx.notify();
                }
            },
        );
        body = body.child(line(tr!("Level").into(), steps, false, cx));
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
    body = body.children(notes_or_flag(
        rules,
        "adept-powers",
        &power.id,
        power.unmodelled,
        cx,
    ));
    if pick.mentor {
        body = body.child(line(tr!("Cost").into(), tr!("free"), false, cx));
    } else {
        let cost = power_cost(rules, &pick).map_or(String::new(), decimal);
        let label = if pick.way {
            tr!("Cost, discounted by the Way")
        } else {
            tr!("Cost")
        };
        let (spent, available) = after.power_points(rules);
        let left = available - spent;
        body = body.child(line(label.into(), cost, false, cx)).child(line(
            tr!("Power Points left after").into(),
            decimal(left),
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
        button: tr!("Add"),
        action: missing.map_or(Ok(add), Err),
    })
}

/// The names a power with a detail offers; choosing one types it.
pub(super) fn power_names(
    rules: &Rules,
    power: &AdeptPower,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    let details = power.details.iter();
    let names: Vec<_> = details
        .map(|d| choice_name(rules, "adept-powers", &power.id, d))
        .collect();
    (!names.is_empty()).then(|| {
        let names = names_menu(names, text, cx);
        line(tr!("Usual names").into(), names, false, cx)
    })
}

/// A menu whose names go into the text field.
pub(super) fn names_menu(
    names: Vec<String>,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> impl IntoElement + use<> {
    let items = names.into_iter().map(|name| {
        let (text, typed) = (text.clone(), name.clone());
        let set: MenuAction = Rc::new(move |_, window, cx| {
            text.update(cx, |text, cx| text.set_value(typed.clone(), window, cx))
        });
        (name, set)
    });
    menu("draft-usual", tr!("Choose…").into(), items.collect(), cx)
}

/// What the choice of a power is called.
pub(super) fn choice_title(choice: PowerChoice) -> &'static str {
    match choice {
        PowerChoice::Attribute => tr!("Attribute"),
        PowerChoice::Skill => tr!("Skill"),
        PowerChoice::Limit => tr!("Limit"),
        PowerChoice::Element => tr!("Element"),
        PowerChoice::Detail => tr!("Name"),
    }
}

/// A label and pick for each value.
fn enum_choices<T: Copy>(
    values: &[T],
    name: fn(T) -> &'static str,
    pick: impl Fn(T) -> PowerPick,
) -> Vec<(String, PowerPick)> {
    values
        .iter()
        .map(|&v| (name(v).to_owned(), pick(v)))
        .collect()
}

/// The magic option's free skills, with Add and Remove, in the tab of the
/// type's special `attribute`; in play they are skills like the others.
pub(super) fn free_skills(
    rules: &Rules,
    character: &Character,
    attribute: Attribute,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    if character.magic_attribute(rules)? != attribute || character.career.is_some() {
        return None;
    }
    let magic = character.magic.as_ref()?;
    let choice = character.magic_option(rules)?.free_skills.as_ref()?;
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let about = tr!(
        "{chosen} of {count} at rating {rating}",
        chosen = magic.free_skills.len(),
        count = choice.count,
        rating = choice.rating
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
    candidates.sort_by_cached_key(|(name, _)| sort_key(name));
    let mut add = Vec::new();
    if !candidates.is_empty() {
        add.push(select(
            "free-skill-add",
            tr!("Add free skill").to_string(),
            candidates,
            cx,
            move |_, c, (id, rating)| add_free_skill(c, id, rating, free),
        ));
    }
    let head = list_head(tr!("Free skills"), about, add, cx);
    Some(magic_list(head, rows, tr!("No free skills chosen"), cx))
}

type FormulaList = fn(&mut Magic) -> &mut Vec<Formula>;
const SPELLS: FormulaList = |m| &mut m.spells;
const PREPARATIONS: FormulaList = |m| &mut m.preparations;

/// How many a list has and, in play, what another one costs.
fn learned_text(character: &Character, learned: usize, price: u16) -> String {
    match character.career {
        Some(_) => tr!("{learned} learned · {price} Karma each", learned, price),
        None => learned.to_string(),
    }
}

/// Learned spells or preparations; each version of a spell is learned on its own.
fn formulae(
    rules: &Rules,
    character: &Character,
    ([title, add_id, add_label, none], price): ([&'static str; 4], u16),
    available: bool,
    learned: &[Formula],
    (list, drain): (FormulaList, impl Fn(&Spell) -> i8),
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "spells", id);
    let rows: Vec<_> = learned
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let spell = rules.spells.iter().find(|s| s.id == f.id);
            let category = spell.map_or(String::new(), |s| category_title(s.category).to_owned());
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
            let category = category_title(s.category).to_owned();
            let offer = version_offer(rules, character, name(&s.id), s.version, known, add)?;
            let source = source_text(rules, "spells", &s.id);
            Some(Offer {
                note: category.clone(),
                about: [(tr!("Category"), category.clone())]
                    .into_iter()
                    .chain(spell_values(rules, s, drain(s)))
                    .chain(rule_lines(rules, |rule| rule.applies_to(s)))
                    .chain(
                        notes(rules, "spells", &s.id)
                            .iter()
                            .map(|n| (tr!("Also"), n.clone())),
                    )
                    .chain(source)
                    .collect(),
                group: Some(category),
                ..offer
            })
        })
        .collect();
    let add = picker(add_id, add_label, spells, cx).into_iter().collect();
    let about = learned_text(character, learned.len(), price);
    let head = list_head(title, about, add, cx);
    magic_list(head, rows, none, cx)
}

pub(super) fn category_title(category: SpellCategory) -> &'static str {
    match category {
        SpellCategory::Combat => tr!("Combat"),
        SpellCategory::Detection => tr!("Detection"),
        SpellCategory::Health => tr!("Health"),
        SpellCategory::Illusion => tr!("Illusion"),
        SpellCategory::Manipulation => tr!("Manipulation"),
    }
}

pub(super) fn duration_text(duration: SpellDuration) -> String {
    capitalized(match duration {
        SpellDuration::Instant => tr!("Instant"),
        SpellDuration::Sustained => tr!("Sustained"),
        SpellDuration::Permanent => tr!("Permanent"),
        SpellDuration::Special => tr!("Special"),
    })
}

/// What a spell is and does, by title; `drain` is added to the Force.
fn spell_values(
    rules: &Rules,
    spell: &Spell,
    drain: i8,
) -> impl Iterator<Item = (&'static str, String)> {
    let damage = spell_damage(spell, tr!("Force")).map(|d| (tr!("Damage"), d));
    let ap = spell_ap(spell, tr!("Force")).map(|ap| (tr!("AP"), ap));
    let kind = match spell.kind {
        SpellType::Physical => tr!("Physical spell"),
        SpellType::Mana => tr!("Mana spell"),
    };
    let keywords = keyword_text(rules, &spell.keywords, |rule| rule.applies_to(spell));
    [
        (tr!("Type"), kind.into()),
        (tr!("Range"), range_text(spell.range).into()),
    ]
    .into_iter()
    .chain(damage)
    .chain(ap)
    .chain([
        (tr!("Duration"), duration_text(spell.duration)),
        (tr!("Drain"), level_text(tr!("Force"), drain)),
    ])
    .chain(keywords.map(|k| (tr!("Keywords"), k)))
}

/// What the applying rules say, each after its keyword.
fn rule_lines(
    rules: &Rules,
    applies: impl Fn(&SpellRule) -> bool,
) -> impl Iterator<Item = (&'static str, String)> {
    let applying = rules.spell_rules.iter().filter(move |rule| applies(rule));
    applying.map(|rule| {
        let name = display_name(rules, "spell-rules", &rule.id);
        let text = notes(rules, "spell-rules", &rule.id).join(" ");
        (tr!("Rule"), format!("{name}: {text}"))
    })
}

/// "Force + net hits P" of an indirect spell, "Net hits S" of a direct one. `force` is how the
/// Force is written.
pub(super) fn spell_damage(spell: &Spell, force: &str) -> Option<String> {
    let value = if spell.is_indirect() {
        let force = level_text(force, spell.dv_modifier);
        tr!("{force} + net hits", force)
    } else {
        tr!("Net hits").into()
    };
    Some(match spell.damage? {
        SpellDamage::Physical => tr!("{value} P", value),
        SpellDamage::Stun => tr!("{value} S", value),
        SpellDamage::Special => tr!("Special").into(),
    })
}

/// "-Force"; no armor helps against a direct spell.
pub(super) fn spell_ap(spell: &Spell, force: &str) -> Option<String> {
    (spell.damage.is_some() && spell.is_indirect()).then(|| {
        if spell.ignores_armor {
            tr!("No armor").into()
        } else {
            level_text(&format!("-{force}"), spell.ap_modifier)
        }
    })
}

pub(super) fn range_text(range: SpellRange) -> &'static str {
    match range {
        SpellRange::Touch => tr!("Touch"),
        SpellRange::LineOfSight => tr!("LOS"),
        SpellRange::LineOfSightArea => tr!("LOS (A)"),
        SpellRange::Caster => tr!("Self"),
        SpellRange::CasterArea => tr!("Self (A)"),
        SpellRange::Special => tr!("Special"),
    }
}

/// Drain or Fading, such as "Force - 3".
pub(super) fn level_text(of: &str, added: i8) -> String {
    match added {
        0 => of.into(),
        1.. => format!("{of} + {added}"),
        _ => format!("{of} - {}", added.unsigned_abs()),
    }
}

pub(super) fn target_text(target: FormTarget) -> &'static str {
    match target {
        FormTarget::Persona => tr!("Persona"),
        FormTarget::Device => tr!("Device"),
        FormTarget::File => tr!("File"),
        FormTarget::Sprite => tr!("Sprite"),
        FormTarget::Technomancer => tr!("Self"),
    }
}

/// Without the code in "Touch (T)".
pub(super) fn rule_name(rules: &Rules, rule: &SpellRule) -> String {
    let name = display_name(rules, "spell-rules", &rule.id);
    name.split(" (").next().unwrap_or(&name).to_owned()
}

/// The keywords by the names of the rules that explain them and apply, as one may be called
/// something else in another category; `None` without keywords.
pub(super) fn keyword_text(
    rules: &Rules,
    keywords: &[String],
    applies: impl Fn(&SpellRule) -> bool,
) -> Option<String> {
    let names = keywords.iter().map(|keyword| {
        let mut applying = rules.spell_rules.iter().filter(|rule| applies(rule));
        let rule = applying.find(|rule| rule.explains(keyword));
        rule.map_or_else(|| capitalized(keyword), |rule| rule_name(rules, rule))
    });
    let names: Vec<_> = names.collect();
    (!names.is_empty()).then(|| names.join(", "))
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
            let versions = versions.map(|a| (attribute_name(a).to_owned(), item(Some(a), None)));
            Pick::Choose(tr!("Attribute"), versions.collect())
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
            Pick::Choose(tr!("Spirit"), versions.collect())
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
    split_brackets(name)
        .map_or(tr!("Version"), |[_, asked, _]| asked)
        .to_string()
}

fn ritual_list(
    rules: &Rules,
    character: &Character,
    learned: &[RitualPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, "rituals", id);
    let given = character.given_rituals(rules);
    // They go with their grade.
    let from_grades: Vec<_> = given
        .iter()
        .map(|pick| {
            let about = tr!("from initiation").to_owned();
            let name = name_cell(ritual_label(rules, pick), about, false, cx);
            ruled_row(cx).gap_2p5().pl_2().child(name)
        })
        .collect();
    let rows = learned.iter().enumerate().map(|(i, pick)| {
        let label = ritual_label(rules, pick);
        magic_row(label, String::new(), format!("ritual-{i}"), cx, move |m| {
            m.rituals.remove(i);
        })
    });
    let rows: Vec<_> = from_grades.into_iter().chain(rows).collect();
    let rituals = rules
        .rituals
        .iter()
        .filter(|r| allowed(rules, character, "rituals", &r.id))
        .filter(|r| character.may_learn_ritual(rules, r))
        .filter_map(|r| {
            let known = |_, detail: Option<&str>| {
                let mut all = given.iter().chain(learned);
                all.any(|p| p.id == r.id && p.detail.as_deref() == detail)
            };
            let id = r.id.clone();
            let add: Learn = Rc::new(move |c, _, detail| {
                let id = id.clone();
                learn(c, |m| &mut m.rituals, RitualPick { id, detail })
            });
            let offer = version_offer(rules, character, name(&r.id), r.version, known, add)?;
            let keywords = keyword_text(rules, &r.keywords, |rule| rule.applies_to_ritual(r))
                .map(|k| (tr!("Keywords"), k));
            let source = source_text(rules, "rituals", &r.id);
            Some(Offer {
                about: keywords
                    .into_iter()
                    .chain(rule_lines(rules, |rule| rule.applies_to_ritual(r)))
                    .chain(source)
                    .collect(),
                ..offer
            })
        })
        .collect();
    let add = picker("ritual-add", tr!("Add ritual"), rituals, cx);
    let add = add.into_iter().collect();
    let about = learned_text(character, learned.len(), rules.point_buy.spell);
    let head = list_head(tr!("Rituals"), about, add, cx);
    magic_list(head, rows, tr!("No rituals learned"), cx)
}

/// The enchantments or enhancements; none for who knows none and can't learn any.
fn technique_list(
    rules: &Rules,
    character: &Character,
    ([title, add_id, add_label], price): ([&'static str; 3], u16),
    (category, all): (&'static str, &[Technique]),
    list: fn(&mut Magic) -> &mut Vec<String>,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    let learned = list(&mut character.magic.clone()?).clone();
    let name = |id: &str| display_name(rules, category, id);
    let rows = learned.iter().enumerate().map(|(i, id)| {
        let id_here = format!("{category}-{i}");
        magic_row(name(id), String::new(), id_here, cx, move |m| {
            list(m).remove(i);
        })
    });
    let rows: Vec<_> = rows.collect();
    let offers = all
        .iter()
        .filter(|t| !learned.contains(&t.id) && allowed(rules, character, category, &t.id))
        .filter(|t| character.meets_requires(rules, Some(&t.requires)))
        .map(|t| {
            let id = t.id.clone();
            let add = rules_action(move |_, c| learn(c, list, id.clone()));
            Offer {
                about: what_it_does(
                    rules,
                    (category, &t.id),
                    &t.effects,
                    character.initiate_grade(),
                    t.unmodelled,
                )
                .into_iter()
                .chain(source_text(rules, category, &t.id))
                .collect(),
                ..Offer::new(name(&t.id), Pick::Add(add))
            }
        });
    let add = picker(add_id, add_label, offers.collect(), cx);
    if rows.is_empty() && add.is_none() {
        return None;
    }
    let about = learned_text(character, learned.len(), price);
    let head = list_head(title, about, add.into_iter().collect(), cx);
    Some(magic_list(head, rows, tr!("None learned"), cx))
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

pub(super) fn remove_magic(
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
                skill: Some("skill/pistols".into()),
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
            (
                "adept-power/improved-physical-attribute",
                2,
                "Agility",
                "+2",
            ),
            ("adept-power/improved-potential", 1, "Mental limit", "+1"),
            (
                "adept-power/improved-reflexes",
                2,
                "Initiative dice",
                "+2D6",
            ),
            ("adept-power/improved-ability", 1, "Pistols", "+1 die"),
            ("adept-power/combat-sense", 2, "Defense", "+2 dice"),
            (
                "adept-power/flexibility",
                2,
                "Escape Artist",
                "-2 threshold",
            ),
            ("adept-power/mystic-armor", 3, "Armor", "+3"),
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
    fn a_keyword_is_named_by_its_category() {
        let (rules, _) = rules_and_human();
        let keywords = |id: &str| {
            let spell = rules.spells.iter().find(|s| s.id == id).unwrap();
            keyword_text(&rules, &spell.keywords, |rule| rule.applies_to(spell)).unwrap()
        };
        let mut area = rules.spells.iter();
        let area = |category| {
            let of = |s: &&Spell| s.category == category && s.keywords.iter().any(|k| k == "area");
            area.find(of).unwrap().id.as_str()
        };
        let [combat, detection] = [SpellCategory::Combat, SpellCategory::Detection].map(area);
        assert!(keywords(combat).contains("Area"));
        assert!(!keywords(combat).contains("(A)"));
        Language::German.during(|| {
            assert!(keywords(combat).contains("Fläche"));
            assert!(keywords(detection).contains("Ungerichtet"));
        });
    }

    #[test]
    fn a_power_names_the_implant_it_gives_way_to() {
        let (rules, mut c) = rules_and_human();
        let pick = PowerPick {
            id: "adept-power/improved-reflexes".into(),
            level: Some(1),
            ..Default::default()
        };
        assert_eq!(outdone_text(&rules, &c, &pick), None);
        let implant = "[[gear]]\nid = \"cyber/wired-reflexes\"\nrating = 1\n";
        c = Character::from_toml(&(c.to_toml().unwrap() + implant)).unwrap();
        assert_eq!(
            outdone_text(&rules, &c, &pick).unwrap(),
            "Improved Reflexes gives way to Wired reflexes, which is in use"
        );
    }
}

#[test]
fn a_power_is_set_up_within_its_limits_before_it_is_added() {
    let (rules, mut c) = rules_and_human();
    set_magic_type(&rules, &mut c, Some("magic-type/adept".into()));
    c.attributes.insert(Attribute::Magic, 3);
    let power = |id: &str| rules.adept_powers.iter().find(|p| p.id == id).unwrap();
    let attribute = power("adept-power/improved-physical-attribute");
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
        id: "adept-power/improved-sense".into(),
        ..Default::default()
    };
    listed.magic.as_mut().unwrap().powers.push(other);
    let shown = with_power(&rules, &listed, attribute, pick.clone()).1;
    assert_eq!(shown.id, pick.id);
}
