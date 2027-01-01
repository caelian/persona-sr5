use super::gear::{capacity_gauge, effects_text};
use super::*;
use persona_sr5_core::character::{MatrixPersona, SimMode, VirtualReality};
use persona_sr5_core::edit::gear::{
    arrange, can_overclock, overclock, run_persona, slaving_stopped_by, stopped_by, switch,
};

/// The width of the left column.
const DEVICE: f32 = 320.0;
/// The width of the number columns.
const NUMBER: f32 = 72.0;

/// The persona with its Matrix attributes, and the tests of the Matrix actions.
pub(super) fn matrix(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(persona) = character.persona(rules) else {
        return div();
    };
    let left = device(rules, character, &persona, cx)
        .gap_6()
        .children(initiative(rules, character, cx))
        .child(defenses(rules, character, cx))
        .children(programs(rules, character, &persona, cx))
        .children(network(rules, character, cx));
    columns(DEVICE, left, actions(rules, character, cx)).text_sm()
}

/// What the persona runs on, and the attributes that gives it.
fn device(
    rules: &Rules,
    character: &Character,
    persona: &MatrixPersona,
    cx: &mut Context<Persona>,
) -> Div {
    let label = |pick: Option<&GearPick>| match pick {
        Some(pick) => gear_label(rules, pick),
        None => tr!("Living persona").into(),
    };
    let living = character.living_persona(rules).map(|_| (label(None), None));
    let devices = character.persona_devices(rules).into_iter();
    let devices = devices.map(|(place, pick)| (label(Some(pick)), Some(place)));
    let options: Vec<_> = living.into_iter().chain(devices).collect();
    let current = label(persona.device.as_ref().map(|(_, pick)| *pick));
    let runs_on = match options.len() {
        1 => current.into_any_element(),
        _ => select("matrix-device", current, options, cx, |_, c, place| {
            run_persona(c, place.as_ref())
        }),
    };
    let mut lines = vec![
        line(tr!("Runs on").into(), runs_on, false, cx),
        line(
            tr!("Device Rating").into(),
            persona.device_rating.to_string(),
            false,
            cx,
        ),
    ];
    for attribute in MatrixAttribute::ALL {
        let value = attribute_value(rules, persona, attribute, cx);
        let name = matrix_attribute_name(attribute).into();
        lines.push(line(name, value, false, cx));
    }
    if let Some((place, deck)) = &persona.device
        && can_overclock(rules, character, deck)
    {
        let name = |a: Option<MatrixAttribute>| a.map_or("–", matrix_attribute_name).to_owned();
        let choices = std::iter::once(None).chain(MatrixAttribute::ALL.map(Some));
        let options = choices.map(|a| (name(a), a)).collect();
        let place = place.clone();
        let choice = select(
            "matrix-overclocked",
            name(deck.overclocked),
            options,
            cx,
            move |_, c, a| overclock(c, &place, a),
        );
        lines.push(line(tr!("Overclocked").into(), choice, false, cx));
    }
    let array = |pick: &GearPick| pick.gear(rules)?.attribute_array;
    let about = match &persona.device {
        None => tr!("They follow from Charisma, Intuition, Logic and Willpower."),
        Some((_, pick)) if array(pick).is_some() => {
            tr!("Choosing a value trades it with the attribute that has it.")
        }
        Some(_) => tr!("Attack and Sleaze need a cyberdeck."),
    };
    let persona = div()
        .v_flex()
        .child(list_head(tr!("Persona"), String::new(), Vec::new(), cx))
        .children(lines)
        .child(muted(about, cx).pt_2().text_xs());
    div().v_flex().child(persona)
}

