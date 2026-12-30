use super::*;
use crate::rules::{Effect, Gear};

const AGENT: &str = "software/agent";

/// The Initiative Dice of an agent (GRW p.243).
const AGENT_DICE: u8 = 4;

/// What an agent rolls when it acts by itself (Core p.246, GRW p.243).
#[derive(Debug, PartialEq, Eq)]
pub struct Agent {
    /// For actions with Computer, Hacking and Cybercombat; it has no other skills.
    pub dice: u8,
    pub initiative: Initiative,
}

/// Core p.243-246, p.269, GRW p.241-243, p.267.
impl GearPick {
    /// The cyberprograms and autosofts running on it.
    pub(super) fn softs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a Self, &'a Gear)> {
        let on = self.with.iter().filter(|p| !p.stowed);
        on.filter_map(|p| Some((p, p.gear(rules).filter(|g| g.runs_in_host())?)))
    }

    /// The cyberprograms running on it.
    pub(super) fn programs<'a>(
        &'a self,
        rules: &'a Rules,
    ) -> impl Iterator<Item = (&'a Self, &'a Gear)> {
        self.softs(rules).filter(|(_, g)| g.is_program())
    }

    /// How many programs run on it, autosofts too, and how many can; `None` for what runs none.
    pub fn program_slots(&self, rules: &Rules) -> Option<(u32, u32)> {
        let max = self.gear(rules)?.programs_max()?;
        let extra = self.programs(rules).map(|(_, g)| g.extra_program_slots());
        let max = u32::from(max) + extra.sum::<u32>();
        let used = self.softs(rules).map(|(p, _)| u32::from(p.quantity));
        Some((used.sum(), max))
    }

    /// Why the program or autosoft can't run on it beside the others.
    pub fn soft_stopped_by(&self, rules: &Rules, soft: &Gear) -> Option<String> {
        let full = |kind: &str, slots: Option<(u32, u32)>| {
            let (_, max) = slots.filter(|(used, max)| used >= max)?;
            Some(tr!("no {kind} slot left, {max} in all", kind, max))
        };
        let sharing = self.sharing(rules);
        full(tr!("autosoft"), sharing.filter(|_| soft.autosoft.is_some())).or_else(|| {
            let (used, max) = self.program_slots(rules)?;
            full(
                tr!("program"),
                Some((used, max + soft.extra_program_slots())),
            )
        })
    }

    /// What the programs running on it add to `to`.
    pub(super) fn program_bonuses<'a>(&'a self, rules: &'a Rules, to: BonusTo) -> Vec<Bonus<'a>> {
        let effects = self.programs(rules).flat_map(|(pick, gear)| {
            let source = Source::Gear {
                pick,
                host: Some(self),
                device: true,
            };
            gear.effects.iter().map(move |effect| (effect, source))
        });
        effect_bonuses(effects, to)
    }
}

/// What the effects of programs, or of echoes like them, add to `to`.
pub(super) fn effect_bonuses<'a>(
    effects: impl Iterator<Item = (&'a Effect, Source<'a>)>,
    to: BonusTo,
) -> Vec<Bonus<'a>> {
    let bonuses = effects.filter_map(|(effect, source)| {
        let bonus = SourceBonus::of(effect, source).filter(|b| b.to == to)?;
        Some(Bonus {
            kind: bonus.kind,
            scope: Scope::All,
            when: bonus.when,
            by: bonus.by,
            source,
        })
    });
    bonuses.collect()
}

impl<'a> MatrixPersona<'a> {
    /// What the programs running beside it, or the echoes of a living one, add to `to`.
    pub(super) fn program_bonuses(&self, rules: &'a Rules, to: BonusTo) -> Vec<Bonus<'a>> {
        match &self.device {
            Some((_, device)) => device.program_bonuses(rules, to),
            None => self.character.echo_bonuses(rules, to),
        }
    }

    /// The agent running beside it.
    pub fn agent(&self, rules: &'a Rules) -> Option<Agent> {
        let (_, device) = self.device.as_ref()?;
        let (pick, _) = device.programs(rules).find(|(p, _)| p.id == AGENT)?;
        let rating = pick.rating?;
        let processing = self.attribute(rules, MatrixAttribute::DataProcessing)?;
        Some(Agent {
            // Its Rating is its attributes and its skills.
            dice: rating.saturating_mul(2),
            initiative: Initiative {
                base: processing.total().saturating_add(rating),
                dice: AGENT_DICE,
            },
        })
    }
}

impl Character {
    pub(super) fn program_report(&self, rules: &Rules, report: &mut CreationReport) {
        for pick in self.gear.iter().flat_map(GearPick::all) {
            if let Some((used, max)) = pick.program_slots(rules).filter(|(n, max)| n > max) {
                let problem = Problem::of_item(
                    &pick.id,
                    tr!("runs {used} programs, at most {max}", used, max),
                );
                report.errors.push(problem);
            }
        }
    }
}
