use crate::tr;

use super::{
    Addiction, Amount, Attribute, AttributeKind, AttributeRef, Autosoft, Drug, Effect, LimitRef,
    PoolTarget, QualityId, Rules, Skill, SkillCategory, SkillId, SkillRef, SpellCategory, Stat,
    Test, Toxin, Vector, Vehicle, WeaponMount, WeaponSize, chooses_skill, chooses_spirit,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Something bought with nuyen, Core p.416-475, GRW p.418-474.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Gear {
    pub id: String,
    pub category: GearCategory,
    /// Lowest and highest Rating; absent = the item has none.
    pub ratings: Option<[u8; 2]>,
    /// Nuyen for `pack` of them.
    pub cost: Formula,
    /// Costs as much as what it goes into, on top of `cost`.
    #[serde(default)]
    pub host_priced: bool,
    /// The buyer pays anything from `cost` to this.
    pub max_cost: Option<u32>,
    /// Absent = freely sold.
    #[serde(default)]
    pub avail: Formula,
    /// Absent = legal.
    pub legality: Option<Legality>,
    /// Its availability adds to that of the item it goes into.
    #[serde(default)]
    pub adds_avail: bool,
    pub device_rating: Option<u8>,
    /// The Rating is the Device Rating.
    #[serde(default)]
    pub rated_device: bool,
    /// Of a cyberdeck: the values of its Matrix attributes, highest first; which is which is up
    /// to the user.
    pub attribute_array: Option<[u8; 4]>,
    /// Absent = the Device Rating (Core p.234, GRW p.231).
    pub data_processing: Option<u8>,
    /// Absent = the Device Rating.
    pub firewall: Option<u8>,
    /// Its Rating is always that of what it goes into.
    #[serde(default)]
    pub host_rated: bool,
    #[serde(default = "one")]
    pub pack: u8,
    /// Gone once used, as ammunition is.
    #[serde(default)]
    pub used_up: bool,
    pub choice: Option<GearChoice>,
    /// Usual details to choose from, any other is allowed too; named in the texts.
    #[serde(default)]
    pub suggestions: Vec<String>,
    /// Bought as part of such an item; absent = only on its own.
    pub fits: Option<Fits>,
    /// Of a weapon, those it has; of an accessory, those it can go on, using up one.
    #[serde(default)]
    pub mounts: Vec<Mount>,
    /// Of a substance: how it is taken or used on others.
    #[serde(default)]
    pub vectors: Vec<Vector>,
    /// Each one holds a dose of a substance with any of these vectors, sold separately.
    #[serde(default)]
    pub doses: Vec<Vector>,
    /// The availability of the substance in it adds to its own.
    #[serde(default)]
    pub dose_avail: bool,
    pub toxin: Option<Toxin>,
    pub drug: Option<Drug>,
    pub addiction: Option<Addiction>,
    /// What it is as a vehicle or drone.
    pub vehicle: Option<Vehicle>,
    /// Of a modification: the mount it adds to a vehicle.
    pub weapon_mount: Option<WeaponMount>,
    /// The test of a vehicle it is for.
    pub autosoft: Option<Autosoft>,
    /// The Rating of the Targeting autosoft it is sold with.
    pub targeting: Option<u8>,
    /// Of a firearm: what decides which weapon mounts of vehicles take it.
    pub size: Option<WeaponSize>,
    /// How well it can be hidden, added to the dice of those who look for it. Absent = not
    /// printed.
    pub concealability: Option<i8>,
    /// The same folded up or in its short version, where that differs.
    pub concealability_compact: Option<i8>,
    /// How it attacks, one entry for each way to use it.
    #[serde(default)]
    pub weapons: Vec<Weapon>,
    /// A weapon held in both hands; absent = in one.
    pub two_handed: Option<TwoHanded>,
    /// How it aims the weapon it is on or built into; only the best counts.
    pub aim: Option<Aim>,
    /// Of a smartlink: dice on attacks with a smartgun, with the WiFi of both on.
    #[serde(default)]
    pub smartlink: u8,
    /// Of a weapon: added to its Accuracy with its WiFi on.
    #[serde(default)]
    pub wifi_accuracy: u8,
    /// Of an accessory: the Recoil Compensation it gives in use.
    #[serde(default)]
    pub recoil: Formula,
    /// Of ammunition: what it does to the weapon's damage.
    pub load: Option<Load>,
    /// Weapons of only one of these classes use it; a purchase names the class.
    #[serde(default)]
    pub classes: Vec<GearCategory>,
    /// Bought on its own too, besides what it `fits`.
    #[serde(default)]
    pub sold_alone: bool,
    /// The part its host has to have as well.
    pub needs: Option<String>,
    /// The kinds of parts it takes.
    #[serde(default)]
    pub takes: Vec<PartKind>,
    /// The highest Rating of a sensor in it, Core p.446, GRW p.450.
    pub sensor_max: Option<u8>,
    /// Room for parts; absent = parts need none.
    pub capacity: Option<Formula>,
    /// Capacity it uses in its host.
    #[serde(default)]
    pub slots: Formula,
    /// Armor Rating; only the highest one worn counts.
    pub armor: Option<u8>,
    /// Adds to the armor worn, printed with a `+`.
    pub armor_bonus: Option<u8>,
    /// Put on and taken off, for what its parts do; armor and items with effects are anyway.
    #[serde(default)]
    pub worn: bool,
    /// While worn or in use; `per-level` goes by the Rating.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// Like `effects`, only with its WiFi on.
    #[serde(default)]
    pub wifi_effects: Vec<Effect>,
    /// What else it only does with its WiFi on: ids of gear features.
    #[serde(default)]
    pub wifi_features: Vec<String>,
    /// Of an implant, as Standard and in hundredths of a point; not paid for as a part,
    /// which uses its `slots` instead, unless its host has no Capacity.
    pub essence: Option<Formula>,
    /// What a cyberlimb replaces.
    pub limb: Option<Limb>,
    /// The attribute of its limb that the Rating adds to.
    pub enhances: Option<Attribute>,
    /// Works only with one of the same Rating in the other leg.
    #[serde(default)]
    pub both_legs: bool,
    /// Of a focus: the Karma to bond it, times its Force (Core p.318, GRW p.318).
    pub bonding: Option<u8>,
    /// What it does for skillsofts.
    pub skillsofts: Option<SoftImplant>,
    /// The one part of the kind it has to have.
    pub around: Option<PartKind>,
    /// Granted qualities lost while it is in, e.g. natural vision.
    #[serde(default)]
    pub replaces: Vec<QualityId>,
    /// Implants that can't be in the same body.
    #[serde(default)]
    pub excludes: Vec<String>,
    /// Implants that don't work while it does; each of them lists it too.
    #[serde(default)]
    pub conflicts: Vec<String>,
    /// Raises Reaction or Initiative only as long as no adept power does (GRW p.460, p.466).
    #[serde(default)]
    pub sole_boost: bool,
    /// The implant it works together with only while the WiFi of both is on, then raising an
    /// attribute by more than the usual maximum too; that one lists it as well.
    pub wifi_with: Option<String>,
    /// An implant switched on only for a while, so it is bought switched off.
    #[serde(default)]
    pub on_demand: bool,
    /// Connects the brain to devices, for VR.
    #[serde(default)]
    pub neural_interface: bool,
    /// Built in: covered by its cost and availability, so never picked with it.
    #[serde(default)]
    pub includes: Vec<String>,
    /// Built in, but no item by itself: ids of gear features.
    #[serde(default)]
    pub features: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TwoHanded {
    Always,
    /// Unless the player says otherwise.
    Usually,
}

/// Something gear has built in; its wording is in the texts.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct GearFeature {
    pub id: String,
    /// The item that is the same thing.
    pub same_as: Option<String>,
}

fn one() -> u8 {
    1
}

impl Gear {
    /// The exotic skill it is used with as a weapon.
    pub fn exotic_skill<'a>(&self, rules: &'a Rules) -> Option<&'a Skill> {
        self.weapons.iter().find_map(|w| w.exotic_skill(rules))
    }

    /// Nuyen for one pack at `rating`.
    pub fn cost_at(&self, rating: Option<u8>) -> u32 {
        self.cost.at(self.step(rating), rating)
    }

    pub fn recoil_at(&self, rating: Option<u8>) -> u32 {
        self.recoil.at(self.step(rating), rating)
    }

    pub(crate) fn avail_at(&self, rating: Option<u8>) -> u32 {
        self.avail.at(self.step(rating), rating)
    }

    /// Capacity it uses in its host.
    pub fn slots_at(&self, rating: Option<u8>) -> u32 {
        self.slots.at(self.step(rating), rating)
    }

    /// Room for parts; `None` when they need none.
    pub fn capacity_at(&self, rating: Option<u8>) -> Option<u32> {
        let capacity = self.capacity.as_ref()?;
        Some(capacity.at(self.step(rating), rating))
    }

    /// Essence as Standard, in hundredths of a point.
    pub(crate) fn essence_at(&self, rating: Option<u8>) -> u32 {
        let essence = self.essence.as_ref();
        essence.map_or(0, |e| e.at(self.step(rating), rating))
    }

    /// Whether it is cyberware or bioware, which has a grade and is never taken off.
    pub fn is_implant(&self) -> bool {
        self.is_bioware()
            || matches!(
                self.category,
                GearCategory::Headware
                    | GearCategory::Eyeware
                    | GearCategory::Earware
                    | GearCategory::Bodyware
                    | GearCategory::Cyberlimbs
                    | GearCategory::ImplantWeapons
            )
    }

    pub(crate) fn is_bioware(&self) -> bool {
        matches!(
            self.category,
            GearCategory::Bioware | GearCategory::CulturedBioware
        )
    }

    /// Whether a second one in the same body or limb, for the same skill if it has one, does
    /// nothing: what always helps would otherwise add up.
    pub fn goes_in_once(&self) -> bool {
        let always = |e: &Effect| match e {
            Effect::Dice { when, .. }
            | Effect::Limit { when, .. }
            | Effect::Threshold { when, .. } => when.is_none(),
            _ => true,
        };
        self.is_organ()
            || self.is_focus()
            || self.is_program()
            || matches!(
                self.fits,
                Some(Fits::Kind(
                    PartKind::RiggerInterface | PartKind::ManualOperation
                ))
            )
            || self.enhances.is_some()
            || self.both_legs
            || self.skillsofts == Some(SoftImplant::Wires)
            || self.category == GearCategory::ImplantWeapons && !self.sold_alone()
            || self.is_implant() && self.effects.iter().any(always)
    }

    /// Whether it is a dose of something that goes into a body.
    pub fn is_substance(&self) -> bool {
        !self.vectors.is_empty()
    }

    /// Does something only while it is bonded and active.
    pub fn is_focus(&self) -> bool {
        self.bonding.is_some()
    }

    pub fn is_skillsoft(&self) -> bool {
        self.category == GearCategory::Skillsofts
    }

    /// Whether it is a cyberprogram (Core p.243, GRW p.241).
    pub fn is_program(&self) -> bool {
        self.category == GearCategory::Programs
    }

    /// Whether it does something only while it runs on what it is in.
    pub fn runs_in_host(&self) -> bool {
        self.is_program() || self.autosoft.is_some()
    }

    /// How many programs run on it at once, autosofts too, without what those add; `None` for
    /// what runs none. With a Pilot it is half the Device Rating, rounded up (Core p.243, p.269,
    /// GRW p.241, p.267).
    pub(crate) fn programs_max(&self) -> Option<u8> {
        let runs = self.has_pilot() || self.takes.contains(&PartKind::RiggerProgram);
        let device = self.device_rating_at(None).filter(|_| runs)?;
        Some(if self.has_pilot() {
            device.div_ceil(2)
        } else {
            device
        })
    }

    /// How many more programs run beside it.
    pub(crate) fn extra_program_slots(&self) -> u32 {
        let extra = self.effects.iter().map(|e| match e {
            Effect::Modify {
                stat: Stat::ProgramSlots,
                by: Amount::Flat(by),
            } => by.unsigned_abs(),
            _ => 0,
        });
        extra.sum()
    }

    /// Whether a purchase names the model of vehicle or weapon it is made for.
    pub(crate) fn names_model(&self) -> bool {
        matches!(
            self.choice,
            Some(GearChoice::Vehicle | GearChoice::MountedWeapon)
        )
    }

    /// Whether it is an autosoft that a vehicle runs only for its own model.
    pub fn names_own_vehicle(&self) -> bool {
        self.choice == Some(GearChoice::Vehicle)
    }

    /// Whether it can be for such an item.
    pub fn allows_model(&self, model: &Gear) -> bool {
        match self.choice {
            Some(GearChoice::Vehicle) => model.vehicle.is_some(),
            // Also a vehicle that is armed by itself.
            Some(GearChoice::MountedWeapon) => {
                model.size.is_some() || model.vehicle.is_some() && !model.weapons.is_empty()
            }
            _ => false,
        }
    }

    /// Whether a user connects to the Matrix with it: a commlink, cyberdeck or rigger console.
    pub fn runs_persona(&self) -> bool {
        let link = self.category == GearCategory::Commlinks && self.device_rating.is_some();
        link || self.attribute_array.is_some() || self.is_console()
    }

    pub fn is_console(&self) -> bool {
        self.category == GearCategory::RiggerConsoles
    }

    /// Whether it can act by itself: a vehicle or a firing platform.
    pub fn has_pilot(&self) -> bool {
        self.takes.contains(&PartKind::Autosoft) && !self.is_console()
    }

    /// Whether a purchase names a skill.
    pub fn names_skill(&self) -> bool {
        matches!(
            self.choice,
            Some(GearChoice::Skill | GearChoice::PhysicalSkill | GearChoice::MundaneSkill)
        )
    }

    /// Whether it can be for the skill.
    pub fn allows_skill(&self, skill: &Skill) -> bool {
        match self.choice {
            Some(GearChoice::PhysicalSkill) => {
                let physical = AttributeKind::Physical.attributes();
                physical.contains(&skill.attribute)
            }
            Some(GearChoice::MundaneSkill) => !matches!(
                skill.category,
                SkillCategory::Magical | SkillCategory::Resonance
            ),
            _ => true,
        }
    }

    /// Whether it replaces the natural eyes or ears, so that what modifies them goes into it.
    pub fn is_organ(&self) -> bool {
        matches!(self.category, GearCategory::Eyeware | GearCategory::Earware)
            && self.capacity.is_some()
    }

    pub(crate) fn device_rating_at(&self, rating: Option<u8>) -> Option<u8> {
        if self.rated_device {
            rating
        } else {
            let pilot = self.vehicle.as_ref().map(|v| v.pilot);
            self.device_rating.or(pilot)
        }
    }

    /// The place of `rating` in a list with one value per rating.
    fn step(&self, rating: Option<u8>) -> usize {
        let lowest = self.ratings.map_or(0, |[min, _]| min);
        usize::from(rating.unwrap_or(0).saturating_sub(lowest))
    }

    pub fn sold_alone(&self) -> bool {
        self.fits.is_none() || self.sold_alone
    }

    /// Whether it costs nuyen every month, like symbiotes.
    pub(crate) fn needs_upkeep(&self) -> bool {
        self.effects
            .iter()
            .any(|e| matches!(e, Effect::Modify { stat, .. } if *stat == Stat::Upkeep))
    }

    /// Whether it is put on and taken off by itself, not with its host, or an implant
    /// that can be switched off, a soft that can be stopped or a focus.
    pub fn has_switch(&self) -> bool {
        if self.is_skillsoft() || self.is_focus() || self.runs_in_host() {
            return true;
        }
        if self.is_implant() {
            return self.on_demand || !self.conflicts.is_empty();
        }
        let by_itself = self.worn || self.armor.is_some() || !self.effects.is_empty();
        self.armor_bonus.is_some() || self.fits.is_none() && by_itself
    }

    /// Whether its WiFi can be switched off: it changes a number or what works beside it.
    pub fn has_wifi_switch(&self) -> bool {
        !self.wifi_effects.is_empty()
            || self.wifi_with.is_some()
            || self.skillsofts.is_some()
            || self.aim.is_some()
            || self.smartlink > 0
            || self.wifi_accuracy > 0
    }

    pub fn goes_into(&self, other: &Gear) -> bool {
        let on = self.goes_on();
        if !on.is_empty() && !on.iter().any(|m| other.mounts.contains(m)) {
            return false;
        }
        match &self.fits {
            None => {
                let mount = other.weapon_mount.zip(self.size);
                mount.is_some_and(|(mount, size)| mount.holds(size))
                    || self.vectors.iter().any(|v| other.doses.contains(v))
            }
            Some(Fits::Item(id)) => *id == other.id,
            Some(Fits::Kind(kind)) => {
                other.takes.contains(kind) || other.around.as_ref() == Some(kind)
            }
            // Parts share the category of what they go into.
            Some(Fits::Category(category)) => *category == other.category && other.sold_alone(),
        }
    }

    /// The mounts of a weapon that an accessory can go on.
    pub(crate) fn goes_on(&self) -> &[Mount] {
        match self.weapons.is_empty() {
            true => &self.mounts,
            false => &[],
        }
    }

    /// Whether the item is built in, so a second one doesn't go in (ruling, user 2026-12-24).
    pub fn has_built_in(&self, rules: &Rules, id: &str) -> bool {
        let same = |feature: &String| rules.item_of_feature(feature) == Some(id);
        self.includes.iter().any(|i| i == id) || self.features.iter().any(same)
    }

    /// Whether a weapon takes several of it to reload.
    pub fn is_reload(&self) -> bool {
        matches!(
            self.fits,
            Some(Fits::Kind(PartKind::Clip | PartKind::SpeedLoader))
        )
    }

    pub fn is_sensor(&self) -> bool {
        self.fits == Some(Fits::Kind(PartKind::Sensor))
    }

    /// Whether the part's Rating is not too high for it.
    pub fn takes_rating(&self, part: &Gear, rating: Option<u8>) -> bool {
        !part.is_sensor() || rating <= self.sensor_max
    }

    /// What is wrong with the entry by itself.
    pub(super) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let kind = self.category.kind();
        if self.id.split_once('/').is_none_or(|(k, _)| k != kind) {
            problems.push(format!("its id needs to start with `{kind}/`"));
        }
        if self.ratings.is_some_and(|[min, max]| min == 0 || min > max) {
            problems.push("`ratings` go up from at least 1".to_owned());
        }
        let formulas = [
            ("cost", Some(&self.cost)),
            ("avail", Some(&self.avail)),
            ("capacity", self.capacity.as_ref()),
            ("slots", Some(&self.slots)),
            ("recoil", Some(&self.recoil)),
            ("essence", self.essence.as_ref()),
        ];
        for (key, formula) in formulas {
            let Some(formula) = formula else { continue };
            match (formula, self.ratings) {
                (Formula::Flat(_), _) | (Formula::PerRating { .. }, Some(_)) => {}
                (Formula::List(values), Some([min, max]))
                    if values.len() == usize::from(max.saturating_sub(min)) + 1 => {}
                (Formula::List(_), Some(_)) => {
                    problems.push(format!("`{key}` needs one value per rating"));
                }
                (_, None) => problems.push(format!("`{key}` by rating needs `ratings`")),
            }
        }
        if self.rated_device && (self.ratings.is_none() || self.device_rating.is_some()) {
            problems.push("`rated-device` needs `ratings` and no `device-rating`".to_owned());
        }
        if self.attribute_array.is_some() != (self.category == GearCategory::Cyberdecks)
            || self
                .attribute_array
                .is_some_and(|a| !a.is_sorted_by(|a, b| a >= b))
        {
            problems.push("cyberdecks have an `attribute-array`, highest first".to_owned());
        }
        let fixed = self.data_processing.or(self.firewall).is_some();
        if fixed && (self.device_rating.is_none() || self.attribute_array.is_some()) {
            let problem = "`data-processing` and `firewall` are for devices without an array";
            problems.push(problem.to_owned());
        }
        if self.host_rated && (self.ratings.is_none() || self.fits.is_none()) {
            problems.push("`host-rated` needs `ratings` and `fits`".to_owned());
        }
        if self.sensor_max.is_some() != self.takes.contains(&PartKind::Sensor) {
            problems.push("`sensor-max` goes with taking a `sensor`".to_owned());
        }
        if self.toxin.is_some() != (self.category == GearCategory::Toxins) {
            problems.push("`toxin` goes with the category".to_owned());
        }
        if self.drug.is_some() != (self.category == GearCategory::Drugs) {
            problems.push("`drug` goes with the category".to_owned());
        }
        let dose = self.toxin.is_some() || self.drug.is_some();
        if self.is_substance() != dose || dose && self.fits.is_some() {
            problems.push("`vectors` go with a `toxin` or `drug`, which is no part".to_owned());
        }
        let drug = matches!(self.category, GearCategory::Drugs | GearCategory::Btls);
        let known = |a: Addiction| a.rating.is_some() && (a.kind.is_some() || !drug);
        if !self.addiction.map_or(!drug, known) {
            let problem = "drugs and BTLs need an `addiction` with a `kind`, any needs a `rating`";
            problems.push(problem.to_owned());
        }
        if self.dose_avail && self.doses.is_empty() {
            problems.push("`dose-avail` goes with `doses`".to_owned());
        }
        if self.host_priced && self.fits.is_none() {
            problems.push("`host-priced` goes with `fits`".to_owned());
        }
        if self.load.is_none() && !self.classes.is_empty() {
            problems.push("`classes` go with a `load`".to_owned());
        }
        if !self.mounts.is_empty() && self.fits.is_none() && self.weapons.is_empty() {
            problems.push("`mounts` are for weapons and what `fits` them".to_owned());
        }
        if let Some(max) = self.max_cost
            && !matches!(self.cost, Formula::Flat(min) if min < max)
        {
            problems.push("`max-cost` is above a flat `cost`".to_owned());
        }
        if self.fits.is_none() && (self.sold_alone || self.needs.is_some()) {
            problems.push("`sold-alone` and `needs` go with `fits`".to_owned());
        }
        let effects = || self.effects.iter().chain(&self.wifi_effects);
        if !effects().all(|e| self.supports(e)) {
            let problem = "`effects` of gear are `dice`, `limit` or `threshold` for a `test`, \
                `skill` or `category` with `when`; an implant's also work without, `grant` a \
                quality or `modify` some stats; a focus' also work without; a program's are for the \
                Matrix";
            problems.push(problem.to_owned());
        }
        let chosen = chooses_skill(&self.effects) || chooses_skill(&self.wifi_effects);
        if chosen && !self.names_skill() {
            problems.push("the `chosen` skill needs a skill choice".to_owned());
        }
        let spirit = matches!(self.choice, Some(GearChoice::Spirit));
        if chooses_spirit(&self.effects) && !spirit {
            problems.push("the `chosen` spirit needs a `spirit` choice".to_owned());
        }
        let spells = matches!(self.choice, Some(GearChoice::SpellCategory));
        let about_spells = |e: &Effect| matches!(e.pool(), Some(PoolTarget::ChosenSpells(_)));
        if effects().any(about_spells) && !spells {
            problems.push("`chosen-spells` need a `spell-category` choice".to_owned());
        }
        if self.is_focus() && self.ratings.is_none() {
            problems.push("a focus needs `ratings`".to_owned());
        }
        let implants_only = self.on_demand
            || self.sole_boost
            || self.wifi_with.is_some()
            || self.skillsofts.is_some()
            || !self.conflicts.is_empty()
            || !self.excludes.is_empty();
        if implants_only && !self.is_implant() {
            let problem = "`excludes`, `conflicts`, `sole-boost`, `wifi-with`, `skillsofts` \
                and `on-demand` are for implants";
            problems.push(problem.to_owned());
        }
        // Of what is only a part, few cost Essence: those of an implant without Capacity.
        if self.essence.is_some() && !self.is_implant()
            || self.essence.is_none() && self.is_implant() && self.sold_alone()
        {
            problems.push("`essence` goes with an implant, always with one sold alone".to_owned());
        }
        let limb = self.category == GearCategory::Cyberlimbs && self.fits.is_none();
        if self.limb.is_some() != limb {
            problems.push("`limb` goes with a cyberlimb that is no part".to_owned());
        }
        let of_a_limb = matches!(
            self.enhances,
            None | Some(Attribute::Strength | Attribute::Agility)
        );
        if !of_a_limb || self.enhances.is_some() && self.ratings.is_none() {
            problems.push("`enhances` is `strength` or `agility` and needs `ratings`".to_owned());
        }
        if (self.skillsofts.is_some() || self.is_skillsoft()) && self.ratings.is_none() {
            problems.push("skillsofts and what runs them need `ratings`".to_owned());
        }
        if self.worn && self.fits.is_some() {
            problems.push("`worn` is for what is no part".to_owned());
        }
        if self.wifi_accuracy > 0 && self.weapons.is_empty() {
            problems.push("`wifi-accuracy` is for weapons".to_owned());
        }
        if self.weapon_mount.is_some() != (self.fits == Some(Fits::Kind(PartKind::WeaponMount))) {
            problems.push("`weapon-mount` goes with fitting as one".to_owned());
        }
        if self.targeting.is_some() && !self.takes.contains(&PartKind::Autosoft) {
            problems.push("`targeting` is for what takes an `autosoft`".to_owned());
        }
        if self.autosoft.is_some() != (self.category == GearCategory::Autosofts) {
            problems.push("`autosoft` goes with the category".to_owned());
        }
        if self.autosoft.is_some() && self.ratings.is_none() {
            problems.push("an autosoft needs `ratings`".to_owned());
        }
        if self.size.is_some() && (self.weapons.is_empty() || self.fits.is_some()) {
            problems.push("`size` is for weapons that are no part".to_owned());
        }
        let mounts = self.vehicle.iter().flat_map(|v| &v.mounts);
        let mounts: u8 = mounts.map(|m| m.slots()).sum();
        if self
            .vehicle
            .as_ref()
            .is_some_and(|v| mounts > v.mounts_max())
        {
            problems.push("more `mounts` than its Body allows".to_owned());
        }
        if self.pack == 0 {
            problems.push("`pack` is at least 1".to_owned());
        }
        if self.adds_avail && self.fits.is_none() {
            problems.push("`adds-avail` goes with `fits`".to_owned());
        }
        if !self.suggestions.is_empty() && self.choice != Some(GearChoice::Detail) {
            problems.push("`suggestions` need a `detail` choice".to_owned());
        }
        problems
    }

    /// What is worn helps in some situations only, an implant or a focus may do so always.
    fn supports(&self, effect: &Effect) -> bool {
        if self.is_program() {
            return matches!(
                effect,
                Effect::Modify {
                    stat: Stat::Matrix(_),
                    ..
                } | Effect::Modify {
                    stat: Stat::ProgramSlots,
                    by: Amount::Flat(1..),
                } | Effect::Dice {
                    pool: Some(PoolTarget::Test(
                        Test::MatrixDamage | Test::BiofeedbackDamage | Test::TraceDefense
                    )),
                    ..
                } | Effect::Limit {
                    pool: Some(PoolTarget::MatrixAction(SkillRef::Id(_))),
                    ..
                }
            );
        }
        let (pool, when) = match effect {
            Effect::Dice { pool, when, .. } | Effect::Limit { pool, when, .. } => {
                (pool.as_ref(), when)
            }
            Effect::Threshold { pool, when, .. } => (Some(pool), when),
            Effect::Grant { .. } => return self.is_implant(),
            Effect::Modify { stat, .. } => {
                let supported = matches!(
                    stat,
                    Stat::Augmented(AttributeRef::Fixed(_))
                        | Stat::Limit(LimitRef::Fixed(_))
                        | Stat::InitiativeDice
                        | Stat::Armor
                        | Stat::WoundBoxesShared
                        | Stat::NoWoundModifiers
                        | Stat::UnarmedDamage
                        | Stat::UnarmedPhysical
                        | Stat::LifestyleCost
                        | Stat::Upkeep
                );
                return self.is_implant() && supported;
            }
            _ => return false,
        };
        (when.is_some() || self.is_implant() || self.is_focus())
            && pool.is_none_or(|pool| {
                let magical = matches!(
                    pool,
                    PoolTarget::Attribute(Attribute::Magic)
                        | PoolTarget::Spirit { .. }
                        | PoolTarget::ChosenSpells(_)
                );
                magical && self.is_focus()
                    || matches!(
                        pool,
                        PoolTarget::Test(_)
                            | PoolTarget::Skill(_)
                            | PoolTarget::Category(_)
                            | PoolTarget::Knowledge
                            | PoolTarget::Language
                    )
            })
    }
}

