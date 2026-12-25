use super::*;
use crate::rules::{Autosoft, Gear, PartKind};

/// The Initiative Dice of a drone (Core p.270, GRW p.268).
const DRONE_DICE: u8 = 4;

/// How many vehicles are slaves of a console, for each point of its Device Rating.
const SLAVES: u32 = 3;

/// What a vehicle or a firing platform does without anyone controlling it.
#[derive(Debug)]
pub struct Autopilot {
    /// Attribute and dice; only for what is said to act by itself.
    pub initiative: Option<(u8, u8)>,
    /// The autosofts are those of the console.
    pub shared: bool,
    /// Without attacks, which go with the weapon.
    pub tests: Vec<AutopilotTest>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AutopilotTest {
    pub kind: Autosoft,
    /// `None` for what it can't try.
    pub dice: Option<i32>,
    /// Whether it runs the autosoft; without one the dice are a reading of ours.
    pub trained: bool,
}

impl Autopilot {
    pub fn runs_autosofts(&self) -> bool {
        self.tests.iter().any(|t| t.trained)
    }
}

impl GearPick {
    /// The autosofts running on it.
    fn autosofts<'a>(&'a self, rules: &'a Rules) -> impl Iterator<Item = (&'a Self, Autosoft)> {
        let on = self.with.iter().filter(|p| !p.stowed);
        on.filter_map(|p| Some((p, p.gear(rules)?.autosoft?)))
    }

    /// How many of them there are, and how many it can run; `None` for what runs none.
    pub fn autosoft_slots(&self, rules: &Rules) -> Option<(u32, u32)> {
        let max = self.gear(rules)?.autosofts_max()?;
        let used = self.autosofts(rules).map(|(p, _)| u32::from(p.quantity));
        Some((used.sum(), max.into()))
    }

    /// The smart firing platform on the weapon.
    pub(super) fn platform(&self, rules: &Rules) -> Option<&GearPick> {
        let runs = |g: &Gear| g.takes.contains(&PartKind::Autosoft);
        let mut parts = self.with.iter();
        parts.find(|p| p.gear(rules).is_some_and(runs))
    }

    /// What is wrong with the model it is made for.
    pub(super) fn model_problems(
        &self,
        rules: &Rules,
        gear: &Gear,
        host: Option<&Gear>,
    ) -> Vec<String> {
        // On a firing platform it is for the weapon there.
        let named = gear.names_model() && host.is_none_or(Gear::names_models);
        let problem = match &self.model {
            Some(_) if !named => "takes no model".to_owned(),
            None if named => "needs a model".to_owned(),
            None => return Vec::new(),
            Some(id) => match rules.gear.iter().find(|g| g.id == *id) {
                None => format!("unknown model `{id}`"),
                Some(model) if !gear.allows_model(model) => format!("not made for `{id}`"),
                Some(_) if !gear.runs_for(id, host) => {
                    format!("made for `{id}`, not what it is in")
                }
                Some(_) => return Vec::new(),
            },
        };
        vec![problem]
    }
}

impl Gear {
    /// Whether the autosofts in it name their models.
    pub fn names_models(&self) -> bool {
        self.vehicle.is_some() || self.is_console()
    }

    /// How many vehicles can be slaves of the console.
    pub fn slaves_max(&self) -> Option<u32> {
        let device = self.device_rating.filter(|_| self.is_console())?;
        Some(SLAVES * u32::from(device))
    }

    /// Whether the autosoft for `model` is of any use in `host`: a vehicle runs only its own.
    fn runs_for(&self, model: &str, host: Option<&Gear>) -> bool {
        let vehicle = host.filter(|h| h.vehicle.is_some());
        let own = self.autosoft == Some(Autosoft::Targeting);
        own || vehicle.is_none_or(|v| v.id == model)
    }
}

/// Core p.183-184, p.267-270, GRW p.186, p.265-268.
impl Character {
    /// The rigger console in use.
    // shortcut: always the best one, add a switch once someone uses several side by side.
    pub fn console(&self, rules: &Rules) -> Option<&GearPick> {
        let consoles = self.gear.iter().filter_map(|p| Some((p, p.gear(rules)?)));
        let consoles = consoles.filter(|(_, g)| g.is_console());
        // The first one of several alike.
        let best = consoles.rev().max_by_key(|(_, g)| g.device_rating);
        best.map(|(p, _)| p)
    }

    /// How many vehicles are its slaves, and how many can be.
    pub fn slaves(&self, rules: &Rules) -> Option<(u32, u32)> {
        let max = self.console(rules)?.gear(rules)?.slaves_max()?;
        let slaves = self.vehicles(rules).filter(|(p, _)| p.slaved);
        let used = slaves.map(|(p, _)| u32::from(p.quantity)).sum();
        Some((used, max))
    }

