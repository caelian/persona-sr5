use std::collections::BTreeMap;

use persona_sr5_core::character::{
    self, BonusKind, Character, DeviceDefense, SimMode, VirtualReality,
};
use persona_sr5_core::names::{
    by_name, display_name, form_label, gear_label, initiative_text, notes,
};
use persona_sr5_core::rules::{Category, MatrixAttribute, Rules, Sprite, Test};
use serde_json::{Value, json};

use super::gear::items;
use super::{explained, explained_as, pool_beside, pool_value};

pub(super) fn console(rules: &Rules, c: &Character) -> Option<Value> {
    c.console(rules).map(|console| {
        let sharing = console.sharing(rules);
        let slaves = c.slaves(rules, console);
        json!({
            "console": gear_label(rules, console),
            "autosofts-shared": sharing.map(|(used, _)| used),
            "autosofts-max": sharing.map(|(_, max)| max),
            "noise-reduction-left": sharing.map(|(used, max)| max.saturating_sub(used)),
            "slaves": slaves.map(|(used, _)| used),
            "slaves-max": slaves.map(|(_, max)| max),
        })
    })
}

/// Into a vehicle or drone with a rigger interface; `None` without a control rig or an echo like
/// one.
pub(super) fn jumped_in(rules: &Rules, c: &Character) -> Option<Value> {
    c.jumps_in(rules).then(|| {
        // Not in the `dice` of vehicles and their weapons.
        let dice = "vehicle-action-dice";
        let vr = c.virtual_reality(rules);
        // Null for an echo like a control rig without a port for the cable.
        let by_cable = c.jumped_in_by_cable(rules);
        let by_cable = by_cable.map(|value| sim_mode(rules, c, SimMode::HotSim, &value, dice));
        json!({
            "by-cable": by_cable,
            "over-the-matrix": vr.map_or(Vec::new(), |vr| sim_modes(rules, c, &vr, dice)),
        })
    })
}

pub(super) fn matrix(rules: &Rules, c: &Character) -> Option<Value> {
    c.persona(rules).map(|persona| {
        let total = |a| persona.attribute(rules, a).map(|value| explained(rules, &value));
        let attributes = MatrixAttribute::ALL.map(|a| (a, total(a)));
        let actions = rules.matrix_actions.iter().filter(|a| a.test.is_some());
        let actions = by_name(actions, |a| display_name(rules, Category::MatrixActions, &a.id));
        let actions = actions.into_iter().map(|action| {
            json!({
                "action": action.id,
                "notes": notes(rules, Category::MatrixActions, &action.id),
                "dice": c.matrix_pool(rules, &action.id).map(|pool| pool_beside(rules, &pool, &[BonusKind::Limit])),
                "limit": c.matrix_limit(rules, &action.id).map(|limit| explained(rules, &limit)),
            })
        });
        let device = persona.device.as_ref();
        let programs = device.and_then(|(_, pick)| pick.program_slots(rules));
        let dice = |test| pool_value(rules, &c.test_pool(rules, test));
        let agent = persona.agent(rules).map(|agent| {
            json!({ "dice": agent.dice, "initiative": initiative_text(&agent.initiative) })
        });
        let vr = c.virtual_reality(rules).map(|vr| {
            json!({
                // Its dice are not in the `dice` of the actions.
                "modes": sim_modes(rules, c, &vr, "matrix-action-dice"),
                "lacks-neural-interface": vr.lacks_neural_interface,
                "lacks-sim-module": vr.lacks_sim_module,
            })
        });
        json!({
            "virtual-reality": vr,
            "programs-running": programs.map(|(used, _)| used),
            "programs-max": programs.map(|(_, max)| max),
            "agent": agent,
            "matrix-damage-resistance": dice(Test::MatrixDamage),
            "biofeedback-resistance": dice(Test::BiofeedbackDamage),
            "trace-icon-defense": dice(Test::TraceDefense),
            "device": persona.device.as_ref().map(|(_, pick)| gear_label(rules, pick)),
            "place": persona.device.as_ref().map(|(place, _)| place),
            "device-rating": persona.device_rating,
            "matrix-monitor": persona.monitor(),
            "attributes": BTreeMap::from(attributes),
            "actions": actions.collect::<Vec<_>>(),
        })
    })
}