/// A cost or availability.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Formula {
    Flat(u32),
    #[serde(rename_all = "kebab-case")]
    PerRating {
        #[serde(default)]
        base: u32,
        per_rating: u32,
    },
    /// One value per rating, from the lowest.
    List(Vec<u32>),
}

impl Default for Formula {
    fn default() -> Self {
        Formula::Flat(0)
    }
}

impl Formula {
    fn at(&self, step: usize, rating: Option<u8>) -> u32 {
        match self {
            Formula::Flat(n) => *n,
            Formula::PerRating { base, per_rating } => {
                base + per_rating * u32::from(rating.unwrap_or(0))
            }
            Formula::List(values) => values.get(step).copied().unwrap_or(0),
        }
    }
}

/// The grade of an implant and its parts. The better ones can't be had at creation
/// (Core p.451, GRW p.455-456).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Grade {
    #[default]
    Standard,
    Alphaware,
    /// A grade of its own: there is no used alphaware.
    Used,
}

impl Grade {
    pub const ALL: [Grade; 3] = [Grade::Standard, Grade::Alphaware, Grade::Used];

    /// Of the Essence as Standard.
    pub(crate) fn essence_percent(self) -> u32 {
        match self {
            Grade::Standard => 100,
            Grade::Alphaware => 80,
            Grade::Used => 125,
        }
    }

