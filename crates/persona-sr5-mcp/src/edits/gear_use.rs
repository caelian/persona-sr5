use super::*;

/// The edits of using gear.
pub fn make(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    match edit {
        Edit::SetMainHand { side } => {
            if !c.sides(rules, LimbPlace::Arm).contains(side) {
                return Err(format!("the character has no {} arm", side.name()));
            }
            edit::set_main_hand(rules, c, *side);
        }
        Edit::SetWeaponHand { place, hand } => {
            let gear = gear_at(c, place)?.gear(rules);
            let host = host_of(c, place).and_then(|p| p.gear(rules));
            if !gear.is_some_and(|g| c.grips(rules, g, host).contains(hand)) {
                return Err("the item can't be held like that".into());
            }
            gear::set_hand(rules, c, place, *hand);
        }
        Edit::LoadWeapon { place, ammo, way } => {
            let gear = gear_at(c, place)?.gear(rules);
            let ways = gear.map_or(&[][..], |g| &g.weapons);
            let ammo = ammo.map(|i| gear_at(c, &vec![i])).transpose()?;
            let ammo = ammo.map(|a| Loaded::with(rules, a));
            let fits = |w: &Weapon| match &ammo {
                Some(ammo) => ammo.fits(rules, w),
                None => w.fires.is_some(),
            };
            let wanted = (0..ways.len()).filter(|i| way.is_none_or(|way| way == *i));
            let ways: Vec<_> = wanted.filter(|i| fits(&ways[*i])).collect();
            if ways.is_empty() {
                return Err("the item does not fire that".into());
            }
            for way in ways {
                gear::set_loaded(rules, c, place, way, ammo.clone());
            }
        }
        Edit::SwitchGear { place, on } => {
            let pick = gear_at(c, place)?;
            if let Some(why) = gear::stopped_by(rules, c, place).filter(|_| *on) {
                return Err(format!("gear `{}`: {why}", pick.id));
            }
            gear::switch(rules, c, place, *on);
        }
        Edit::BurnSin { place, on } => {
            if !gear_at(c, place)?.is_fake_sin() {
                return Err("the item is no fake SIN".into());
            }
            gear::edit_at(c, place, |p| p.burned = *on);
        }
        Edit::TakeDrug { place, taken } => {
            if gear_at(c, place)?.drug(rules).is_none() {
                return Err("the item is no drug".into());
            }
            gear::set_taken(c, place, *taken);
        }
        Edit::SwitchWifi { place, on } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(|g| g.has_wifi_switch()) {
                return Err("the item has no WiFi to switch".into());
            }
            gear::switch_wifi(rules, c, place, *on);
        }
        Edit::SlaveGear { item, on } => {
            let pick = gear_at(c, &vec![*item])?;
            if !pick.is_device(rules) {
                return Err("the item is no device".into());
            }
            if *on && c.possible_master(rules, pick).is_none() {
                return Err("the character has no other device it can be a slave of".into());
            }
            if let Some(why) = gear::slaving_stopped_by(rules, c, *item).filter(|_| *on) {
                return Err(why);
            }
            c.gear[*item].slaved = *on;
        }
        Edit::UseConsole { console } => {
            let gear = gear_at(c, &vec![*console])?.gear(rules);
            if !gear.is_some_and(Gear::is_console) {
                return Err("the item is no rigger console".into());
            }
            gear::use_console(c, *console);
        }
        Edit::RunPersona { place } => {
            if let Some(place) = place {
                let gear = gear_at(c, place)?.gear(rules);
                if !gear.is_some_and(Gear::runs_persona) {
                    return Err("no persona runs on the item".into());
                }
            }
            gear::run_persona(c, place.as_ref());
        }
        Edit::ArrangeDeck {
            place,
            attribute,
            step,
        } => {
            let gear = gear_at(c, place)?.gear(rules);
            let array = gear.and_then(|g| g.attribute_array);
            let array = array.ok_or("the item is no cyberdeck")?;
            if *step >= array.len() {
                return Err(format!("`step` goes from 0 to {}", array.len() - 1));
            }
            gear::arrange(c, place, *attribute, *step);
        }
        Edit::OverclockDeck { place, attribute } => {
            if !gear::can_overclock(rules, c, gear_at(c, place)?) {
                return Err("only an Overclocker can, and only a cyberdeck".into());
            }
            gear::overclock(c, place, *attribute);
        }
        Edit::BondFocus { place, on, .. } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(Gear::is_focus) {
                return Err("the item is no focus".into());
            }
            gear::edit_at(c, place, |p| p.bonded = *on);
        }
        _ => unreachable!("only called for the edits of using gear"),
    }
    Ok(())
}