    /// Makes slaves of the drones that the item just bought at `i` brings together with a first
    /// console, as far as that takes them.
    pub(super) fn slave_drones(&mut self, rules: &Rules, i: usize) {
        let console = |p: &GearPick| p.gear(rules).is_some_and(Gear::is_console);
        let first = console(&self.gear[i]) && !self.gear[..i].iter().any(console);
        let from = if first { 0 } else { i };
        for drone in from..self.gear.len() {
            let pick = &self.gear[drone];
            let own = pick.vehicle(rules).is_some_and(|v| v.is_drone()) && !pick.slaved;
            let count = u32::from(pick.quantity);
            let fits = |(used, max)| used + count <= max;
            if own && self.slaves(rules).is_some_and(fits) {
                self.gear[drone].slaved = true;
            }
        }
    }

    /// Whether the vehicle uses the autosofts of the console: only without any of its own.
    fn shares(&self, rules: &Rules, pick: &GearPick) -> Option<&GearPick> {
        let own = pick.autosofts(rules).next().is_some();
        self.console(rules).filter(|_| pick.slaved && !own)
    }

    /// The Rating of the best autosoft that `pick` can use for tests with `model`.
    fn autosoft(&self, rules: &Rules, pick: &GearPick, kind: Autosoft, model: &str) -> Option<i32> {
        let from = self.shares(rules, pick).unwrap_or(pick);
        let fitting = from.autosofts(rules).filter(|(p, k)| {
            let made_for = p.model.as_deref();
            *k == kind && made_for.is_none_or(|m| m == model)
        });
        let ratings = fitting.map(|(p, _)| i32::from(p.rating.unwrap_or(0)));
        ratings.max()
    }

    /// The dice of its Pilot to attack with the weapon.
    pub(super) fn targeting_pool(
        &self,
        rules: &Rules,
        pick: &GearPick,
        weapon: &str,
    ) -> Option<DicePool<'static>> {
        let rating = self.autosoft(rules, pick, Autosoft::Targeting, weapon)?;
        let pilot = pilot(rules, pick)?.into();
        Some(DicePool {
            base: vec![
                (BasePart::Pilot, pilot),
                (BasePart::Autosoft(Autosoft::Targeting), rating),
            ],
            bonuses: Vec::new(),
        })
    }

    /// `None` for what has no Pilot.
    pub fn autopilot(&self, rules: &Rules, pick: &GearPick) -> Option<Autopilot> {
        let gear = pick.gear(rules)?;
        gear.autosofts_max().filter(|_| !gear.is_console())?;
        let device = pilot(rules, pick)?;
        let vehicle = gear.vehicle.as_ref();
        let kinds = [
            Some((Autosoft::Clearsight, Some("skill/perception"))),
            vehicle.map(|v| (Autosoft::Maneuvering, Some(&*v.skill))),
            vehicle.map(|_| (Autosoft::Evasion, None)),
            vehicle.map(|_| (Autosoft::Stealth, Some("skill/sneaking"))),
            Some((
                Autosoft::ElectronicWarfare,
                Some("skill/electronic-warfare"),
            )),
        ];
        let tests = kinds.into_iter().flatten().map(|(kind, skill)| {
            let rating = self.autosoft(rules, pick, kind, &pick.id);
            let added = rating.or_else(|| without_autosoft(rules, skill));
            AutopilotTest {
                kind,
                dice: added.map(|n| i32::from(device) + n),
                trained: rating.is_some(),
            }
        });
        let by_itself = vehicle.is_none_or(|v| v.is_drone());
        Some(Autopilot {
            initiative: by_itself.then_some((device.saturating_mul(2), DRONE_DICE)),
            shared: self.shares(rules, pick).is_some(),
            tests: tests.collect(),
        })
    }

    /// Why no more autosofts run on `host`.
    pub fn autosoft_stopped_by(&self, rules: &Rules, host: &GearPick) -> Option<String> {
        let (used, max) = host.autosoft_slots(rules)?;
        (used >= max).then(|| format!("no autosoft slot left, {max} in all"))
    }

    pub(super) fn autosoft_report(&self, rules: &Rules, report: &mut CreationReport) {
        for pick in self.gear.iter().flat_map(GearPick::all) {
            if let Some((used, max)) = pick.autosoft_slots(rules).filter(|(n, max)| n > max) {
                let problem = format!("gear `{}`: runs {used} autosofts, at most {max}", pick.id);
                report.errors.push(problem);
            }
        }
        if let (Some((used, max)), Some(console)) = (self.slaves(rules), self.console(rules))
            && used > max
        {
            let problem = format!("gear `{}`: has {used} slaves, at most {max}", console.id);
            report.errors.push(problem);
        }
    }
}

fn pilot(rules: &Rules, pick: &GearPick) -> Option<u8> {
    pick.gear(rules)?.device_rating_at(pick.rating)
}

/// What the Pilot's dice change by where the autosoft for the `skill` is missing; `None` if it
/// can't try.
/// It defaults like a character, and a defence is no skill (provisional ruling, user 2026-12-25:
/// the books only say that it can't attack).
fn without_autosoft(rules: &Rules, skill: Option<&str>) -> Option<i32> {
    let Some(id) = skill else {
        return Some(0);
    };
    let skill = rules.skills.iter().find(|s| s.id == id)?;
    skill.defaultable.then_some(-1)
}
