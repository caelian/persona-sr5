//! What vehicles and drones are like, in the words of the book tables.

use super::*;
use persona_sr5_core::character::{AutopilotTest, DeviceDefense, SimMode, VehicleMatrix};
use persona_sr5_core::rules::Autosoft;

/// "Handling 4/5 (limit 3/4)": the printed values stay, as a drone by itself goes by them.
fn limit_text(rules: &Rules, character: &Character, name: &str, printed: [u8; 2]) -> String {
    let own = printed.map(|n| character.gear_limit(rules, n));
    let printed_text = road_text(printed);
    match own == printed {
        true => format!("{name} {printed_text}"),
        false => tr!(
            "{name} {printed} (limit {own})",
            name,
            printed = printed_text,
            own = road_text(own)
        ),
    }
}

/// "Defense · Handling 4/5" and what evasive driving adds, with the dice of `character` when it is
/// attacked.
pub(super) fn driver_defense_text<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &GearPick,
) -> Option<AttackText<'a>> {
    let vehicle = pick.vehicle(rules)?;
    let title = tr!("Defense").to_owned();
    let limit = limit_text(rules, character, tr!("Handling"), vehicle.handling);
    let evasive = tr!(
        "Evasive driving +{dice} · Interrupt Action · Initiative -10 · Not against ramming",
        dice = character.evasive_driving(rules)
    );
    Some(AttackText {
        lines: vec![format!("{title} · {limit}"), evasive],
        title,
        pool: Some(character.driver_defense(rules, pick)),
        counted: &[],
    })
}

/// "Initiative 9 + 4D6 by cable · 5 + 3D6 in cold-sim · …", then the dice of hot-sim, which no pool
/// counts. `None` without a control rig or an echo like one, or without a way in.
pub(super) fn jumped_in_text(rules: &Rules, character: &Character) -> Option<String> {
    if !character.jumps_in(rules) {
        return None;
    }
    let initiative_in =
        |mode, value: &Value| initiative_text(&character.sim_initiative(rules, mode, value));
    let cable = character.jumped_in_by_cable(rules).map(|cable| {
        let cable = initiative_in(SimMode::HotSim, &cable);
        tr!("Initiative {cable} by cable", cable)
    });
    let vr = character.virtual_reality(rules);
    let vr = vr.iter().flat_map(|vr| {
        vr.modes.iter().map(|mode| {
            let initiative = initiative_in(*mode, &vr.initiative);
            match mode {
                SimMode::ColdSim => tr!("{initiative} in cold-sim", initiative),
                SimMode::HotSim => tr!("{initiative} in hot-sim", initiative),
            }
        })
    });
    let vr: Vec<_> = vr.collect();
    // Which one the first is of has to be told.
    let mut parts: Vec<_> = match cable {
        Some(cable) => std::iter::once(cable).chain(vr).collect(),
        // An echo without a port for a cable, the persona on a device without a way into VR.
        None if vr.is_empty() => return None,
        None => vec![tr!("Initiative {vr}", vr = vr.join(" · "))],
    };
    parts.push(tr!(
        "Vehicle actions +{dice} dice by cable or in hot-sim",
        dice = SimMode::HotSim.action_dice()
    ));
    Some(parts.join(" · "))
}

/// The lines "Pilot Aircraft · Handling 4 · Speed 3 · Acceleration 2" and "Body 1 · Armor 0 · …"
/// with the dice of `character` to drive it.
pub(super) fn vehicle_text<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &GearPick,
) -> Option<AttackText<'a>> {
    let vehicle = pick.vehicle(rules)?;
    let sensor = pick.sensor(rules)?;
    let title = display_name(rules, "skills", &vehicle.skill);
    let mut rest = vec![
        tr!("Body {body}", body = vehicle.body),
        tr!("Armor {armor}", armor = vehicle.armor),
        tr!("Soak {soak}", soak = vehicle.soak()),
        tr!("Monitor {monitor}", monitor = vehicle.monitor()),
        tr!("Pilot {pilot}", pilot = vehicle.pilot),
        tr!("Sensor {sensor}", sensor),
    ];
    rest.extend(vehicle.seats.map(|n| tr!("Seats {n}", n)));
    let limit = |name, printed| limit_text(rules, character, name, printed);
    let driving = [
        title.clone(),
        limit(tr!("Handling"), vehicle.handling),
        limit(tr!("Speed"), vehicle.speed),
        tr!(
            "Acceleration {acceleration}",
            acceleration = vehicle.acceleration
        ),
    ];
    let mut lines = vec![driving.join(" · "), rest.join(" · ")];
    let jumped_in = jumped_in_text(rules, character).filter(|_| pick.is_rigged(rules));
    lines.extend(jumped_in.map(|text| tr!("Jumped in: {text}", text)));
    Some(AttackText {
        title,
        lines,
        pool: character.vehicle_pool(rules, pick),
        counted: &[],
    })
}

