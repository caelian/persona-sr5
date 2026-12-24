use super::*;
use crate::rules::Gear;

/// Off the Karma to bond a focus that the character's Way favors (SG p.178, SG-DE p.208).
const WAY_DISCOUNT: u32 = 2;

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
    /// The most that can be bonded, and the active Force without a risk of addiction (Core
    /// p.319, GRW p.319).
    pub magic: u32,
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
        let favored = self.way(rules).is_some_and(|w| w.foci.contains(&pick.id));
        let discount = if favored { WAY_DISCOUNT } else { 0 };
        (u32::from(rate) * u32::from(pick.rating.unwrap_or(0))).saturating_sub(discount)
    }

    /// The bonded foci with how many there are of each.
    pub(super) fn bonded_foci(&self) -> impl Iterator<Item = (&GearPick, u32)> {
        let picks = self.gear.iter().flat_map(|p| p.hosted(None));
        picks.filter(|(p, _)| p.bonded).map(|(pick, host)| {
            let hosts = host.map_or(1, |h| u32::from(h.quantity));
            (pick, hosts * u32::from(pick.quantity))
        })
    }

    pub fn foci(&self, rules: &Rules) -> Foci {
        let magic = match self.magic_attribute(rules) {
            Some(Attribute::Magic) => self.natural(rules, Attribute::Magic).into(),
            _ => 0,
        };
        let mut foci = Foci {
            force_max: magic * u32::from(rules.creation.focus_force_per_magic),
            magic,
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

    /// Core p.98, p.318, GRW p.98, p.317.
    pub(super) fn foci_report(&self, rules: &Rules, report: &mut CreationReport) {
        let foci = self.foci(rules);
        if foci.count == 0 {
            return;
        }
        let errors = &mut report.errors;
        if self.magic_attribute(rules) != Some(Attribute::Magic) {
            errors.push("foci: only the Awakened can bond them".to_owned());
            return;
        }
        let Foci { count, magic, .. } = foci;
        if count > magic {
            errors.push(format!("foci: {count} bonded, at most {magic}"));
        }
        if foci.force > foci.force_max {
            let (force, max) = (foci.force, foci.force_max);
            errors.push(format!("foci: Force {force} bonded in all, at most {max}"));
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