    /// The price at this grade.
    pub(crate) fn price(self, standard: u32) -> u32 {
        match self {
            Grade::Standard => standard,
            Grade::Alphaware => standard.saturating_add(standard / 5),
            Grade::Used => standard - standard / 4,
        }
    }

    /// The availability at this grade.
    pub(crate) fn avail(self, standard: u32) -> u32 {
        match self {
            Grade::Standard => standard,
            Grade::Alphaware => standard + 2,
            Grade::Used => standard.saturating_sub(4),
        }
    }
}

/// Core p.455-457, GRW p.461-463.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limb {
    pub place: LimbPlace,
    pub extent: LimbExtent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LimbPlace {
    Arm,
    Leg,
    Torso,
    Skull,
}

impl LimbPlace {
    /// Whether a body has a left and a right one.
    pub fn is_sided(self) -> bool {
        matches!(self, LimbPlace::Arm | LimbPlace::Leg)
    }

    pub fn name(self) -> &'static str {
        match self {
            LimbPlace::Arm => tr!("arm"),
            LimbPlace::Leg => tr!("leg"),
            LimbPlace::Torso => tr!("torso"),
            LimbPlace::Skull => tr!("skull"),
        }
    }
}

/// How much of the place it replaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LimbExtent {
    Full,
    Partial,
    /// A hand or foot.
    End,
}

