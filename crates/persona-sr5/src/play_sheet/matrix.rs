//! The persona with what it can do, and the devices of the character with what defends them.

use super::sheet::{Group, Listed, Test, dice, group, item_label, listed, made_of, times_text};
use super::*;
use crate::matrix::{defense_tests, vr_lacks};
use persona_sr5_core::character::SimMode;

const AR_VR: &str = "condition/using-ar-vr-simsense";

#[derive(Debug, Serialize)]
pub(super) struct Matrix {
    /// `None` for a living persona.
    device: Option<String>,
    rating: u8,
    /// `None` for what the device has not.
    attack: Option<u8>,
    sleaze: Option<u8>,
    data_processing: Option<u8>,
    firewall: Option<u8>,
    /// Running, and how many can.
    programs: Option<(u32, u32)>,
    /// Boxes; `None` for a living persona, whose Matrix damage is Stun damage.
    monitor: Option<i32>,
    /// Against what others do to it.
    tests: Vec<Test>,
    ways: Vec<Way>,
    /// What is missing for VR.
    lacks: Vec<&'static str>,
    /// Those with a test, by skill.
    actions: Vec<Group<Action>>,
}

/// A way to be online.
#[derive(Debug, Serialize)]
struct Way {
    /// The rule card about it: "ar", "cold-sim" or "hot-sim".
    id: &'static str,
    initiative: String,
}

#[derive(Debug, Serialize)]
struct Action {
    #[serde(flatten)]
    listed: Listed,
    attribute: String,
    /// The attribute that is the limit, and its value.
    limited_by: MatrixAttribute,
    limit: u8,
    dice: sheet::Dice,
}

#[derive(Debug, Serialize)]
pub(super) struct Devices {
    networks: Vec<Network>,
    /// Those that are neither slave nor master, by name.
    others: Vec<Device>,
}

/// A master with its slaves.
#[derive(Debug, Serialize)]
struct Network {
    /// Of a rigger console, else of a commlink or deck.
    console: bool,
    /// How many slaves it has, and how many it can have.
    used: u32,
    max: u32,
    master: Device,
    slaves: Vec<Device>,
}

#[derive(Debug, Clone, Serialize)]
struct Device {
    name: String,
    rating: i32,
    firewall: i32,
    /// The Firewall it defends with, which may be that of its master.
    defends: i32,
    /// By the attribute the test names: Willpower, Logic and Intuition.
    dice: Vec<i32>,
    /// Against Matrix damage.
    resist: i32,
    /// Boxes; `None` for a slave that is a master too and has them there.
    monitor: Option<i32>,
    /// The persona runs on it, so they share a monitor.
    persona: bool,
    wifi_off: bool,
}

impl Matrix {
    pub(super) fn of(rules: &Rules, character: &Character) -> Option<Self> {
        let persona = character.persona(rules)?;
        let vr = character.virtual_reality(rules)?;
        let value = |attribute| Some(persona.attribute(rules, attribute)?.total());
        let device = persona.device.as_ref().map(|(_, pick)| *pick);
        let ar = Way {
            id: "ar",
            initiative: initiative_text(&character.derived(rules).initiative),
        };
        let modes = vr.modes.iter().map(|mode| Way {
            id: match mode {
                SimMode::ColdSim => "cold-sim",
                SimMode::HotSim => "hot-sim",
            },
            initiative: initiative_text(&vr.initiative_in(*mode)),
        });
        let tests = defense_tests().map(|(label, test)| {
            let pool = character.test_pool(rules, test);
            Test {
                label: label.into(),
                dice: dice(rules, &pool),
                made: made_of(&pool, None),
                limit: None,
            }
        });
        Some(Self {
            device: device.map(|pick| item_label(rules, pick)),
            rating: persona.device_rating,
            attack: value(MatrixAttribute::Attack),
            sleaze: value(MatrixAttribute::Sleaze),
            data_processing: value(MatrixAttribute::DataProcessing),
            firewall: value(MatrixAttribute::Firewall),
            programs: device.and_then(|pick| pick.program_slots(rules)),
            monitor: persona.monitor(),
            tests: tests.into(),
            ways: std::iter::once(ar).chain(modes).collect(),
            lacks: vr_lacks(&vr),
            actions: actions(rules, character),
        })
    }
}

