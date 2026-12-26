use std::ops::RangeInclusive;

use persona_sr5_core::character::{
    Character, Creation, CreationMethod, DrugPhase, GearPick, Grip, KnowledgeKind, Loaded,
    MENTOR_SPIRIT, MentorSide, PowerPick, Priority, QualityPick, Side, SkillKey,
    WeaponModification, is_way,
};
use persona_sr5_core::edit::{self, gear, qualities};
use persona_sr5_core::names::asked_detail;
use persona_sr5_core::profiles::Profiles;
use persona_sr5_core::rules::{
    Attribute, Gear, GearChoice, LimbPlace, MatrixAttribute, Rules, Weapon,
};
use schemars::JsonSchema;
use serde::Deserialize;

/// An edit that changes more than the value it sets. Ratings are final ratings; ranks take
/// free points while there are any and cost Karma after that.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(
    tag = "edit",
    rename_all = "kebab-case",
    rename_all_fields = "kebab-case",
    deny_unknown_fields
)]
pub enum Edit {
    /// The rule profile to follow, by name; its books and rule options apply where the
    /// character has none of its own. Absent for none.
    SetProfile {
        name: Option<String>,
    },
    /// Keeps the ranks above the metatype's minimums, up to its maximums.
    SetMetatype {
        id: String,
    },
    /// The hand without a penalty on attacks; the `second-` ones with a second pair of arms.
    SetMainHand {
        side: Side,
    },
    /// Sum to Ten and point-buy need the book `book/rf`.
    SetMethod {
        method: CreationMethod,
    },
    /// With the Priority method the column that had the letter takes this one's old letter.
    SetPriority {
        column: Column,
        letter: Priority,
    },
    /// Absent for a mundane character.
    SetMagicType {
        id: Option<String>,
    },
    /// The skill group an aspected magician uses.
    SetAspect {
        id: String,
    },
    SetTradition {
        id: Option<String>,
    },
    /// A skill the magic priority gives at its rating.
    AddFreeSkill {
        id: String,
    },
    SetAttribute {
        attribute: Attribute,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
    },
    /// Not with point-buy, which has no group ratings.
    SetSkillGroup {
        id: String,
        rating: u8,
    },
    /// Rating 0 without a specialization removes the skill.
    SetSkill {
        id: String,
        /// What a "(specific)" skill is for, e.g. the exotic weapon.
        detail: Option<String>,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
        /// Ids; replaces the ones it has.
        specializations: Option<Vec<String>>,
        /// Not listed in the rules; replaces the ones it has.
        custom_specializations: Option<Vec<String>>,
    },
    /// Adds the knowledge or language skill if there is none of the name.
    SetKnowledge {
        name: String,
        new_name: Option<String>,
        /// Needed for a new one that `knowledge-skills` doesn't list.
        kind: Option<KnowledgeKind>,
        rating: Option<u8>,
        /// How many of the ranks points pay for.
        points: Option<u8>,
        /// Languages only; a native language has no rating.
        native: Option<bool>,
        /// Free text; one at creation, none for a native language. A listed one in brackets
        /// stands for a name to fill in: "Texas Rattlers" for "[Team]".
        specializations: Option<Vec<String>>,
    },
    /// Also removes the qualities that name it.
    RemoveKnowledge {
        name: String,
    },
    /// Ways, the mentor spirit and the drake qualities have edits of their own.
    AddQuality {
        pick: Box<QualityPick>,
    },
    RemoveQuality {
        id: String,
    },
    /// An adept's Way (a quality); absent for none.
    SetWay {
        id: Option<String>,
    },
    /// Of the Way that brings one, else of the Mentor Spirit quality, which this adds or
    /// removes.
    SetMentor {
        id: Option<String>,
    },
    /// The mentor advantage a mystic adept chose.
    SetMentorSide {
        side: Option<MentorSide>,
    },
    /// `quality/drake` or the latent drake quality; absent for none.
    SetDrake {
        id: Option<String>,
    },
    SetDrakeType {
        id: String,
    },
    /// Discounted by the Way when only that makes it affordable.
    AddPower {
        pick: PowerPick,
    },
    /// Buys an item, or a part for the item at the place `into`. The rating of a qi focus
    /// follows from its `power`.
    BuyGear {
        pick: Box<GearPick>,
        #[serde(default)]
        into: gear::Place,
    },
    /// Changes the power in a qi focus, and with it the Force.
    SetFocusPower {
        place: gear::Place,
        power: PowerPick,
    },
    /// Parts that share the rating follow; not for a qi focus.
    SetGearRating {
        place: gear::Place,
        rating: u8,
    },
    /// A cyberlimb's Strength and Agility before enhancements, from 3 up to the natural
    /// maximum. One that is on the new `side` trades places with it.
    CustomizeLimb {
        place: gear::Place,
        strength: Option<u8>,
        agility: Option<u8>,
        side: Option<Side>,
    },
    /// What a weapon is held in, or the arm an implanted one is in; usually the main hand, or
    /// both for `two-handed` ones.
    SetWeaponHand {
        place: gear::Place,
        hand: Grip,
    },
    /// Loads a weapon with ammunition of the character, or unloads it without `ammo`. A
    /// weapon with a grenade launcher holds one kind for each.
    LoadWeapon {
        place: gear::Place,
        /// Its place in `gear`.
        ammo: Option<usize>,
    },
    /// Puts it on or takes it off, or switches an implant and what doesn't work beside it;
    /// starts or stops a skillsoft, an autosoft or a program in what runs it.
    SwitchGear {
        place: gear::Place,
        on: bool,
    },
    /// Sets what a dose of the drug does to the character; without `taken` nothing. Afterwards is
    /// for those that do something once they have worn off.
    TakeDrug {
        place: gear::Place,
        taken: Option<DrugPhase>,
    },
    /// Switches the WiFi of an item with `wifi-effects`, `wifi-with`, `skillsofts`, `aim`,
    /// `smartlink` or `wifi-accuracy`; it is on when bought.
    SwitchWifi {
        place: gear::Place,
        on: bool,
    },
    /// Makes the device a slave of the commlink or cyberdeck, whose Firewall it then defends
    /// with, or stops that; see `values.network`. A vehicle is one of the rigger console if there
    /// is one, whose autosofts and programs it uses while it runs none of its own.
    SlaveGear {
        /// Its place in `gear`.
        item: usize,
        on: bool,
    },
    /// Puts one of several rigger consoles to use; until then it is the one with the highest
    /// Device Rating. Slaves and what they share go by it.
    UseConsole {
        /// Its place in `gear`.
        console: usize,
    },
    /// Runs the character's persona on a commlink, cyberdeck or rigger console; without a place
    /// it is on the best one, a deck before a console before a commlink, and a technomancer's is
    /// the living persona. See `values.matrix`.
    RunPersona {
        place: Option<gear::Place>,
    },
    /// Gives one of a cyberdeck's Matrix attributes the value at `step` of its attribute array,
    /// 0 being the highest; the attribute that had it gets the other value.
    ArrangeDeck {
        place: gear::Place,
        attribute: MatrixAttribute,
        step: usize,
    },
    /// Sets the `detail` of an item that has one, e.g. what a fake licence is for, or that of
    /// the character's exotic skill an exotic weapon is used with.
    NameGear {
        place: gear::Place,
        detail: String,
    },
    /// Gives a weapon the Special Modifications the quality of that name allows, in place of
    /// those it has: `damage` takes 2 points, each other one 1; repeated ones add up.
    ModifyWeapon {
        place: gear::Place,
        modifications: Vec<WeaponModification>,
    },
    /// Bonds a focus, for Karma, or gives that up.
    BondFocus {
        place: gear::Place,
        on: bool,
    },
    RemoveGear {
        place: gear::Place,
    },
}