impl LimbExtent {
    /// What it adds to the Physical monitor, in half boxes.
    pub(crate) fn half_boxes(self) -> i32 {
        match self {
            LimbExtent::Full => 2,
            LimbExtent::Partial => 1,
            LimbExtent::End => 0,
        }
    }
}

/// Core p.452, p.455, GRW p.457, p.461.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SoftImplant {
    /// Runs them.
    Jack,
    /// Makes active skills of activesofts, which are knowledge without.
    Wires,
}

/// In the order the character's gear is listed; each class of weapon is one.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum GearCategory {
    Blades,
    Clubs,
    OtherMelee,
    Bows,
    Crossbows,
    ThrowingWeapons,
    Tasers,
    HoldOuts,
    LightPistols,
    HeavyPistols,
    MachinePistols,
    SubmachineGuns,
    AssaultRifles,
    SniperRifles,
    Shotguns,
    SpecialWeapons,
    MachineGuns,
    CannonsAndLaunchers,
    WeaponAccessories,
    Ammunition,
    Grenades,
    RocketsAndMissiles,
    Explosives,
    Clothing,
    Armor,
    HelmetsAndShields,
    ProtectiveGear,
    Commlinks,
    Cyberdecks,
    RiggerConsoles,
    Accessories,
    RfidTags,
    Communications,
    Optics,
    Audio,
    Sensors,
    Programs,
    Software,
    Skillsofts,
    Autosofts,
    Identification,
    Tools,
    SecurityDevices,
    BurglaryTools,
    IndustrialChemicals,
    SurvivalGear,
    Medical,
    Toxins,
    Drugs,
    Btls,
    Motorcycles,
    Cars,
    TrucksAndVans,
    Boats,
    Submarines,
    FixedWingAircraft,
    Rotorcraft,
    VectoredThrustAircraft,
    Microdrones,
    Minidrones,
    SmallDrones,
    MediumDrones,
    LargeDrones,
    VehicleModifications,
    Foci,
    MagicalGoods,
    Headware,
    Eyeware,
    Earware,
    Bodyware,
    Cyberlimbs,
    ImplantWeapons,
    Bioware,
    CulturedBioware,
}