fn actions(rules: &Rules, character: &Character) -> Vec<Group<Action>> {
    // What no single pool has, as it is about all of them.
    let mut always = character.situational_dice(rules);
    always.retain(|bonus| bonus.when == Some(AR_VR));
    let always = left_out(rules, &always, &[]);
    let all = rules.matrix_actions.iter().filter_map(|action| {
        let test = action.test.as_ref()?;
        let pool = character.matrix_pool(rules, &action.id)?;
        let limit = character.matrix_limit(rules, &action.id)?;
        let mut dice = sheet::dice_beside(rules, &pool, &[BonusKind::Limit]);
        // The attribute stands elsewhere without them.
        dice.remarks.extend(limit.bonuses.iter().map(|bonus| {
            tr!(
                "{by} ({source}), included",
                by = by_text(bonus.kind, bonus.by),
                source = source_label(rules, bonus.source)
            )
        }));
        dice.remarks.extend(always.iter().cloned());
        let action = Action {
            listed: listed(rules, "matrix-actions", &action.id),
            attribute: abbreviation(test.attribute),
            limited_by: test.limit,
            limit: limit.total(),
            dice,
        };
        Some((display_name(rules, "skills", &test.skill), action))
    });
    let mut skills: BTreeMap<String, Vec<Action>> = BTreeMap::new();
    for (skill, action) in all {
        skills.entry(skill).or_default().push(action);
    }
    let groups = skills.into_iter().filter_map(|(skill, mut actions)| {
        actions.sort_by_cached_key(|a| sort_key(&a.listed.name));
        group(skill, actions)
    });
    groups.collect()
}

impl Devices {
    pub(super) fn of(rules: &Rules, character: &Character) -> Self {
        let persona = character.persona(rules);
        let persona = persona.as_ref().and_then(|p| p.device.as_ref());
        let persona = persona.map(|(_, pick)| *pick);
        let is = |pick: &GearPick, other: Option<&GearPick>| {
            other.is_some_and(|other| std::ptr::eq(pick, other))
        };
        let device = |pick| Device::all(rules, character, pick, persona);
        let mut picks: Vec<_> = character.gear.iter().collect();
        picks.sort_by_cached_key(|pick| sort_key(&item_label(rules, pick)));
        let mut others = Vec::new();
        let console = character.console(rules).map(|master| (true, master));
        let link = character.link(rules).map(|master| (false, master));
        let masters: Vec<_> = console.into_iter().chain(link).collect();
        let leads = |pick: &GearPick| {
            let mut masters = masters.iter();
            masters.any(|(_, master)| is(pick.unit(rules), Some(master)))
        };
        for pick in &picks {
            // Of several of a kind one is the master.
            let led = usize::from(leads(pick));
            if character.master(rules, pick).is_none() {
                others.extend(device(pick).into_iter().skip(led));
            }
        }
        let networks = masters.iter().filter_map(|(console, master)| {
            let (used, max) = character.slaves(rules, master)?;
            let slaves = picks.iter();
            let slaves = slaves.filter(|pick| is(master, character.master(rules, pick)));
            // An implant is named as such.
            let whole = picks.iter().find(|pick| is(pick.unit(rules), Some(master)));
            Some(Network {
                console: *console,
                used,
                max,
                master: device(whole.unwrap_or(master)).into_iter().next()?,
                slaves: slaves
                    .flat_map(|pick| {
                        let mut slaves = device(pick);
                        // Such as a console in the network of a commlink.
                        if leads(pick) {
                            slaves[0].monitor = None;
                        }
                        slaves
                    })
                    .collect(),
            })
        });
        Self {
            networks: networks.collect(),
            others,
        }
    }
}

impl Device {
    /// Vehicles and what a persona can run on one by one, as each has a monitor; of other things
    /// there is one for all, however many.
    fn all(
        rules: &Rules,
        character: &Character,
        pick: &GearPick,
        persona: Option<&GearPick>,
    ) -> Vec<Self> {
        let Some(defense) = character.device_defense(rules, pick) else {
            return Vec::new();
        };
        let unit = pick.unit(rules);
        let alone =
            unit.gear(rules).is_some_and(Gear::runs_persona) || pick.vehicle(rules).is_some();
        let name = item_label(rules, pick);
        let amount = pick.amount(rules);
        let dice = |attribute| defense.defense.iter().find(|(a, _)| *a == attribute);
        let dice = [Attribute::Willpower, Attribute::Logic, Attribute::Intuition].map(dice);
        let device = |name, first: bool| Self {
            name,
            rating: defense.device_rating,
            firewall: defense.firewall,
            defends: defense.defense_firewall,
            dice: dice.iter().flatten().map(|(_, n)| *n).collect(),
            resist: defense.damage_resistance.total(),
            monitor: Some(defense.monitor()),
            persona: first && persona.is_some_and(|p| std::ptr::eq(p, unit)),
            wifi_off: pick.offline,
        };
        match amount {
            2.. if alone => (1..=amount)
                .map(|number| device(tr!("{name}, no. {number}", name, number), number == 1))
                .collect(),
            _ => vec![device(times_text(name, amount), true)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_gear(gear: &str) -> (Rules, Character) {
        let (rules, mut character) = rules_and_human();
        #[derive(Deserialize)]
        struct Bag {
            gear: Vec<GearPick>,
        }
        character.gear = toml::from_str::<Bag>(gear).unwrap().gear;
        (rules, character)
    }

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
}