/// Without a `limit` it is the Level of the complex form or sprite.
pub(super) fn resonance(rules: &Rules, c: &Character) -> Option<Value> {
    c.living_persona(rules).map(|_| {
        let actions = by_name(&rules.resonance_actions, |a| {
            display_name(rules, Category::ResonanceActions, &a.id)
        });
        let actions = actions.into_iter().filter_map(|action| {
            let test = action.test.as_ref()?;
            Some(json!({
                "action": action.id,
                "dice": c.resonance_pool(rules, &action.id).map(|pool| pool_value(rules, &pool)),
                "limit": test.limit.map(|limit| explained(rules, &c.limit(rules, limit))),
            }))
        });
        let forms = c.magic.iter().flat_map(|m| &m.complex_forms);
        let forms = by_name(forms, |form| form_label(rules, form));
        let forms = forms.into_iter().map(|form| {
            json!({
                "form": form.id,
                "matrix-attribute": form.matrix_attribute,
                "dice-to-thread": c.threading_pool(rules, &form.id).map(|pool| pool_value(rules, &pool)),
            })
        });
        let level = c.sprite_level(rules);
        let sprites = c.magic.iter().flat_map(|m| &m.sprites);
        let sprites = by_name(sprites, |pick| display_name(rules, Category::Sprites, &pick.id));
        let sprites = sprites.into_iter().filter_map(|pick| {
            let sprite = pick.sprite(rules)?;
            let attributes = MatrixAttribute::ALL.map(|a| (a, sprite.attribute(a, level)));
            Some(json!({
                "sprite": pick.id,
                "level": level,
                "tasks": pick.tasks,
                "attributes": BTreeMap::from(attributes),
                "initiative": initiative_text(&sprite.initiative(level)),
                "monitor": Sprite::monitor(level),
                // For all its skills and powers.
                "dice": Sprite::dice(level),
                "skills": sprite.skills,
                "powers": sprite.powers,
            }))
        });
        json!({
            "actions": actions.collect::<Vec<_>>(),
            "complex-forms": forms.collect::<Vec<_>>(),
            "sprites": sprites.collect::<Vec<_>>(),
        })
    })
}

pub(super) fn network(rules: &Rules, c: &Character) -> Value {
    let devices = items(rules, c).into_iter().filter_map(|(i, pick)| {
        let defense = c.device_defense(rules, pick)?;
        Some(json!({
            "item": i,
            "device": gear_label(rules, pick),
            "slave-of": c.master(rules, pick).map(|master| gear_label(rules, master)),
            "defense": device_defense(rules, &defense),
        }))
    });
    let link = c.link(rules);
    let slaves = link.and_then(|link| c.slaves(rules, link));
    json!({
        "master": link.map(|link| gear_label(rules, link)),
        "slaves": slaves.map(|(used, _)| used),
        "slaves-max": slaves.map(|(_, max)| max),
        "devices": devices.collect::<Vec<_>>(),
    })
}

/// The ways into VR, with the dice they add under the name `dice`.
fn sim_modes(rules: &Rules, c: &Character, vr: &VirtualReality, dice: &str) -> Vec<Value> {
    let modes = vr.modes.iter();
    let modes = modes.map(|mode| sim_mode(rules, c, *mode, &vr.initiative, dice));
    modes.collect()
}

fn sim_mode(
    rules: &Rules,
    c: &Character,
    mode: SimMode,
    initiative: &character::Value,
    dice: &str,
) -> Value {
    let total = json!(initiative_text(&c.sim_initiative(rules, mode, initiative)));
    json!({
        "mode": mode,
        "initiative": explained_as(rules, total, initiative),
        dice: mode.action_dice(),
    })
}

pub(super) fn device_defense(rules: &Rules, defense: &DeviceDefense) -> Value {
    json!({
        "device-rating": defense.device_rating,
        "matrix-monitor": defense.monitor(),
        "firewall": defense.firewall,
        "firewall-to-defend": defense.defense_firewall,
        // By the attribute the test names.
        "dice-to-defend": BTreeMap::from(defense.defense),
        "matrix-damage-resistance": pool_value(rules, &defense.damage_resistance),
    })
}
