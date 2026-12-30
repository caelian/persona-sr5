use super::*;

pub(super) const CONTROL_RIG: &str = "cyber/control-rig";
const SIM_MODULE: &str = "device/sim-module";
const HOT_SIM_MODULE: &str = "device/hot-sim-module";

/// A way to be in virtual reality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SimMode {
    ColdSim,
    HotSim,
}

/// Core p.229-230, GRW p.227.
impl SimMode {
    fn initiative_dice(self) -> u8 {
        match self {
            SimMode::ColdSim => 3,
            SimMode::HotSim => 4,
        }
    }

    /// The dice it adds to all Matrix actions, which `matrix_pool` leaves out, and while jumped in
    /// to all Vehicle actions, which their pools leave out too. For the latter Core p.266 has +1;
    /// GRW p.264 goes first.
    pub fn action_dice(self) -> u8 {
        match self {
            SimMode::ColdSim => 0,
            SimMode::HotSim => 2,
        }
    }
}

/// How the persona can enter virtual reality, or what it lacks for that.
#[derive(Debug)]
pub struct VirtualReality<'a> {
    pub modes: &'static [SimMode],
    pub lacks_neural_interface: bool,
    pub lacks_sim_module: bool,
    /// The Matrix Initiative without the dice, which go by the mode.
    pub initiative: Value<'a>,
}

impl GearPick {
    /// The best mode of the sim module that it is or has built in.
    fn sim_module(&self, rules: &Rules) -> Option<SimMode> {
        let gear = self.gear(rules)?;
        let is = |id: &str| gear.id == id || gear.has_built_in(rules, id);
        if is(HOT_SIM_MODULE) {
            return Some(SimMode::HotSim);
        }
        is(SIM_MODULE).then_some(SimMode::ColdSim)
    }
}

impl Character {
    /// The Initiative in the mode, `value` being that without the dice: that of
    /// `virtual_reality` or `jumped_in_by_cable`.
    pub fn sim_initiative(&self, rules: &Rules, mode: SimMode, value: &Value) -> Initiative {
        let living = self.persona(rules).is_some_and(|p| p.device.is_none());
        let more = match mode {
            SimMode::HotSim if living => self.stat_value(rules, Stat::HotSimDice).total(),
            _ => 0,
        };
        Initiative {
            base: value.total(),
            dice: mode.initiative_dice().saturating_add(more),
        }
    }

    /// `None` without a persona. A living one is in hot-sim by nature and needs no gear
    /// (Core p.223, p.251, GRW p.221, p.249).
    pub fn virtual_reality<'a>(&'a self, rules: &'a Rules) -> Option<VirtualReality<'a>> {
        let persona = self.persona(rules)?;
        let mut initiative = persona.attribute(rules, MatrixAttribute::DataProcessing)?;
        if let Base::Sum(parts) = &mut initiative.base {
            parts.push(self.part(rules, Attribute::Intuition));
        }
        let (interface, best) = match &persona.device {
            None => (true, Some(SimMode::HotSim)),
            Some((place, _)) => (
                self.has_neural_interface(rules),
                self.sim_module(rules, place),
            ),
        };
        let modes: &[_] = match best.filter(|_| interface) {
            None => &[],
            Some(SimMode::ColdSim) => &[SimMode::ColdSim],
            Some(SimMode::HotSim) if persona.device.is_none() => &[SimMode::HotSim],
            Some(SimMode::HotSim) => &[SimMode::ColdSim, SimMode::HotSim],
        };
        Some(VirtualReality {
            modes,
            lacks_neural_interface: !interface,
            lacks_sim_module: best.is_none(),
            initiative,
        })
    }

    /// The Initiative, without the dice, while jumped into something over a direct connection:
    /// always in hot-sim, whatever the sim module. `None` without a control rig. Only GRW p.264 has
    /// this, not Core p.266 (ruling, user 2026-12-30). Over the Matrix it is that of
    /// `virtual_reality`. A living persona is a neural interface by itself but has no port for a
    /// cable, which a rig has: with an echo in its place that takes a datajack or another
    /// implant. Trodes can't connect a living persona (Kill Code p.29; ruling, user 2026-12-30).
    pub fn jumped_in_by_cable<'a>(&'a self, rules: &'a Rules) -> Option<Value<'a>> {
        let has_rig = self.control_rigs(rules).next().is_some();
        if !has_rig && !(self.jumps_in(rules) && self.has_neural_implant(rules)) {
            return None;
        }
        let base = [Attribute::Reaction, Attribute::Intuition].map(|a| self.part(rules, a));
        Some(Value {
            base: Base::Sum(base.into()),
            bonuses: Vec::new(),
        })
    }

    /// Whether the character has a control rig, or an echo like one.
    pub fn jumps_in(&self, rules: &Rules) -> bool {
        self.control_rigs(rules).next().is_some() || self.echoed_rating(rules, CONTROL_RIG) > 0
    }

    pub(super) fn control_rigs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = &'a GearPick> {
        let worn = self.worn_gear(rules).into_iter().map(|(p, _)| p);
        worn.filter(|p| p.id == CONTROL_RIG)
    }

    fn has_neural_implant(&self, rules: &Rules) -> bool {
        let worn = self.worn_gear(rules).into_iter();
        let mut worn = worn.filter_map(|(p, _)| p.gear(rules));
        worn.any(|g| g.neural_interface && g.is_implant())
    }

    /// Core p.222, GRW p.219.
    pub(super) fn has_neural_interface(&self, rules: &Rules) -> bool {
        // Trodes by themselves have no switch, so they don't count as worn gear.
        let loose = self.gear.iter().filter(|p| self.in_use(p));
        let worn = self.worn_gear(rules).into_iter().map(|(p, _)| p);
        let connects = |p: &GearPick| p.gear(rules).is_some_and(|g| g.neural_interface);
        loose.chain(worn).any(connects)
    }

    /// The best mode of the sim module in the device at `place`, in the implant around it or in
    /// a control rig (Core p.438, p.452, GRW p.442, p.457).
    fn sim_module(&self, rules: &Rules, place: &[usize]) -> Option<SimMode> {
        let mut parts = &self.gear;
        let mut picks: Vec<&GearPick> = Vec::new();
        for i in place {
            let pick = &parts[*i];
            picks.push(pick);
            parts = &pick.with;
        }
        picks.extend(parts);
        picks.extend(self.control_rigs(rules));
        picks.iter().filter_map(|p| p.sim_module(rules)).max()
    }
}