impl GearCategory {
    pub const ALL: [GearCategory; 74] = [
        GearCategory::Blades,
        GearCategory::Clubs,
        GearCategory::OtherMelee,
        GearCategory::Bows,
        GearCategory::Crossbows,
        GearCategory::ThrowingWeapons,
        GearCategory::Tasers,
        GearCategory::HoldOuts,
        GearCategory::LightPistols,
        GearCategory::HeavyPistols,
        GearCategory::MachinePistols,
        GearCategory::SubmachineGuns,
        GearCategory::AssaultRifles,
        GearCategory::SniperRifles,
        GearCategory::Shotguns,
        GearCategory::SpecialWeapons,
        GearCategory::MachineGuns,
        GearCategory::CannonsAndLaunchers,
        GearCategory::WeaponAccessories,
        GearCategory::Ammunition,
        GearCategory::Grenades,
        GearCategory::RocketsAndMissiles,
        GearCategory::Explosives,
        GearCategory::Clothing,
        GearCategory::Armor,
        GearCategory::HelmetsAndShields,
        GearCategory::ProtectiveGear,
        GearCategory::Commlinks,
        GearCategory::Cyberdecks,
        GearCategory::RiggerConsoles,
        GearCategory::Accessories,
        GearCategory::RfidTags,
        GearCategory::Communications,
        GearCategory::Optics,
        GearCategory::Audio,
        GearCategory::Sensors,
        GearCategory::Programs,
        GearCategory::Software,
        GearCategory::Skillsofts,
        GearCategory::Autosofts,
        GearCategory::Identification,
        GearCategory::Tools,
        GearCategory::SecurityDevices,
        GearCategory::BurglaryTools,
        GearCategory::IndustrialChemicals,
        GearCategory::SurvivalGear,
        GearCategory::Medical,
        GearCategory::Toxins,
        GearCategory::Drugs,
        GearCategory::Btls,
        GearCategory::Motorcycles,
        GearCategory::Cars,
        GearCategory::TrucksAndVans,
        GearCategory::Boats,
        GearCategory::Submarines,
        GearCategory::FixedWingAircraft,
        GearCategory::Rotorcraft,
        GearCategory::VectoredThrustAircraft,
        GearCategory::Microdrones,
        GearCategory::Minidrones,
        GearCategory::SmallDrones,
        GearCategory::MediumDrones,
        GearCategory::LargeDrones,
        GearCategory::VehicleModifications,
        GearCategory::Foci,
        GearCategory::MagicalGoods,
        GearCategory::Headware,
        GearCategory::Eyeware,
        GearCategory::Earware,
        GearCategory::Bodyware,
        GearCategory::Cyberlimbs,
        GearCategory::ImplantWeapons,
        GearCategory::Bioware,
        GearCategory::CulturedBioware,
    ];