/// The Initiative in each way to be online, and what is missing for virtual reality.
fn initiative(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let vr = character.virtual_reality(rules)?;
    let row = |label: &str, of: &Initiative, value: &Value| {
        let of = Breakdown::value(rules, label.into(), initiative_text(of), value);
        let button = of.button(format!("matrix-initiative-{label}"), cx);
        line(label.into(), button, false, cx)
    };
    let modes = vr.modes.iter().map(|mode| {
        let label = match mode {
            SimMode::ColdSim => tr!("VR, cold-sim"),
            SimMode::HotSim => tr!("VR, hot-sim"),
        };
        let initiative = character.sim_initiative(rules, *mode, &vr.initiative);
        row(label, &initiative, &vr.initiative)
    });
    let cable = character.jumped_in_by_cable(rules);
    let jumped_in = character.jumps_in(rules).then(|| {
        tr!(
            "Jumped into a vehicle or drone: +{dice} dice on Vehicle actions in hot-sim, which a cable always is.",
            dice = SimMode::HotSim.action_dice()
        )
    });
    let cable = cable.map(|value| {
        let initiative = character.sim_initiative(rules, SimMode::HotSim, &value);
        row(tr!("Jumped in, by cable"), &initiative, &value)
    });
    let hot = vr.modes.contains(&SimMode::HotSim).then(|| {
        tr!(
            "Hot-sim: +{dice} dice on all Matrix actions, not counted in the list.",
            dice = SimMode::HotSim.action_dice()
        )
    });
    let lacks = vr_lacks(&vr).into_iter().map(String::from);
    let hints = hot.into_iter().chain(jumped_in).chain(lacks);
    let block = div()
        .v_flex()
        .child(list_head(
            tr!("Matrix Initiative"),
            String::new(),
            Vec::new(),
            cx,
        ))
        .child(row(
            tr!("Augmented reality"),
            &character.derived(rules).initiative,
            &character.initiative(rules),
        ))
        .children(modes)
        .children(cable)
        .children(hints.map(|text: String| muted(text, cx).pt_2().text_xs()));
    Some(block)
}

/// What is missing for virtual reality.
pub(super) fn vr_lacks(vr: &VirtualReality) -> Vec<&'static str> {
    let interface = vr
        .lacks_neural_interface
        .then(|| tr!("VR needs a direct neural interface: trodes, a datajack or an implant."));
    let module = vr.lacks_sim_module.then(|| {
        tr!("VR needs a sim module: in the device the persona runs on, or a control rig.")
    });
    [interface, module].into_iter().flatten().collect()
}

