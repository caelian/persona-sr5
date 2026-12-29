//! What vehicles, foci, drugs and other things take at the table.

use super::drugs::{drug_texts, habit_with};
use super::sheet::{
    Dice, Group, Item, dice, dice_beside, group, is_armor, item, item_label, known_gear, times_text,
};
use super::weapons::weapon_ways;
use super::*;
use persona_sr5_core::character::Control;

/// Dice for a test.
#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Roll {
    label: String,
    /// "7", for the Initiative "6 + 4D6".
    dice: String,
    /// Without an autosoft, which has no printed rule.
    doubtful: bool,
}

#[derive(Debug, Serialize)]
pub(super) struct Focus {
    #[serde(flatten)]
    item: Item,
    force: u8,
    does: Option<String>,
    /// The weapon it is in.
    within: Option<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct Drug {
    #[serde(flatten)]
    owned: Owned,
    /// "Inhalation", "Immediate", "Lasts 10 x 1D6 minutes"
    about: Vec<String>,
    in_effect: Vec<String>,
    afterwards: Vec<String>,
    addiction: Option<String>,
}

/// A thing of which it counts how many there are; its name is without that.
#[derive(Debug, Serialize)]
pub(super) struct Owned {
    #[serde(flatten)]
    item: Item,
    /// What is used up has it in its name too.
    rating: Option<u8>,
    amount: u32,
    /// The weapons that ammunition is for.
    weapon: Option<&'static str>,
}

fn roll(label: impl Into<String>, dice: impl ToString) -> Roll {
    Roll {
        label: label.into(),
        dice: dice.to_string(),
        doubtful: false,
    }
}

/// The rolls with the weapons of a vehicle, those of its Pilot or those of the character.
fn weapon_rolls(
    rules: &Rules,
    character: &Character,
    vehicle: &GearPick,
    by_itself: bool,
) -> Vec<(Roll, Vec<String>)> {
    let mounted = character.mounted_weapons(rules, vehicle);
    let rolls = mounted.flat_map(|(pick, gear, host)| {
        let name = item_label(rules, pick);
        let ways = weapon_ways(rules, character, pick, gear, host);
        let ways = ways.filter(|way| (way.control == Some(Control::Itself)) == by_itself);
        let rolls = ways.filter_map(|way| {
            let mut label = match &way.usage {
                Some(usage) => format!("{name} ({usage})"),
                None => name.clone(),
            };
            if way.control == Some(Control::ByHand) {
                label = tr!("{weapon}, by hand", weapon = label);
            }
            let Dice { total, remarks } = dice_beside(rules, way.pool.as_ref()?, way.counted);
            let remarks = remarks.into_iter().map(|r| format!("{label}: {r}"));
            let remarks = remarks.collect();
            Some((roll(label, total), remarks))
        });
        rolls.collect::<Vec<_>>()
    });
    rolls.collect()
}

/// What the character rolls with a vehicle, and what there is to say about that.
pub(super) fn driver_rolls(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
) -> (Vec<Roll>, Vec<String>) {
    let mut rolls = Vec::new();
    let mut remarks = Vec::new();
    let skill = pick.vehicle(rules).map(|v| &v.skill);
    let skill = skill.map_or(String::new(), |id| display_name(rules, "skills", id));
    match character.vehicle_pool(rules, pick) {
        Some(pool) => {
            let driving = dice(rules, &pool);
            let defense = dice(rules, &character.driver_defense(rules, pick));
            let own = defense.remarks.into_iter();
            let own = own.filter(|remark| !driving.remarks.contains(remark));
            let own: Vec<_> = own
                .map(|remark| format!("{}: {remark}", tr!("Defense")))
                .collect();
            remarks.extend(driving.remarks);
            remarks.extend(own);
            rolls.push(roll(skill, driving.total));
            rolls.push(roll(tr!("Defense"), defense.total));
        }
        None => remarks.push(tr!("{skill}: you lack this skill", skill)),
    }
    for (roll, more) in weapon_rolls(rules, character, pick, false) {
        rolls.push(roll);
        remarks.extend(more);
    }
    (rolls, remarks)
}

/// What a vehicle rolls by itself, and what there is to say about that.
pub(super) fn own_rolls(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
) -> (Vec<Roll>, Vec<String>) {
    let Some(auto) = character.autopilot(rules, pick).filter(|auto| auto.acts()) else {
        return Default::default();
    };
    let initiative = auto.initiative.map(|(base, dice)| {
        let initiative = Initiative { base, dice };
        roll(tr!("Initiative"), initiative_text(&initiative))
    });
    let mut rolls: Vec<_> = initiative.into_iter().collect();
    let mut remarks = Vec::new();
    for (roll, more) in weapon_rolls(rules, character, pick, true) {
        rolls.push(roll);
        remarks.extend(more);
    }
    // First with its autosofts.
    for trained in [true, false] {
        let tests = auto.tests.iter().filter(|test| test.trained == trained);
        rolls.extend(tests.filter_map(|test| {
            Some(Roll {
                doubtful: !trained,
                ..roll(test.kind.test(), test.dice?)
            })
        }));
    }
    if let Some(matrix) = &auto.matrix {
        rolls.push(roll(tr!("Against Trace Icon"), matrix.trace_defense));
    }
    if auto.shared {
        let softs = auto.runs_autosofts();
        remarks.extend(softs.then(|| tr!("Autosofts of the console").to_owned()));
        let programs = auto.runs_programs();
        remarks.extend(programs.then(|| tr!("Programs of the console").to_owned()));
    }
    (rolls, remarks)
}

/// The name of what has its rating or Force elsewhere.
fn unrated_label(rules: &Rules, pick: &GearPick) -> String {
    let unrated = GearPick {
        rating: None,
        ..pick.clone()
    };
    item_label(rules, &unrated)
}

pub(super) fn foci(rules: &Rules, character: &Character) -> Vec<Focus> {
    let foci = character.all_foci(rules).into_iter().map(|(place, pick)| {
        let name = unrated_label(rules, pick);
        let host = character.gear.get(place[0]).filter(|_| place.len() > 1);
        let mut item = item(rules, character, pick);
        item.name = times_text(name, pick.amount(rules));
        Focus {
            item,
            force: pick.rating.unwrap_or(0),
            does: focus_text(rules, pick),
            within: host.map(|host| item_label(rules, host)),
        }
    });
    let mut foci: Vec<_> = foci.collect();
    foci.sort_by_cached_key(|focus| (sort_key(&focus.item.name), focus.force));
    foci
}

/// What has no place of its own on the sheet.
fn others<'a>(
    rules: &'a Rules,
    character: &'a Character,
) -> impl Iterator<Item = (&'a GearPick, &'a Gear)> {
    known_gear(rules, character).filter(|(_, gear)| {
        let elsewhere = is_armor(gear)
            || gear.is_implant()
            || gear.vehicle.is_some()
            || !gear.weapons.is_empty()
            || gear.is_focus();
        !elsewhere
    })
}

