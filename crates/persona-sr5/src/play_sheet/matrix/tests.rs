use super::*;

#[test]
fn a_persona_tells_the_ways_online() {
    let (rules, mut character) = with_gear("gear = [{ id = \"device/erika-mcd-1\" }]");
    character.attributes.insert(Attribute::Logic, 3);
    let matrix = Matrix::of(&rules, &character).unwrap();
    let ways = |matrix: &Matrix| matrix.ways.iter().map(|w| w.id).collect::<Vec<_>>();
    assert_eq!(ways(&matrix), ["ar"]);
    assert_eq!(matrix.lacks.len(), 1);
    assert_eq!(matrix.monitor, Some(9));
    assert_eq!(matrix.tests[0].made, "Device Rating + Firewall");
    let trodes = "id = \"device/trodes\"";
    character.gear.push(toml::from_str(trodes).unwrap());
    let matrix = Matrix::of(&rules, &character).unwrap();
    assert_eq!(ways(&matrix), ["ar", "cold-sim", "hot-sim"]);
    assert!(matrix.lacks.is_empty());
    for id in ways(&matrix) {
        let id = format!("rule-card/{id}");
        assert!(rules.rule_cards.iter().any(|card| card.id == id), "{id}");
    }
    assert!(!matrix.actions.is_empty());

    character.gear.clear();
    assert!(Matrix::of(&rules, &character).is_none());
    character.attributes.insert(Attribute::Resonance, 4);
    character.magic = Some(toml::from_str("type = \"magic-type/technomancer\"").unwrap());
    let living = Matrix::of(&rules, &character).unwrap();
    assert_eq!((living.device.clone(), living.monitor), (None, None));
    assert_eq!(ways(&living), ["ar", "hot-sim"]);
}

#[test]
fn each_device_is_there_once() {
    let (rules, character) = with_gear(
        r#"gear = [
            { id = "drone/mct-fly-spy", quantity = 2, slaved = true },
            { id = "weapon/ares-predator-v", slaved = true },
            { id = "device/meta-link" },
            { id = "device/hermes-ikon", quantity = 2, persona = true },
            { id = "explosive/smoke-grenade", quantity = 5 },
        ]"#,
    );
    let devices = Devices::of(&rules, &character);
    let names = |all: &[Device]| all.iter().map(|d| d.name.clone()).collect::<Vec<_>>();
    let [network] = &devices.networks[..] else {
        panic!("{devices:?}");
    };
    assert!(!network.console && network.master.persona);
    assert_eq!(network.master.name, "Hermes Ikon, no. 1");
    assert_eq!(network.used, 3);
    let slaves = [
        "Ares Predator V",
        "MCT Fly-Spy, no. 1",
        "MCT Fly-Spy, no. 2",
    ];
    assert_eq!(names(&network.slaves), slaves);
    let others = names(&devices.others);
    assert!(others.contains(&"Hermes Ikon, no. 2".into()), "{others:?}");
    assert!(others.contains(&"Meta Link".into()), "{others:?}");
    assert!(devices.others.iter().all(|device| !device.persona));
}

#[test]
fn a_console_in_a_network_has_one_monitor() {
    let (rules, character) = with_gear(
        r#"gear = [
            { id = "device/hermes-ikon", persona = true },
            { id = "device/scratch-built-junk", slaved = true },
        ]"#,
    );
    let devices = Devices::of(&rules, &character);
    let [console, link] = &devices.networks[..] else {
        panic!("{devices:?}");
    };
    assert!(console.console && console.master.monitor.is_some());
    assert_eq!(link.slaves.len(), 1);
    assert_eq!(link.slaves[0].monitor, None);
    assert!(devices.others.is_empty());
}
