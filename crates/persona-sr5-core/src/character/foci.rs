use super::*;
use crate::rules::Gear;

/// Off the Karma to bond a focus that the character's Way favors (SG p.178, SG-DE p.208).
pub(crate) const WAY_DISCOUNT: u32 = 2;

/// Force of a qi focus for each Power Point its power costs (Core p.319, GRW p.318).
const FORCE_PER_POWER_POINT: f64 = 4.0;

/// The Force of a qi focus with the power, at the printed cost (ruling, user 2026-12-24);
/// `None` for one that is unknown or has no such level.
pub(crate) fn focus_force(rules: &Rules, pick: &PowerPick) -> Option<u8> {
    let power = pick.power(rules)?;
    Some((power.cost_at(pick.level)? * FORCE_PER_POWER_POINT) as u8)
}

/// The bonded foci of a character.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Foci {
    pub count: u32,
    /// Of all together.
    pub force: u32,
    /// At creation.
    pub force_max: u32,
    /// Of those switched on.
    pub active_force: u32,
    /// The most that can be bonded.
    pub magic: u32,
    /// The active Force without a risk of addiction (Core p.319, GRW p.319).
    pub safe_force: u32,
}

impl GearPick {
    /// Whether it is a focus that does nothing, as it is not bonded.
    pub fn is_dormant(&self, rules: &Rules) -> bool {
        !self.bonded && self.gear(rules).is_some_and(Gear::is_focus)
    }
}

impl Character {
    /// Karma to bond the focus; 0 for anything else.
    pub fn bonding_karma(&self, rules: &Rules, pick: &GearPick) -> u32 {
        let rate = pick.gear(rules).and_then(|g| g.bonding).unwrap_or(0);
        let ability = pick.power.as_ref().filter(|p| p.id == IMPROVED_ABILITY);
        let favored = self.way(rules).is_some_and(|way| {
            let sets = &way.qi_foci;
            let listed = |p: &PowerPick| !sets.is_empty() && names_skill(rules, sets, p);
            way.foci.contains(&pick.id) || ability.is_some_and(listed)
        });
        let discount = if favored { WAY_DISCOUNT } else { 0 };
        (u32::from(rate) * u32::from(pick.rating.unwrap_or(0))).saturating_sub(discount)
    }

    /// The bonded foci with how many there are of each.
    pub(super) fn bonded_foci(&self) -> impl Iterator<Item = (&GearPick, u32)> {
        self.counted_gear().filter(|(p, _)| p.bonded)
    }

    /// All gear, parts included, with how many there are of each.
    pub(super) fn counted_gear(&self) -> impl Iterator<Item = (&GearPick, u32)> {
        let picks = self.gear.iter().flat_map(|p| p.hosted(None));
        picks.map(|(pick, host)| {
            let hosts = host.map_or(1, |h| u32::from(h.quantity));
            (pick, hosts * u32::from(pick.quantity))
        })
    }

    /// All foci, also those in weapons and those not bonded, with their places.
    pub fn all_foci(&self, rules: &Rules) -> Vec<(Vec<usize>, &GearPick)> {
        let mut foci = self.placed_gear();
        foci.retain(|(_, p)| p.gear(rules).is_some_and(Gear::is_focus));
        foci
    }

    pub fn foci(&self, rules: &Rules) -> Foci {
        let magic = match self.magic_attribute(rules) {
            Some(Attribute::Magic) => self.natural(rules, Attribute::Magic).into(),
            _ => 0,
        };
        let limits = &rules.creation;
        let per_magic = match self.career {
            Some(_) => limits.focus_force_per_magic_in_play,
            None => limits.focus_force_per_magic,
        };
        let mut foci = Foci {
            force_max: magic * u32::from(per_magic),
            magic,
            // Bonds stay while a stricture is broken, but bear less.
            safe_force: u32::from(self.magic_left(rules))
                .min(magic)
                .saturating_add_signed(self.stat_bonus(rules, Stat::FocusAddiction)),
            ..Foci::default()
        };
        for (pick, count) in self.bonded_foci() {
            let force = u32::from(pick.rating.unwrap_or(0)) * count;
            foci.count += count;
            foci.force += force;
            if self.in_use(pick) {
                foci.active_force += force;
            }
        }
        foci
    }