/// "By itself: Initiative 6 + 4D6 · Perception 5 (Sensor 3)": what the Pilot of a vehicle or a
/// firing platform rolls, first with its autosofts, then without. Not for what only moves with
/// someone at the controls.
pub(super) fn autopilot_texts(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
) -> Vec<String> {
    let Some(auto) = character.autopilot(rules, pick) else {
        return Vec::new();
    };
    if !auto.acts() {
        return Vec::new();
    }
    let vehicle = pick.vehicle(rules);
    let test = |test: &AutopilotTest| {
        let limit = match test.kind {
            Autosoft::Clearsight => pick.sensor(rules).map(|n| tr!(" (Sensor {n})", n)),
            Autosoft::ElectronicWarfare | Autosoft::Targeting => None,
            _ => vehicle.map(|v| tr!(" (Handling {road})", road = road_text(v.handling))),
        };
        let limit = limit.unwrap_or_default();
        Some(format!("{} {}{limit}", test.kind.test(), test.dice?))
    };
    let tests = |trained| auto.tests.iter().filter(move |t| t.trained == trained);
    let initiative = auto.initiative;
    let initiative = initiative.map(|(value, dice)| {
        tr!(
            "Initiative {initiative}",
            initiative = initiative_text(&Initiative { base: value, dice })
        )
    });
    let shared = auto.shared && auto.runs_autosofts();
    let shared = shared.then(|| tr!("Autosofts of the console").to_owned());
    let own = initiative.into_iter().chain(tests(true).filter_map(test));
    let own: Vec<_> = own.chain(shared).collect();
    let untrained: Vec<_> = tests(false).filter_map(test).collect();
    let matrix = auto.matrix.as_ref();
    let matrix =
        matrix.map(|m| matrix_texts(m, character.master(rules, pick).and_then(|m| m.gear(rules))));
    let programs =
        (auto.shared && auto.runs_programs()).then(|| tr!("Programs of the console").to_owned());
    let matrix = matrix.into_iter().flatten().chain(programs).collect();
    let lines = [
        (tr!("By itself"), own),
        (tr!("Without autosoft, no printed rule"), untrained),
        (tr!("In the Matrix"), matrix),
    ];
    let lines = lines.into_iter().filter(|(_, parts)| !parts.is_empty());
    lines
        .map(|(title, parts)| format!("{title}: {}", parts.join(" · ")))
        .collect()
}

/// Without Attack and Sleaze, which are the Pilot rating and which no program for it changes.
fn matrix_texts(matrix: &VehicleMatrix, master: Option<&Gear>) -> [String; 4] {
    let [_, _, processing, _] = matrix.attributes;
    let [firewall, resistance] = defense_texts(&matrix.defense, master);
    [
        tr!("Data Processing {processing}", processing),
        firewall,
        resistance,
        tr!(
            "Defend against Trace Icon {dice}",
            dice = matrix.trace_defense
        ),
    ]
}

/// "Firewall 2 (5 to defend, from the cyberdeck)" and "Resist Matrix damage 4".
pub(super) fn defense_texts(defense: &DeviceDefense, master: Option<&Gear>) -> [String; 2] {
    let DeviceDefense {
        firewall,
        defense_firewall,
        damage_resistance,
        ..
    } = defense;
    let better = master.filter(|_| defense_firewall != firewall);
    let better = better.map(|m| {
        let from = master_title(m);
        tr!(
            " ({defense_firewall} to defend, from the {from})",
            defense_firewall,
            from
        )
    });
    [
        tr!(
            "Firewall {firewall}{better}",
            firewall,
            better = better.unwrap_or_default()
        ),
        tr!(
            "Resist Matrix damage {total}",
            total = damage_resistance.total()
        ),
    ]
}