    /// What the ids of its items start with: `<kind>/<name>`.
    pub(crate) fn kind(self) -> &'static str {
        match self {
            GearCategory::Blades
            | GearCategory::Clubs
            | GearCategory::OtherMelee
            | GearCategory::Bows
            | GearCategory::Crossbows
            | GearCategory::ThrowingWeapons
            | GearCategory::Tasers
            | GearCategory::HoldOuts
            | GearCategory::LightPistols
            | GearCategory::HeavyPistols
            | GearCategory::MachinePistols
            | GearCategory::SubmachineGuns
            | GearCategory::AssaultRifles
            | GearCategory::SniperRifles
            | GearCategory::Shotguns
            | GearCategory::SpecialWeapons
            | GearCategory::MachineGuns
            | GearCategory::CannonsAndLaunchers => "weapon",
            GearCategory::WeaponAccessories => "accessory",
            GearCategory::Ammunition => "ammo",
            GearCategory::Grenades
            | GearCategory::RocketsAndMissiles
            | GearCategory::Explosives => "explosive",
            GearCategory::Clothing => "clothing",
            GearCategory::Armor
            | GearCategory::HelmetsAndShields
            | GearCategory::ProtectiveGear => "armor",
            GearCategory::Commlinks
            | GearCategory::Cyberdecks
            | GearCategory::RiggerConsoles
            | GearCategory::Accessories
            | GearCategory::RfidTags
            | GearCategory::Communications => "device",
            GearCategory::Optics => "vision",
            GearCategory::Audio => "audio",
            GearCategory::Sensors => "sensor",
            GearCategory::Programs
            | GearCategory::Software
            | GearCategory::Skillsofts
            | GearCategory::Autosofts => "software",
            GearCategory::Identification => "identity",
            GearCategory::Tools
            | GearCategory::SecurityDevices
            | GearCategory::BurglaryTools
            | GearCategory::IndustrialChemicals
            | GearCategory::SurvivalGear => "tool",
            GearCategory::Medical => "medical",
            GearCategory::Toxins => "toxin",
            GearCategory::Drugs => "drug",
            GearCategory::Btls => "btl",
            GearCategory::Motorcycles
            | GearCategory::Cars
            | GearCategory::TrucksAndVans
            | GearCategory::Boats
            | GearCategory::Submarines
            | GearCategory::FixedWingAircraft
            | GearCategory::Rotorcraft
            | GearCategory::VectoredThrustAircraft => "vehicle",
            GearCategory::Microdrones
            | GearCategory::Minidrones
            | GearCategory::SmallDrones
            | GearCategory::MediumDrones
            | GearCategory::LargeDrones => "drone",
            GearCategory::VehicleModifications => "vehicle-mod",
            GearCategory::Foci => "focus",
            GearCategory::MagicalGoods => "magic",
            GearCategory::Headware
            | GearCategory::Eyeware
            | GearCategory::Earware
            | GearCategory::Bodyware
            | GearCategory::Cyberlimbs
            | GearCategory::ImplantWeapons => "cyber",
            GearCategory::Bioware | GearCategory::CulturedBioware => "bio",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            GearCategory::Blades => tr!("Blades"),
            GearCategory::Clubs => tr!("Clubs"),
            GearCategory::OtherMelee => tr!("Other melee weapons"),
            GearCategory::Bows => tr!("Bows"),
            GearCategory::Crossbows => tr!("Crossbows"),
            GearCategory::ThrowingWeapons => tr!("Throwing weapons"),
            GearCategory::Tasers => tr!("Tasers"),
            GearCategory::HoldOuts => tr!("Hold-outs"),
            GearCategory::LightPistols => tr!("Light pistols"),
            GearCategory::HeavyPistols => tr!("Heavy pistols"),
            GearCategory::MachinePistols => tr!("Machine pistols"),
            GearCategory::SubmachineGuns => tr!("Submachine guns"),
            GearCategory::AssaultRifles => tr!("Assault rifles"),
            GearCategory::SniperRifles => tr!("Sniper rifles"),
            GearCategory::Shotguns => tr!("Shotguns"),
            GearCategory::SpecialWeapons => tr!("Special weapons"),
            GearCategory::MachineGuns => tr!("Machine guns"),
            GearCategory::CannonsAndLaunchers => tr!("Cannons and launchers"),
            GearCategory::WeaponAccessories => tr!("Weapon accessories"),
            GearCategory::Ammunition => tr!("Ammunition"),
            GearCategory::Grenades => tr!("Grenades"),
            GearCategory::RocketsAndMissiles => tr!("Rockets and missiles"),
            GearCategory::Explosives => tr!("Explosives"),
            GearCategory::Clothing => tr!("Clothing"),
            GearCategory::Armor => tr!("Armor"),
            GearCategory::HelmetsAndShields => tr!("Helmets and shields"),
            GearCategory::ProtectiveGear => tr!("Protective gear"),
            GearCategory::Commlinks => tr!("Commlinks"),
            GearCategory::Cyberdecks => tr!("Cyberdecks"),
            GearCategory::RiggerConsoles => tr!("Rigger consoles"),
            GearCategory::Accessories => tr!("Accessories"),
            GearCategory::RfidTags => tr!("RFID tags"),
            GearCategory::Communications => tr!("Communications"),
            GearCategory::Optics => tr!("Optics"),
            GearCategory::Audio => tr!("Audio"),
            GearCategory::Sensors => tr!("Sensors"),
            GearCategory::Programs => tr!("Programs"),
            GearCategory::Software => tr!("Software"),
            GearCategory::Skillsofts => tr!("Skillsofts"),
            GearCategory::Autosofts => tr!("Autosofts"),
            GearCategory::Identification => tr!("Identification"),
            GearCategory::Tools => tr!("Tools"),
            GearCategory::SecurityDevices => tr!("Security devices"),
            GearCategory::BurglaryTools => tr!("Burglary tools"),
            GearCategory::IndustrialChemicals => tr!("Industrial chemicals"),
            GearCategory::SurvivalGear => tr!("Survival gear"),
            GearCategory::Medical => tr!("Medical"),
            GearCategory::Toxins => tr!("Toxins"),
            GearCategory::Drugs => tr!("Drugs"),
            GearCategory::Btls => tr!("BTLs"),
            GearCategory::Motorcycles => tr!("Motorcycles"),
            GearCategory::Cars => tr!("Cars"),
            GearCategory::TrucksAndVans => tr!("Trucks and vans"),
            GearCategory::Boats => tr!("Boats"),
            GearCategory::Submarines => tr!("Submarines"),
            GearCategory::FixedWingAircraft => tr!("Fixed-wing aircraft"),
            GearCategory::Rotorcraft => tr!("Rotorcraft"),
            GearCategory::VectoredThrustAircraft => tr!("Vectored-thrust aircraft"),
            GearCategory::Microdrones => tr!("Microdrones"),
            GearCategory::Minidrones => tr!("Minidrones"),
            GearCategory::SmallDrones => tr!("Small drones"),
            GearCategory::MediumDrones => tr!("Medium drones"),
            GearCategory::LargeDrones => tr!("Large drones"),
            GearCategory::VehicleModifications => tr!("Vehicle modifications"),
            GearCategory::Foci => tr!("Foci"),
            GearCategory::MagicalGoods => tr!("Magical goods"),
            GearCategory::Headware => tr!("Headware"),
            GearCategory::Eyeware => tr!("Eyeware"),
            GearCategory::Earware => tr!("Earware"),
            GearCategory::Bodyware => tr!("Bodyware"),
            GearCategory::Cyberlimbs => tr!("Cyberlimbs"),
            GearCategory::ImplantWeapons => tr!("Implant weapons"),
            GearCategory::Bioware => tr!("Bioware"),
            GearCategory::CulturedBioware => tr!("Cultured bioware"),
        }
    }
}

