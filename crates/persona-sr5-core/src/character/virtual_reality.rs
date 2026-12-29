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

    /// The dice it adds to all Matrix actions, which `matrix_pool` leaves out.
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
        Initiative {
            base: self.initiative.total(),
            dice: mode.initiative_dice(),
        }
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
        let rigs = self.worn_gear(rules).into_iter().map(|(p, _)| p);
        picks.extend(rigs.filter(|p| p.id == CONTROL_RIG));
        picks.iter().filter_map(|p| p.sim_module(rules)).max()
    }
}