pub(super) fn master_title(master: &Gear) -> &'static str {
    match master.category {
        GearCategory::RiggerConsoles => tr!("rigger console"),
        GearCategory::Cyberdecks => tr!("cyberdeck"),
        _ => tr!("commlink"),
    }
}

/// `master` by its `master_title`.
pub(super) fn slave_text(master: &str) -> String {
    tr!("Slave of the {master}", master)
}

/// "Noise reduction up to 3 · Slaves 2 of 12": what the autosofts it shares leave of it.
pub(super) fn console_text(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
) -> Option<String> {
    let gear = pick.gear(rules).filter(|g| g.is_console())?;
    let (used, _) = pick.sharing(rules)?;
    let device = u32::from(gear.device_rating?);
    let mut text = tr!(
        "Noise reduction up to {most}",
        most = device.saturating_sub(used)
    );
    match character.console(rules) {
        Some(console) if std::ptr::eq(console, pick) => {
            let (slaves, max) = character.slaves(rules, console)?;
            text += &tr!(" · Slaves {slaves} of {max}", slaves, max);
        }
        Some(_) => text += tr!(" · Another console is in use"),
        // Not bought yet.
        None => text += &tr!(" · Up to {max} slaves", max = gear.slaves_max()?),
    }
    Some(text)
}