fn owned(rules: &Rules, character: &Character, pick: &GearPick, name: String) -> Owned {
    let mut item = item(rules, character, pick);
    item.name = name;
    Owned {
        item,
        rating: pick.rating,
        amount: pick.amount(rules),
        weapon: None,
    }
}

pub(super) fn drugs(rules: &Rules, character: &Character) -> Vec<Drug> {
    let drugs = others(rules, character).filter_map(|(pick, gear)| {
        let texts = drug_texts(rules, character, pick)?;
        let mut owned = owned(rules, character, pick, item_label(rules, pick));
        owned.item.notes = texts.beside;
        let features = feature_names(rules, &gear.features);
        owned.item.notes.extend(features);
        let habit = character.habit(rules, &pick.id);
        Some(Drug {
            owned,
            about: texts.taken.into(),
            in_effect: texts.in_effect,
            afterwards: texts.afterwards,
            addiction: habit_with(&habit, |n| tr!("Rating {n}", n)),
        })
    });
    let mut drugs: Vec<_> = drugs.collect();
    drugs.sort_by_cached_key(|drug| sort_key(&drug.owned.item.name));
    drugs
}

pub(super) fn supplies(rules: &Rules, character: &Character) -> Vec<Owned> {
    let supplies = others(rules, character).filter(|(_, g)| g.used_up && g.drug.is_none());
    let supplies = supplies.map(|(pick, _)| {
        // It stands below the name.
        let of_all = GearPick {
            class: None,
            ..pick.clone()
        };
        Owned {
            weapon: pick.class.map(|class| class.title()),
            ..owned(rules, character, pick, item_label(rules, &of_all))
        }
    });
    let mut supplies: Vec<_> = supplies.collect();
    supplies.sort_by_cached_key(|own| (sort_key(&own.item.name), own.weapon));
    supplies
}

