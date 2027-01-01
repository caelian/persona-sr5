use super::*;
use crate::rules_and_human;
use persona_sr5_core::rules::Attribute;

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
    let evasive = "Evasive driving +3 · Interrupt Action · Initiative -10 · Not against ramming";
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