/// "4/3" on and off the road, or one number for both.
pub(super) fn road_text([road, off]: [u8; 2]) -> String {
    if road == off {
        road.to_string()
    } else {
        format!("{road}/{off}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pilot_tells_what_it_does_by_itself() {
        let (rules, mut c) = rules_and_human();
        let pick = |gear: &str| toml::from_str::<GearPick>(gear).unwrap();
        let text = |c: &Character, gear: &str| autopilot_texts(&rules, c, &pick(gear));
        let soft = "[[with]]\nid = \"software/clearsight-autosoft\"\nrating = 4";
        assert_eq!(
            text(&c, &format!("id = \"drone/steel-lynx\"\n{soft}")),
            [
                "By itself: Initiative 6 + 4D6 · Perception 7 (Sensor 3)",
                "Without autosoft, no printed rule: Maneuvering 2 (Handling 5) · \
                    Evasion 3 (Handling 5) · Stealth 2 (Handling 5)",
                "In the Matrix: Data Processing 3 · Firewall 3 · Resist Matrix damage 6 · \
                    Defend against Trace Icon 3"
            ]
        );
        assert!(text(&c, "id = \"vehicle/ford-americar\"").is_empty());
        let car = text(&c, &format!("id = \"vehicle/ford-americar\"\n{soft}"));
        assert!(car[0].starts_with("By itself: Perception 5"), "{car:?}");
        let toolbox = "[[with]]\nid = \"software/toolbox\"";
        let car = text(&c, &format!("id = \"vehicle/ford-americar\"\n{toolbox}"));
        assert!(
            car[1].starts_with("In the Matrix: Data Processing 2"),
            "{car:?}"
        );

        let console = "id = \"device/radio-shack-remote-controller\"";
        let shown = |c: &Character, p: &GearPick| console_text(&rules, c, p).unwrap();
        let text = shown(&c, &pick(console));
        assert_eq!(text, "Noise reduction up to 2 · Up to 6 slaves");
        c.gear = vec![pick(&format!("{console}\n{soft}"))];
        let text = shown(&c, &c.gear[0]);
        assert_eq!(text, "Noise reduction up to 1 · Slaves 0 of 6");
        c.gear = vec![pick("id = \"device/maersk-spider\"")];
        let slave = pick("id = \"drone/steel-lynx\"\nslaved = true");
        let texts = autopilot_texts(&rules, &c, &slave);
        let matrix = texts.last().unwrap();
        assert!(
            matrix.contains("Firewall 3 (5 to defend, from the rigger console)"),
            "{matrix}"
        );
    }

    #[test]
    fn the_driver_defends_with_the_limit_of_the_vehicle() {
        let (rules, mut c) = rules_and_human();
        c.attributes.insert(Attribute::Reaction, 4);
        c.attributes.insert(Attribute::Intuition, 3);
        let growler = toml::from_str("id = \"vehicle/yamaha-growler\"").unwrap();
        let text = driver_defense_text(&rules, &c, &growler).unwrap();
        let evasive =
            "Evasive driving +3 · Interrupt Action · Initiative -10 · Not against ramming";
        assert_eq!(text.lines, ["Defense · Handling 4/5", evasive]);
        assert_eq!(text.pool.unwrap().total(), 7);
    }

    #[test]
    fn who_can_jump_in_sees_the_initiative() {
        let (rules, mut c) = rules_and_human();
        c.attributes.insert(Attribute::Reaction, 4);
        c.attributes.insert(Attribute::Intuition, 3);
        let pick = |gear: &str| toml::from_str::<GearPick>(gear).unwrap();
        let last = |c: &Character, gear: &str| {
            let text = vehicle_text(&rules, c, &pick(gear)).unwrap();
            text.lines.last().unwrap().clone()
        };
        let drone = "id = \"drone/mct-fly-spy\"";
        assert!(last(&c, drone).starts_with("Body"));
        c.gear = vec![pick("id = \"cyber/control-rig\"\nrating = 1")];
        let cable = "Jumped in: Initiative 7 + 4D6 by cable";
        let dice = "Vehicle actions +2 dice by cable or in hot-sim";
        assert_eq!(last(&c, drone), format!("{cable} · {dice}"));
        // It has no rigger interface.
        assert!(last(&c, "id = \"vehicle/ford-americar\"").starts_with("Body"));
        c.gear.push(pick("id = \"device/maersk-spider\""));
        let vr = c.virtual_reality(&rules).unwrap();
        let [cold, hot] = [SimMode::ColdSim, SimMode::HotSim]
            .map(|m| initiative_text(&c.sim_initiative(&rules, m, &vr.initiative)));
        assert_eq!(
            last(&c, drone),
            format!("{cable} · {cold} in cold-sim · {hot} in hot-sim · {dice}")
        );
        // An echo like a rig jumps in with the living persona alone.
        let magic = r#"
            type = "magic-type/technomancer"
            initiation = [{ metamagic = "echo/mind-over-machine" }]
        "#;
        c.magic = Some(toml::from_str(magic).unwrap());
        c.attributes.insert(Attribute::Resonance, 1);
        c.gear.clear();
        let living = last(&c, drone);
        assert!(living.starts_with("Jumped in: Initiative "), "{living}");
        assert!(living.ends_with(&format!("4D6 in hot-sim · {dice}")));
        c.gear = vec![pick("id = \"device/meta-link\"\npersona = true")];
        assert!(last(&c, drone).starts_with("Body"));
    }

    #[test]
    fn vehicles_read_like_the_table() {
        let (rules, c) = rules_and_human();
        let text = |gear: &str| {
            let pick: GearPick = toml::from_str(gear).unwrap();
            let text = vehicle_text(&rules, &c, &pick).unwrap();
            (text.lines, text.pool.is_some())
        };
        let (lines, dice) = text("id = \"vehicle/yamaha-growler\"");
        assert_eq!(
            lines,
            [
                "Pilot Ground Craft · Handling 4/5 · Speed 3/4 · Acceleration 1",
                "Body 5 · Armor 5 · Soak 10 · Monitor 15 · Pilot 1 · Sensor 1 · Seats 1"
            ]
        );
        assert!(dice);
        let mut dazed = c.clone();
        let bliss = "id = \"drug/bliss\"\ntaken = \"in-effect\"";
        dazed.gear.push(toml::from_str(bliss).unwrap());
        let growler = toml::from_str("id = \"vehicle/yamaha-growler\"").unwrap();
        let driving = vehicle_text(&rules, &dazed, &growler)
            .unwrap()
            .lines
            .remove(0);
        assert_eq!(
            driving,
            "Pilot Ground Craft · Handling 4/5 (limit 3/4) · Speed 3/4 (limit 2/3) · Acceleration 1"
        );
        let drone = "id = \"drone/mct-fly-spy\"\n[[with]]\nid = \"sensor/array\"\nrating = 2";
        let (lines, dice) = text(drone);
        assert_eq!(
            lines[1],
            "Body 1 · Armor 0 · Soak 1 · Monitor 7 · Pilot 3 · Sensor 2"
        );
        // Aircraft can't be flown untrained.
        assert!(!dice);
    }
}