/// The same thing twice is one entry.
pub(super) fn equipment(rules: &Rules, character: &Character) -> Vec<Group<Owned>> {
    let is_identity =
        |gear: &Gear| ["identity/fake-sin", "identity/fake-license"].contains(&&*gear.id);
    let kept = others(rules, character);
    let kept = kept.filter(|(_, g)| !g.used_up && g.drug.is_none() && !is_identity(g));
    let mut kept: Vec<_> = kept.collect();
    kept.sort_by_key(|(_, gear)| gear.category as usize);
    let mut groups: Vec<(&str, Vec<Owned>)> = Vec::new();
    for (pick, gear) in kept {
        let own = owned(rules, character, pick, unrated_label(rules, pick));
        let title = heading(gear.category);
        let at = groups.iter().position(|(other, _)| *other == title);
        let at = at.unwrap_or_else(|| {
            groups.push((title, Vec::new()));
            groups.len() - 1
        });
        let entries = &mut groups[at].1;
        let same = entries.iter_mut();
        let mut same = same.filter(|other| other.item == own.item && other.rating == own.rating);
        match same.next() {
            Some(same) => same.amount += own.amount,
            None => entries.push(own),
        }
    }
    let groups = groups.into_iter().filter_map(|(title, mut entries)| {
        entries.sort_by_cached_key(|own| (sort_key(&own.item.name), own.rating));
        group(title, entries)
    });
    groups.collect()
}

/// Broader than the categories, so that few things have not one each.
fn heading(category: GearCategory) -> &'static str {
    use GearCategory::*;
    match category {
        Commlinks | Cyberdecks | RiggerConsoles | Accessories | RfidTags | Communications
        | Identification => tr!("Electronics"),
        Optics | Audio | Sensors => tr!("Vision, audio and sensors"),
        Programs | Software | Skillsofts | Autosofts => tr!("Software"),
        Tools | SecurityDevices | BurglaryTools | IndustrialChemicals | SurvivalGear => {
            tr!("Tools")
        }
        other => other.title(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_tell_who_rolls_what() {
        let (rules, mut character) = with_gear(
            r#"gear = [{ id = "drone/mct-fly-spy", with = [
                { id = "software/clearsight-autosoft", rating = 4 }] }]"#,
        );
        character.attributes.insert(Attribute::Reaction, 3);
        character.attributes.insert(Attribute::Intuition, 4);
        let pick = character.gear[0].clone();
        let (driver, remarks) = driver_rolls(&rules, &character, &pick);
        assert!(
            driver.is_empty() && remarks.len() == 1,
            "{driver:?} {remarks:?}"
        );
        character.skills.push(SkillPick {
            id: pick.vehicle(&rules).unwrap().skill.clone(),
            rating: 3,
            ..Default::default()
        });
        let (driver, _) = driver_rolls(&rules, &character, &pick);
        assert_eq!(driver.len(), 2);
        assert_eq!(driver[1], roll("Defense", 7));
        let (itself, _) = own_rolls(&rules, &character, &pick);
        let of = |label: &str| itself.iter().find(|roll| roll.label == label).unwrap();
        assert_eq!(itself[0].label, "Initiative");
        assert!(!of("Perception").doubtful && of("Evasion").doubtful);
    }

    #[test]
    fn things_are_where_they_are_needed() {
        let (rules, character) = with_gear(
            r#"gear = [
                { id = "identity/fake-sin", rating = 4, detail = "Jane Doe" },
                { id = "drug/jazz", quantity = 3 },
                { id = "ammo/apds", quantity = 2, class = "assault-rifles" },
                { id = "tool/crowbar" },
                { id = "tool/crowbar", quantity = 2 },
                { id = "weapon/katana", with = [{ id = "focus/weapon", rating = 2, bonded = true }] },
            ]"#,
        );
        let sheet = [
            supplies(&rules, &character),
            drugs(&rules, &character)
                .into_iter()
                .map(|d| d.owned)
                .collect(),
        ];
        let told = sheet.map(|all| {
            let told = all
                .iter()
                .map(|own| (own.item.name.clone(), own.amount, own.weapon));
            told.collect::<Vec<_>>()
        });
        assert_eq!(told[0].len(), 1);
        assert!(told[0][0].2.is_some() && told[0][0].1 == 20, "{told:?}");
        assert_eq!(told[1], [("Jazz".into(), 3, None)]);
        let foci = foci(&rules, &character);
        assert_eq!(foci.len(), 1);
        assert_eq!(
            (foci[0].force, foci[0].within.as_deref()),
            (2, Some("Katana"))
        );
        let equipment = toml::Value::try_from(context(&equipment(&rules, &character))).unwrap();
        let groups = equipment["groups"].as_array().unwrap();
        assert_eq!(groups.len(), 1);
        let entries = groups[0]["entries"].as_array().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["amount"].as_integer(), Some(3));
    }

    /// TOML has no lists at its top.
    fn context<T: Serialize>(groups: &T) -> impl Serialize + use<'_, T> {
        BTreeMap::from([("groups", groups)])
    }
}