#[derive(Debug, Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Column {
    Metatype,
    Attributes,
    Magic,
    Skills,
    Resources,
}

/// Makes the edits in order, up to the first that can't be made.
pub fn apply(
    rules: &Rules,
    profiles: &Result<Profiles, String>,
    c: &mut Character,
    edits: &[Edit],
) -> Result<(), String> {
    for (i, edit) in edits.iter().enumerate() {
        make(rules, profiles, c, edit).map_err(|e| format!("edit {}: {e}", i + 1))?;
    }
    Ok(())
}

fn known(rules: &Rules, category: &str, id: &str) -> Result<(), String> {
    let text = rules.text("en", category, id);
    text.map(|_| ())
        .ok_or_else(|| format!("no `{id}` in {category}"))
}

fn within(what: &str, value: u8, range: RangeInclusive<u8>) -> Result<(), String> {
    if range.contains(&value) {
        return Ok(());
    }
    let (min, max) = range.into_inner();
    Err(format!("{what} must be from {min} to {max}"))
}

/// The edit functions trust their caller, so ids and ranges are checked here; what is only
/// against the creation rules is left to the report.
fn make(
    rules: &Rules,
    profiles: &Result<Profiles, String>,
    c: &mut Character,
    edit: &Edit,
) -> Result<(), String> {
    match edit {
        Edit::SetProfile { name } => {
            c.rules.profile = match name {
                Some(name) => {
                    let profile = profiles.as_ref()?.get(name);
                    Some(
                        profile
                            .ok_or_else(|| format!("no profile `{name}`"))?
                            .clone(),
                    )
                }
                None => None,
            };
        }
        Edit::SetMetatype { id } => {
            known(rules, "metatypes", id)?;
            edit::set_metatype(rules, c, id.clone());
        }
        Edit::SetMethod { method } => edit::set_method(rules, c, *method),
        Edit::SetPriority { column, letter } => {
            if matches!(c.creation, Creation::PointBuy { .. }) {
                return Err("point-buy has no priorities".into());
            }
            let field = edit::PRIORITY_FIELDS[*column as usize];
            edit::set_priority(rules, c, field, *letter);
        }
        Edit::SetMagicType { id } => {
            if let Some(id) = id {
                known(rules, "magic-types", id)?;
            }
            edit::set_magic_type(rules, c, id.clone());
        }
        Edit::SetAspect { id } => {
            let kind = c.magic.as_ref().map(|m| &m.kind);
            let kind = rules.magic_types.iter().find(|t| Some(&t.id) == kind);
            if !kind.is_some_and(|t| t.aspects.contains(id)) {
                return Err(format!("the magic type has no aspect `{id}`"));
            }
            edit::set_aspect(rules, c, id.clone());
        }
        Edit::SetTradition { id } => {
            if let Some(id) = id {
                known(rules, "traditions", id)?;
            }
            has_magic(c)?;
            edit::set_tradition(rules, c, id.clone());
        }
        Edit::AddFreeSkill { id } => add_free_skill(rules, c, id)?,
        Edit::SetAttribute {
            attribute,
            rating,
            points,
        } => {
            let start = edit::attribute_start(rules, c, *attribute)
                .ok_or_else(|| format!("the character has no {attribute:?}"))?;
            if let Some(rating) = *rating {
                let range = edit::attribute_range(rules, c, *attribute, start);
                within("the rating", rating, range)?;
                edit::rate_attribute(rules, c, *attribute, start, rating);
            }
            if let Some(points) = *points {
                let bought = c.attributes.get(attribute).copied().unwrap_or(start);
                within("points", points, 0..=bought.saturating_sub(start))?;
                edit::set_attribute_points(rules, c, *attribute, points);
            }
        }
        Edit::SetSkillGroup { id, rating } => {
            known(rules, "skill-groups", id)?;
            if matches!(c.creation, Creation::PointBuy { .. }) {
                return Err("point-buy has no group ratings: set the skills".into());
            }
            let range = c.free_group_rating(rules, id)..=rules.creation.active_skill_max;
            within("the rating", *rating, range)?;
            edit::rate_group(rules, c, id, *rating);
        }
        Edit::SetSkill { .. } => set_skill(rules, c, edit)?,
        Edit::SetKnowledge { .. } => set_knowledge(rules, c, edit)?,
        Edit::RemoveKnowledge { name } => {
            let i = c.knowledge.iter().position(|k| k.name == *name);
            let i = i.ok_or_else(|| format!("no knowledge skill `{name}`"))?;
            edit::remove_knowledge(c, i);
        }
        Edit::AddQuality { pick } => add_quality(rules, c, pick)?,
        Edit::RemoveQuality { id } => {
            let mut places = c.qualities.iter().enumerate().filter(|(_, q)| q.id == *id);
            let place = places.next().map(|(i, _)| i);
            let place = place.ok_or_else(|| format!("the character has no quality `{id}`"))?;
            if places.next().is_some() {
                return Err(format!(
                    "quality `{id}` is there more than once: use replace_character"
                ));
            }
            qualities::remove(rules, c, place);
        }
        Edit::SetWay { id } => {
            let way = |id: &String| {
                rules
                    .qualities
                    .iter()
                    .any(|q| q.id == *id && q.way.is_some())
            };
            if let Some(id) = id.as_ref().filter(|id| !way(id)) {
                return Err(format!("quality `{id}` is no Way"));
            }
            edit::set_way(rules, c, id.as_deref());
        }
        Edit::SetMentor { id } => {
            if let Some(id) = id {
                known(rules, "mentor-spirits", id)?;
            }
            let quality = mentor_quality(rules, c).unwrap_or(MENTOR_SPIRIT.into());
            edit::set_mentor(rules, c, &quality, id.clone());
        }
        Edit::SetMentorSide { side } => {
            let quality = mentor_quality(rules, c).ok_or("the character has no mentor")?;
            edit::set_mentor_side(rules, c, &quality, *side);
        }
        Edit::SetDrake { id } => {
            if let Some(id) = id.as_ref().filter(|id| !edit::is_dracomorphosis(rules, id)) {
                return Err(format!("quality `{id}` makes no drake"));
            }
            edit::set_dracomorphosis(rules, c, id.as_deref());
        }
        Edit::SetDrakeType { id } => {
            known(rules, "drake-types", id)?;
            let (pick, _) = c.drake(rules).ok_or("the character is no drake")?;
            let quality = pick.id.clone();
            edit::set_drake_type(rules, c, &quality, id);
        }
        Edit::AddPower { pick } => {
            has_magic(c)?;
            let power = pick.power(rules);
            let power = power.ok_or_else(|| format!("no `{}` in adept-powers", pick.id))?;
            let per_level = power.per_level.is_some();
            let listed = c.magic.iter().flat_map(|m| &m.powers).count();
            edit::add_power(rules, c, pick.clone(), per_level);
            if c.magic.iter().flat_map(|m| &m.powers).count() == listed {
                return Err(format!("power `{}` is listed already", pick.id));
            }
        }
        Edit::BuyGear { pick, into } => buy_gear(rules, c, pick, into)?,
        Edit::SetFocusPower { place, power } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(holds_power) {
                return Err("the item holds no power".into());
            }
            known(rules, "adept-powers", &power.id)?;
            gear::edit_at(c, place, |p| gear::set_power(rules, p, power.clone()));
        }
        Edit::SetGearRating { place, rating } => {
            let pick = gear_at(c, place)?;
            if pick.factory {
                return Err("its rating is the one it is sold with".into());
            }
            let gear = pick.gear(rules);
            if gear.is_some_and(holds_power) {
                return Err("its Force follows from its power, use set-focus-power".into());
            }
            let [min, max] = gear
                .and_then(|g| g.ratings)
                .ok_or("the item has no rating")?;
            within("the rating", *rating, min..=max)?;
            gear::edit_at(c, place, |p| gear::set_rating(rules, p, *rating));
        }
        Edit::CustomizeLimb {
            place,
            strength,
            agility,
            side,
        } => {
            let gear = gear_at(c, place)?.gear(rules);
            let limb = gear.and_then(|g| g.limb);
            let limb = limb.ok_or("the item is no cyberlimb")?;
            if let Some(side) = *side {
                if !limb.place.is_sided() {
                    return Err("only arms and legs have a side".into());
                }
                if !c.sides(rules, limb.place).contains(&side) {
                    let place = limb.place.name();
                    return Err(format!("the character has no {} {place}", side.name()));
                }
                gear::set_side(rules, c, place[0], side);
            }
            for (attribute, value) in [
                (Attribute::Strength, strength),
                (Attribute::Agility, agility),
            ] {
                if let Some(value) = *value {
                    let range = gear::limb_range(rules, c, attribute);
                    within(&format!("{attribute:?}"), value, range)?;
                    gear::edit_at(c, place, |p| gear::customize_limb(p, attribute, value));
                }
            }
        }
        Edit::SetMainHand { side } => {
            if !c.sides(rules, LimbPlace::Arm).contains(side) {
                return Err(format!("the character has no {} arm", side.name()));
            }
            edit::set_main_hand(rules, c, *side);
        }
        Edit::SetWeaponHand { place, hand } => {
            let gear = gear_at(c, place)?.gear(rules);
            let host = gear::pick_at(&c.gear, &place[..place.len() - 1]);
            let host = host.and_then(|p| p.gear(rules));
            if !gear.is_some_and(|g| c.grips(rules, g, host).contains(hand)) {
                return Err("the item can't be held like that".into());
            }
            gear::set_hand(rules, c, place, *hand);
        }
        Edit::LoadWeapon { place, ammo } => {
            let gear = gear_at(c, place)?.gear(rules);
            let ways = gear.map_or(&[][..], |g| &g.weapons);
            let ammo = ammo.map(|i| gear_at(c, &vec![i])).transpose()?;
            let ammo = ammo.map(|a| Loaded::with(rules, a));
            let fits = |w: &Weapon| match &ammo {
                Some(ammo) => ammo.fits(rules, w),
                None => w.fires.is_some(),
            };
            let ways: Vec<_> = (0..ways.len()).filter(|i| fits(&ways[*i])).collect();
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
        Edit::NameGear { place, detail } => {
            let pick = gear_at(c, place)?;
            let exotic = pick.gear(rules).and_then(|g| g.exotic_skill(rules));
            if let Some(skill) = exotic {
                if !c
                    .skill_details(rules, skill)
                    .contains(&Some(detail.clone()))
                {
                    return Err(format!("the character has no `{}` for that", skill.id));
                }
            } else if !pick.names_detail(rules) {
                return Err("the item takes no detail".into());
            }
            if detail.trim().is_empty() {
                return Err("the detail is empty".into());
            }
            gear::edit_at(c, place, |p| p.detail = Some(detail.clone()));
        }
        Edit::ModifyWeapon {
            place,
            modifications,
        } => {
            gear_at(c, place)?;
            let stopped = gear::modifications_stopped_by(rules, c, place, modifications);
            if let Some(why) = stopped.filter(|_| !modifications.is_empty()) {
                return Err(why);
            }
            gear::set_modifications(c, place, modifications.clone());
        }
        Edit::BondFocus { place, on } => {
            let gear = gear_at(c, place)?.gear(rules);
            if !gear.is_some_and(Gear::is_focus) {
                return Err("the item is no focus".into());
            }
            gear::edit_at(c, place, |p| p.bonded = *on);
        }
        Edit::RemoveGear { place } => {
            if gear_at(c, place)?.factory {
                return Err("it is sold with what it is in, or comes with a quality".into());
            }
            gear::remove(c, place);
        }
    }
    Ok(())
}