    /// Whether so much Force is in use that it can become an addiction.
    pub fn risks_focus_addiction(&self, rules: &Rules) -> bool {
        let foci = self.foci(rules);
        foci.magic > 0 && foci.active_force > foci.safe_force
    }

    /// Core p.98, p.318, GRW p.98, p.317.
    pub(super) fn foci_report(&self, rules: &Rules, report: &mut CreationReport) {
        let foci = self.foci(rules);
        if foci.count == 0 {
            return;
        }
        let errors = &mut report.errors;
        if self.magic_attribute(rules) != Some(Attribute::Magic) {
            errors.add(Area::Foci, tr!("foci: only the Awakened can bond them"));
            return;
        }
        let Foci { count, magic, .. } = foci;
        if count > magic {
            errors.add(
                Area::Foci,
                tr!("foci: {count} bonded, at most {magic}", count, magic),
            );
        }
        if foci.force > foci.force_max {
            let (force, max) = (foci.force, foci.force_max);
            errors.add(
                Area::Foci,
                tr!(
                    "foci: Force {force} bonded in all, at most {max}",
                    force,
                    max
                ),
            );
        }
        self.qi_foci_report(rules, report);
    }

    /// Core p.319, GRW p.318.
    fn qi_foci_report(&self, rules: &Rules, report: &mut CreationReport) {
        let active = self.active_powers(rules);
        for (focus, _) in self.bonded_foci() {
            let Some(pick) = &focus.power else {
                continue;
            };
            let problem = |text: &str| {
                Problem::of_item(&focus.id, tr!("power `{id}`: {text}", id = pick.id, text))
            };
            if !self.is_adept() {
                report.errors.push(problem(tr!("only for adepts")));
                continue;
            }
            if !self.in_use(focus) {
                continue;
            }
            let power = pick.power(rules);
            let requires = power.and_then(|p| p.requires.as_ref());
            if !self.meets_requires(rules, requires) {
                let text = tr!("requirements not met, does nothing until they are");
                report.warnings.push(problem(text));
                continue;
            }
            let mut given = active.iter();
            let given = given.find(|p| p.focus.is_some_and(|f| std::ptr::eq(f, focus)));
            let level = pick.level.map(|n| n.saturating_mul(focus.quantity));
            if given.is_none_or(|p| p.level < level) {
                let text = tr!("more than the power's maximum, the rest does nothing");
                report.warnings.push(problem(text));
            }
        }
    }
}

/// Of all foci only the best adds to a test (Core p.318, GRW p.317). One for some of the tests
/// keeps what it adds beyond the best one for all of them.
pub(super) fn only_best_focus(bonuses: &mut Vec<Bonus>) {
    let is_focus = |b: &Bonus| {
        b.kind == BonusKind::Dice && matches!(b.source, Source::Gear { pick, .. } if pick.bonded)
    };
    let always = |b: &Bonus| b.in_total();
    let best = bonuses.iter().filter(|b| is_focus(b) && always(b));
    let best = best.map(|b| b.by).max().unwrap_or(0);
    let mut kept: Vec<Bonus> = Vec::new();
    for mut bonus in std::mem::take(bonuses) {
        if is_focus(&bonus) {
            if !always(&bonus) {
                bonus.by -= best;
            }
            let same =
                |b: &&mut Bonus| is_focus(b) && (b.scope, b.when) == (bonus.scope, bonus.when);
            match kept.iter_mut().find(same) {
                Some(other) if other.by >= bonus.by => continue,
                Some(other) => {
                    *other = bonus;
                    continue;
                }
                None if bonus.by <= 0 => continue,
                None => {}
            }
        }
        kept.push(bonus);
    }
    *bonuses = kept;
}