/// Core p.419, GRW p.421; the stricter one is the greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Legality {
    Restricted,
    Forbidden,
}

/// What each purchase names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GearChoice {
    /// An active skill.
    Skill,
    /// An active skill linked to a Physical attribute.
    PhysicalSkill,
    /// An active skill not based on Magic or Resonance.
    MundaneSkill,
    /// Free text, e.g. the name on a fake SIN.
    Detail,
    /// Free text too: a knowledge skill, the listed ones are only suggestions.
    Knowledge,
    /// The same for a language.
    Language,
    /// The same for a spell of the category.
    Spell(SpellCategory),
    /// The spells a focus is made for.
    SpellCategory,
    /// The type of spirit a focus is made for.
    Spirit,
    /// The adept power in a qi focus, which sets its Force.
    Power,
    /// The model of vehicle or drone an autosoft is made for.
    Vehicle,
    /// The model of weapon one is made for, that a vehicle can carry.
    MountedWeapon,
}

/// What a part goes into.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fits {
    Category(GearCategory),
    Item(String),
    /// Whatever takes such parts.
    Kind(PartKind),
}

/// What a host takes, and a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartKind {
    Electrochromic,
    ArmorMod,
    /// The armor modifications that shields take too.
    Protection,
    Headgear,
    Vision,
    Audio,
    /// The audio enhancement that laser microphones don't take.
    SpatialRecognizer,
    Sensor,
    SensorFunction,
    Biomonitor,
    Commlink,
    Cyberdeck,
    Eyeware,
    Earware,
    /// What goes into any cyberlimb.
    Cyberlimb,
    Cyberarm,
    Cyberleg,
    /// The gun itself, for any limb but the skull.
    Cybergun,
    CybergunAccessory,
    /// The accessory that cyber shotguns and grenade launchers don't take.
    CyberSilencer,
    /// What goes on a mount of any weapon.
    WeaponAccessory,
    Silencer,
    GyroMount,
    ShockPad,
    Smartgun,
    AirburstLink,
    Clip,
    SpeedLoader,
    /// What makes a melee weapon a focus.
    WeaponFocus,
    RiggerInterface,
    /// A weapon mount on a vehicle.
    WeaponMount,
    ManualOperation,
    /// What anything with a Pilot runs.
    Autosoft,
    /// What only the vehicle it is made for runs, or a console for it.
    ModelAutosoft,
    /// What only a cyberdeck runs.
    Program,
    /// The cyberprograms that rigger consoles and vehicles run too.
    RiggerProgram,
}

/// Where an accessory goes on a weapon, Core p.417, GRW p.419.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mount {
    Top,
    Barrel,
    Under,
}