fn has_magic(c: &Character) -> Result<(), String> {
    c.magic
        .as_ref()
        .map(|_| ())
        .ok_or("the character has no magic type".into())
}

fn add_free_skill(rules: &Rules, c: &mut Character, id: &str) -> Result<(), String> {
    known(rules, "skills", id)?;
    if !c.free_skill_allowed(rules, id) {
        return Err(format!("`{id}` can't be a free skill, or not one more"));
    }
    let choice = c.magic_option(rules).and_then(|o| o.free_skills.as_ref());
    let free = choice.map_or(0, |choice| choice.rating);
    let rating = free.max(c.skill_rating(rules, id, None));
    edit::add_free_skill(c, id.to_owned(), rating, free);
    Ok(())
}

fn set_skill(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetSkill {
        id,
        detail,
        rating,
        points,
        specializations,
        custom_specializations,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    let skill = rules.skills.iter().find(|s| s.id == *id);
    let skill = skill.ok_or_else(|| format!("no `{id}` in skills"))?;
    let detail = detail.as_deref();
    match (skill.specific, detail) {
        (true, None) => return Err(format!("skill `{id}` needs a detail")),
        (false, Some(_)) => return Err(format!("skill `{id}` takes no detail")),
        _ => {}
    }
    let floor = edit::skill_floor(rules, c, skill);
    if let Some(rating) = *rating {
        let max = c.skill_max(rules, SkillKey::Active(id, detail)).max(floor);
        within("the rating", rating, floor..=max)?;
    }
    edit::edit_skill(rules, c, id, detail, floor, |p| {
        p.rating = rating.unwrap_or(p.rating);
        if let Some(ids) = specializations {
            p.specializations.clone_from(ids);
        }
        if let Some(names) = custom_specializations {
            p.custom_specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        let ranks = c.skill_rating(rules, id, detail).saturating_sub(floor);
        within("points", points, 0..=ranks)?;
        edit::edit_skill(rules, c, id, detail, floor, |p| p.points = points);
    }
    Ok(())
}

fn set_knowledge(rules: &Rules, c: &mut Character, edit: &Edit) -> Result<(), String> {
    let Edit::SetKnowledge {
        name,
        new_name,
        kind,
        rating,
        points,
        native,
        specializations,
    } = edit
    else {
        unreachable!("only called for its own edit")
    };
    let i = match c.knowledge.iter().position(|k| k.name == *name) {
        Some(i) => i,
        None => {
            let listed = || rules.knowledge_named(name).map(|k| k.kind);
            let kind = kind.or_else(listed);
            let kind = kind.ok_or("a new knowledge skill needs a kind")?;
            edit::add_named_knowledge(rules, c, name.clone(), kind);
            c.knowledge.len() - 1
        }
    };
    let mut names = specializations.iter().flatten();
    if let Some(open) = names.find(|name| asked_detail(name).is_some()) {
        return Err(format!("{open} stands for a name: give that instead"));
    }
    if let Some(rating) = *rating {
        within(
            "the rating",
            rating,
            1..=c.skill_max(rules, SkillKey::Knowledge(name)),
        )?;
    }
    edit::edit_knowledge(rules, c, i, |k| {
        k.kind = kind.unwrap_or(k.kind);
        k.native = native.unwrap_or(k.native);
        k.rating = rating.or(k.rating);
        if let Some(names) = specializations {
            k.specializations.clone_from(names);
        }
    });
    // After the ranks, which take points by themselves.
    if let Some(points) = *points {
        within("points", points, 0..=c.knowledge[i].rating.unwrap_or(0))?;
        edit::edit_knowledge(rules, c, i, |k| k.points = points);
    }
    if let Some(new_name) = new_name {
        edit::rename_knowledge(c, i, new_name.clone());
    }
    Ok(())
}

/// The quality that has the mentor.
fn mentor_quality(rules: &Rules, c: &Character) -> Option<String> {
    let mut picks = c.qualities.iter();
    let pick = picks.find(|q| edit::mentor_kind(rules, q).is_some());
    pick.map(|q| q.id.clone())
}

fn add_quality(rules: &Rules, c: &mut Character, pick: &QualityPick) -> Result<(), String> {
    let id = &pick.id;
    let quality = rules.qualities.iter().find(|q| q.id == *id);
    let quality = quality.ok_or_else(|| format!("no `{id}` in qualities"))?;
    let own_edit = if is_way(rules, pick) {
        Some("set-way")
    } else if quality.mentor.is_some() {
        Some("set-mentor")
    } else if edit::is_dracomorphosis(rules, id) {
        Some("set-drake")
    } else {
        None
    };
    if let Some(edit) = own_edit {
        return Err(format!("use {edit} for quality `{id}`"));
    }
    if qualities::clashes(c, None, pick, quality.repeatable) {
        return Err(format!("quality `{id}` is listed already"));
    }
    qualities::add(rules, c, pick.clone(), quality.repeatable);
    Ok(())
}

fn gear_at<'a>(c: &'a Character, place: &gear::Place) -> Result<&'a GearPick, String> {
    gear::pick_at(&c.gear, place).ok_or_else(|| format!("no gear at {place:?}"))
}

fn buy_gear(
    rules: &Rules,
    c: &mut Character,
    pick: &GearPick,
    into: &gear::Place,
) -> Result<(), String> {
    let gear = pick.gear(rules);
    let gear = gear.ok_or_else(|| format!("no `{}` in gear", pick.id))?;
    if pick.side.is_none() && gear.limb.is_some_and(|l| l.place.is_sided()) {
        return Err(format!("gear `{}` needs a side", pick.id));
    }
    if pick.class.is_none() && !gear.classes.is_empty() {
        return Err(format!("gear `{}` needs a class", pick.id));
    }
    let host = gear::pick_at(&c.gear, into).and_then(|p| p.gear(rules));
    let missing = match gear.choice {
        _ if pick.model.is_none() && gear::asks_model(gear, host) => Some("a `model`"),
        Some(GearChoice::SpellCategory) if pick.spells.is_none() => Some("`spells`"),
        Some(GearChoice::Spirit) if pick.spirit.is_none() => Some("a `spirit`"),
        Some(GearChoice::Power) if pick.power.is_none() => Some("a `power`"),
        _ => None,
    };
    if let Some(missing) = missing {
        return Err(format!("gear `{}` needs {missing}", pick.id));
    }
    let mut pick = pick.clone();
    if let Some(host) = gear::pick_at(&c.gear, into)
        && pick.model.is_none()
    {
        pick.model = gear::new_part(rules, gear, host).model;
    }
    if let Some(model) = &pick.model {
        let model = rules.gear.iter().find(|g| g.id == *model);
        if !model.is_some_and(|m| gear.allows_model(m)) {
            return Err(format!("gear `{}` is not made for that `model`", pick.id));
        }
    }
    if let Some(power) = pick.power.clone().filter(|_| holds_power(gear)) {
        known(rules, "adept-powers", &power.id)?;
        gear::set_power(rules, &mut pick, power);
    }
    let misfit = if into.is_empty() {
        gear::barred(rules, c, &pick)
    } else {
        gear_at(c, into)?;
        gear::misfit(rules, c, into, gear, pick.rating)
    };
    if let Some(misfit) = misfit {
        return Err(format!("gear `{}`: {misfit}", pick.id));
    }
    gear::buy(rules, c, into, pick);
    Ok(())
}

fn holds_power(gear: &Gear) -> bool {
    gear.choice == Some(GearChoice::Power)
}
