use super::*;

const CONTROL_RIG: &str = "cyber/control-rig";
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
    pub fn initiative_dice(self) -> u8 {
        match self {
            SimMode::ColdSim => 3,
            SimMode::HotSim => 4,
        }
    }

    /// The Initiative in it, `value` being that without the dice.
    pub fn initiative(self, value: &Value) -> Initiative {
        Initiative {
            base: value.total(),
            dice: self.initiative_dice(),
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

impl VirtualReality<'_> {
    pub fn initiative_in(&self, mode: SimMode) -> Initiative {
        mode.initiative(&self.initiative)
    }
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
    /// `virtual_reality`.
    pub fn jumped_in_by_cable<'a>(&'a self, rules: &'a Rules) -> Option<Value<'a>> {
        self.control_rigs(rules).next()?;
        let base = [Attribute::Reaction, Attribute::Intuition].map(|a| self.part(rules, a));
        Some(Value {
            base: Base::Sum(base.into()),
            bonuses: Vec::new(),
        })
    }

    fn control_rigs<'a>(&'a self, rules: &'a Rules) -> impl Iterator<Item = &'a GearPick> {
        let worn = self.worn_gear(rules).into_iter().map(|(p, _)| p);
        worn.filter(|p| p.id == CONTROL_RIG)
    }

    /// Core p.222, GRW p.219.
    fn has_neural_interface(&self, rules: &Rules) -> bool {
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