/// The tests against what others do to the persona.
pub(super) fn defense_tests() -> [(&'static str, Test); 3] {
    [
        (tr!("Resist Matrix damage"), Test::MatrixDamage),
        (tr!("Resist biofeedback damage"), Test::BiofeedbackDamage),
        (tr!("Defend against Trace Icon"), Test::TraceDefense),
    ]
}

fn defenses(rules: &Rules, character: &Character, cx: &App) -> Div {
    let lines = defense_tests().map(|(title, test)| {
        let pool = character.test_pool(rules, test);
        let of = Breakdown::pool(rules, title.into(), &pool);
        line(
            title.into(),
            of.button(format!("matrix-{test:?}"), cx),
            false,
            cx,
        )
    });
    div()
        .v_flex()
        .child(list_head(tr!("Defense"), String::new(), Vec::new(), cx))
        .children(lines)
}

/// The programs in the device, each to start or stop; `None` for what runs none.
fn programs(
    rules: &Rules,
    character: &Character,
    persona: &MatrixPersona,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    let (place, device) = persona.device.as_ref()?;
    let (used, max) = device.program_slots(rules)?;
    let parts = device.with.iter().enumerate();
    let softs = parts.filter(|(_, p)| p.gear(rules).is_some_and(Gear::runs_in_host));
    let softs = by_name(softs, |(_, pick)| item_label(rules, pick));
    let rows = softs.into_iter().map(|(i, pick)| {
        let place = [&place[..], &[i]].concat();
        let stopped = stopped_by(rules, character, &place);
        let id = format!("program-{place:?}");
        let on = checkbox(id.clone(), !pick.stowed, cx, move |r, c, on| {
            switch(r, c, &place, on)
        });
        let source = Source::Gear {
            pick,
            host: None,
            device: true,
        };
        let on = on
            .label(source_label(rules, source))
            .disabled(stopped.is_some());
        let state = match pick.stowed {
            true => tr!("Not running"),
            false => tr!("Running"),
        };
        let title = stopped.map_or(state.to_owned(), |why| capitalized(&why));
        let features = feature_names(rules, pick.gear(rules).map_or(&[][..], |g| &g.features));
        let about = std::iter::once(effects_text(rules, pick)).chain(features);
        let about = about.filter(|t| !t.is_empty()).collect::<Vec<_>>();
        let about = (!about.is_empty()).then(|| muted(about.join(" · "), cx).text_xs());
        ruled_row(cx)
            .v_flex()
            .items_start()
            .gap_1()
            .py_2()
            .child(with_tooltip(format!("{id}-about"), title, on))
            .children(about)
    });
    let rows: Vec<_> = rows.collect();
    let none = rows.is_empty().then(|| {
        muted(
            tr!("None yet. They go into the device on the Gear tab."),
            cx,
        )
        .pt_2()
    });
    let agent = persona.agent(rules).map(|agent| {
        let text = tr!(
            "Agent: {dice} dice for Computer, Hacking and Cybercombat, Initiative {initiative}",
            dice = agent.dice,
            initiative = initiative_text(&agent.initiative)
        );
        muted(text, cx).pt_2().text_xs()
    });
    let gauge = capacity_gauge(used, max, cx).into_any_element();
    let list = div()
        .v_flex()
        .child(list_head(tr!("Programs"), String::new(), vec![gauge], cx))
        .children(rows)
        .children(none)
        .children(agent);
    Some(list)
}

/// The devices that can be slaves of the commlink or deck, each with what it defends with;
/// `None` without any. Those of a rigger console are on the Gear tab.
fn network(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let link = character.link(rules);
    let picks = character.gear.iter().enumerate();
    let picks = by_name(picks, |(_, pick)| item_label(rules, pick));
    let rows = picks.into_iter().filter_map(|(i, pick)| {
        let master = character.possible_master(rules, pick);
        let of_link = match (master, link) {
            (Some(master), Some(link)) => std::ptr::eq(master, link),
            (None, None) => true,
            _ => false,
        };
        let defense = character.device_defense(rules, pick).filter(|_| of_link)?;
        let id = format!("slaved-{i}");
        let stopped = slaving_stopped_by(rules, character, i);
        let on = checkbox(id.clone(), pick.slaved, cx, move |_, c, on| {
            c.gear[i].slaved = on;
        });
        // Without a master it can only be cleared.
        let disabled = stopped.is_some() || link.is_none() && !pick.slaved;
        let on = on.label(gear_label(rules, pick)).disabled(disabled);
        let master = character.master(rules, pick).and_then(|m| m.gear(rules));
        let title = match (stopped, master) {
            (Some(why), _) => capitalized(&why),
            (None, Some(master)) => slave_text(master_title(master)),
            (None, None) if pick.offline => {
                tr!("WiFi is off: only a direct connection reaches it, where no master helps")
                    .into()
            }
            (None, None) => tr!("No slave").into(),
        };
        let dice = defense
            .defense
            .map(|(a, n)| format!("{n} ({})", abbreviation(a)));
        let texts = defense_texts(&defense, master).join(" · ");
        let wifi = if pick.offline {
            tr!(" · WiFi off")
        } else {
            ""
        };
        let about = [
            tr!(
                "Device {rating} · {texts}{wifi}",
                rating = defense.device_rating,
                texts,
                wifi
            ),
            tr!("Defend {list}", list = dice.join(", ")),
        ];
        let row = ruled_row(cx)
            .v_flex()
            .items_start()
            .gap_1()
            .py_2()
            .child(with_tooltip(format!("{id}-about"), title, on))
            .children(about.map(|text| muted(text, cx).text_xs()));
        Some(row)
    });
    let rows: Vec<_> = rows.collect();
    if rows.is_empty() {
        return None;
    }
    let slaves = link.and_then(|link| character.slaves(rules, link));
    let gauge = slaves.map(|(used, max)| capacity_gauge(used, max, cx).into_any_element());
    let hint = match link {
        Some(_) => {
            tr!("Slaves defend with the better of their own ratings and those of the master.")
        }
        None => tr!("Slaves need a commlink or cyberdeck as their master."),
    };
    let list = div()
        .v_flex()
        .child(list_head(
            tr!("Slaved devices"),
            String::new(),
            gauge.into_iter().collect(),
            cx,
        ))
        .children(rows)
        .child(muted(hint, cx).pt_2().text_xs());
    Some(list)
}

/// The number; on a deck with a menu of the values it can have instead, and what programs make
/// of it.
fn attribute_value(
    rules: &Rules,
    persona: &MatrixPersona,
    attribute: MatrixAttribute,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let Some(value) = persona.attribute(rules, attribute) else {
        return "–".into_any_element();
    };
    let base = value.base.value();
    let label = base.to_string();
    let total = (!value.bonuses.is_empty()).then(|| {
        let name = matrix_attribute_name(attribute).to_owned();
        let of = Breakdown::value(rules, name, value.total().to_string(), &value);
        of.button(format!("matrix-{attribute:?}-total"), cx)
    });
    let deck = persona.device.as_ref().and_then(|(place, pick)| {
        let array = pick.gear(rules)?.attribute_array?;
        Some((place.clone(), array))
    });
    let Some((place, array)) = deck else {
        return total.unwrap_or(label.into_any_element());
    };
    let mut steps: Vec<_> = array.into_iter().enumerate().collect();
    // Highest first, so equal ones are next to each other.
    steps.dedup_by_key(|(_, n)| *n);
    steps.retain(|(_, n)| i32::from(*n) != base);
    let options = steps.into_iter().map(|(step, n)| (n.to_string(), step));
    let id = format!("matrix-{attribute:?}");
    let array = select(id, label, options.collect(), cx, move |_, c, step| {
        arrange(c, &place, attribute, step)
    });
    div()
        .h_flex()
        .justify_end()
        .gap_3()
        .child(array)
        .children(total)
        .into_any_element()
}

/// The actions with a test: its dice and its limit.
fn actions(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let mut tests: Vec<_> = rules.matrix_actions.iter().collect();
    tests.sort_by_cached_key(|a| sort_key(&display_name(rules, Category::MatrixActions, &a.id)));
    let rows = tests.into_iter().filter_map(|action| {
        let test = action.test.as_ref()?;
        let name = display_name(rules, Category::MatrixActions, &action.id);
        let test = format!(
            "{} + {} [{}]",
            display_name(rules, Category::Skills, &test.skill),
            abbreviation(test.attribute),
            matrix_attribute_name(test.limit)
        );
        let notes = notes(rules, Category::MatrixActions, &action.id).iter();
        let about: Vec<_> = std::iter::once(test).chain(notes.cloned()).collect();
        let about = about.join(" · ");
        let pool = character.matrix_pool(rules, &action.id);
        // The limit beside it has them.
        let counted = &[BonusKind::Limit];
        let pool = pool.map(|p| Breakdown::pool_beside(rules, name.clone(), &p, counted));
        let limit = character.matrix_limit(rules, &action.id);
        let limit = limit.map(|limit| action_limit(rules, &action.id, &name, &limit, cx));
        Some(action_row(&action.id, name, about, pool, limit, cx))
    });
    let rows = rows.collect();
    action_list(tr!("Matrix actions"), rows, cx)
}

pub(super) fn action_list(title: &'static str, rows: Vec<Div>, cx: &App) -> Div {
    let title_cell = |text: &'static str| cell(NUMBER).flex_none().child(text);
    let head = head_row(cx)
        .child(div().flex_1().child(tr!("Action")))
        .children([title_cell(tr!("Dice")), title_cell(tr!("Limit"))]);
    div()
        .v_flex()
        .child(list_head(title, String::new(), Vec::new(), cx))
        .child(head)
        .children(rows)
}

pub(super) fn action_row(
    id: &str,
    name: String,
    about: String,
    pool: Option<Breakdown>,
    limit: Option<AnyElement>,
    cx: &App,
) -> Div {
    let pool = pool.map(|of| of.button(format!("{id}-dice"), cx));
    let numbers = [pool, limit].map(|n| {
        let n = n.unwrap_or("–".into_any_element());
        cell(NUMBER).flex_none().font_semibold().child(n)
    });
    // What is told about an action can be long: it wraps, the name doesn't.
    let title = div()
        .h_flex()
        .flex_1()
        .min_w_0()
        .gap_2()
        .child(div().flex_none().child(name))
        .child(note(about, cx).flex_initial().min_w_0());
    ruled_row(cx).child(title).children(numbers)
}

pub(super) fn action_limit(
    rules: &Rules,
    id: &str,
    name: &str,
    limit: &Value,
    cx: &App,
) -> AnyElement {
    let title = tr!("{name}: limit", name);
    let of = Breakdown::value(rules, title, limit.total().to_string(), limit);
    of.button(format!("{id}-limit"), cx)
}