/// One way to attack with a weapon, Core p.416-438, GRW p.418-441.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Weapon {
    /// What sets this way apart from the usual one: id of a gear feature.
    pub usage: Option<String>,
    pub skill: SkillId,
    /// Those of the skill that always cover it, the first one the character has counts.
    #[serde(default)]
    pub specializations: Vec<String>,
    /// Absent = that of the launcher.
    pub accuracy: Option<Accuracy>,
    /// Absent = that of what it fires.
    pub damage: Option<Damage>,
    #[serde(default)]
    pub ap: i8,
    /// Another -1 AP for each of so many points of Rating, rounded up.
    pub ap_per_ratings: Option<u8>,
    #[serde(default)]
    pub reach: i8,
    #[serde(default)]
    pub modes: Vec<FireMode>,
    /// Recoil Compensation without and with its stock, tripod or the like.
    #[serde(default)]
    pub recoil: [u8; 2],
    /// The magazines it comes with, of which one is in use.
    #[serde(default)]
    pub ammo: Vec<Magazine>,
    pub blast: Option<Blast>,
    pub range: Option<FiringRange>,
    /// Instead of `range` with flechettes, where they are any different.
    pub flechette_range: Option<FiringRange>,
    pub fires: Option<Fires>,
}

/// The ammunition of a weapon.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fires {
    /// What is bought for this class of weapon.
    Class(GearCategory),
    Items(Vec<String>),
}

/// Where the short, medium, long and extreme range end, Core p.185, GRW p.185.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct FiringRange {
    /// The minimum range.
    #[serde(default)]
    pub from: u32,
    pub to: [u32; 4],
    /// `to` is in Strength, not in meters.
    #[serde(default)]
    pub times_strength: bool,
}

impl FiringRange {
    /// In meters, with what counts as Strength.
    pub(crate) fn at(mut self, strength: u32) -> FiringRange {
        if self.times_strength {
            self.to = self.to.map(|n| n * strength);
            self.times_strength = false;
        }
        self
    }
}

impl Weapon {
    /// The skill it is used with, if that is learned for one kind of weapon each time.
    pub fn exotic_skill<'a>(&self, rules: &'a Rules) -> Option<&'a Skill> {
        let mut skills = rules.skills.iter();
        skills.find(|s| s.id == self.skill && s.specific)
    }

    /// Whether it can be loaded with `ammo`, bought for `class`.
    pub(crate) fn fires(&self, ammo: &Gear, class: Option<GearCategory>) -> bool {
        match &self.fires {
            None => false,
            Some(Fires::Items(ids)) => ids.contains(&ammo.id),
            Some(Fires::Class(own)) => {
                let suits = |load: &Load| {
                    (!load.full_auto || self.modes.contains(&FireMode::FullAuto))
                        && (!self.only_flechettes()
                            || load.special == Some(SpecialDamage::Flechette))
                };
                class == Some(*own) && ammo.load.as_ref().is_some_and(suits)
            }
        }
    }

    /// Fires nothing else, and what they do is in its values already.
    pub(crate) fn only_flechettes(&self) -> bool {
        self.damage.and_then(|d| d.special) == Some(SpecialDamage::Flechette)
    }

    pub(crate) fn ap_at(&self, rating: Option<u8>) -> i8 {
        let steps = self
            .ap_per_ratings
            .map_or(0, |n| rating.unwrap_or(0).div_ceil(n));
        self.ap - steps as i8
    }
}

/// A smartgun system or a laser sight, Core p.432-433, GRW p.434-436.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Aim {
    /// Added to the weapon's.
    pub accuracy: u8,
    /// On attacks, with its WiFi on.
    #[serde(default)]
    pub wifi_dice: u8,
    /// Does nothing without a smartlink, which gives the dice.
    #[serde(default)]
    pub smartgun: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Accuracy {
    Fixed(u8),
    Limit(PhysicalLimit),
}

/// The Physical limit instead of an Accuracy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PhysicalLimit {
    Physical,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Damage {
    pub value: u8,
    /// What `value` is added to.
    pub plus: Option<DamageBase>,
    #[serde(default)]
    pub stun: bool,
    /// Physical or Stun, as the attacker likes.
    #[serde(default)]
    pub either: bool,
    pub special: Option<SpecialDamage>,
}

/// "9S(e)", without `plus`.
impl std::fmt::Display for Damage {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let value = self.value;
        let damage = match (self.either, self.stun) {
            (true, _) => tr!("{value}P or S", value),
            (false, true) => tr!("{value}S", value),
            (false, false) => tr!("{value}P", value),
        };
        let mark = self.special.map_or("", SpecialDamage::mark);
        write!(f, "{damage}{mark}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DamageBase {
    Strength,
    /// Of a bow, as far as the archer's Strength and the arrow's Rating go.
    Rating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SpecialDamage {
    Flechette,
    Electricity,
    Fire,
}

impl SpecialDamage {
    /// Behind a Damage Value.
    pub fn mark(self) -> &'static str {
        match self {
            SpecialDamage::Flechette => "(f)",
            SpecialDamage::Electricity => "(e)",
            SpecialDamage::Fire => tr!(" (fire)"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FireMode {
    SingleShot,
    SemiAutomatic,
    BurstFire,
    FullAuto,
}

impl FireMode {
    pub fn name(self) -> &'static str {
        match self {
            FireMode::SingleShot => tr!("SS"),
            FireMode::SemiAutomatic => tr!("SA"),
            FireMode::BurstFire => tr!("BF"),
            FireMode::FullAuto => tr!("FA"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Magazine {
    pub rounds: u8,
    pub feed: Feed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Feed {
    BreakAction,
    Clip,
    Drum,
    MuzzleLoader,
    Internal,
    Cylinder,
    Belt,
}

impl Feed {
    pub fn name(self) -> &'static str {
        match self {
            Feed::BreakAction => tr!("(b)"),
            Feed::Clip => tr!("(c)"),
            Feed::Drum => tr!("(d)"),
            Feed::MuzzleLoader => tr!("(ml)"),
            Feed::Internal => tr!("(m)"),
            Feed::Cylinder => tr!("(cy)"),
            Feed::Belt => tr!("(belt)"),
        }
    }
}

/// How far an explosion reaches, in meters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Blast {
    /// Off the damage for each meter.
    PerMeter(u8),
    Radius(u8),
}

/// What ammunition changes, Core p.433, GRW p.437.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Load {
    #[serde(default)]
    pub damage: i8,
    #[serde(default)]
    pub stun: bool,
    pub special: Option<SpecialDamage>,
    #[serde(default)]
    pub ap: i8,
    /// `ap` stands in for that of the weapon.
    #[serde(default)]
    pub flat_ap: bool,
    /// Accuracy with more than one bullet, but not with a smartgun.
    #[serde(default)]
    pub burst_accuracy: u8,
    /// Only for weapons with that mode.
    #[serde(default)]
    pub full_auto: bool,
}
