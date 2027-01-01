//! Magical groups: the bond, its dues and its strictures (SG p.129-131, SG-DE p.149-152).

use super::gear::total;
use super::*;
use crate::names::display_name;
use crate::rules::MagicalSociety;

impl MagicalGroup {
    /// A printed society, as one joins it: under its name in the language in use.
    pub fn of_society(rules: &Rules, society: &MagicalSociety) -> Self {
        MagicalGroup {
            name: display_name(rules, Category::MagicalSocieties, &society.id),
            dues: society.dues,
            dues_per_year: society.dues_per_year,
            currency: society.currency.clone().map(Picked::Listed),
            ..MagicalGroup::default()
        }
    }

    /// What it costs a month in its currency, a twelfth of yearly dues rounded up.
    pub fn dues_a_month(&self) -> u32 {
        match self.dues_per_year {
            true => self.dues.div_ceil(12),
            false => self.dues,
        }
    }

    fn is_exclusive(&self) -> bool {
        let exclusive = Stricture::ExclusiveMembership;
        self.strictures.contains_key(&exclusive)
    }
}

impl Character {
    pub fn magical_groups(&self) -> &[MagicalGroup] {
        self.magic.as_ref().map_or(&[], |m| &m.groups)
    }

    /// Whether a group can have helped with an initiation, be it one left since.
    pub fn had_magical_group(&self) -> bool {
        let logged = |career: &Career| {
            let created = !career.created.magical_groups().is_empty();
            created || career.joined_group()
        };
        !self.magical_groups().is_empty() || self.career.as_ref().is_some_and(logged)
    }

    /// The dues of all groups in nuyen. No lifestyle covers them, and a new character pays the
    /// first month (user 2026-12-27).
    pub fn group_dues(&self, rules: &Rules) -> u32 {
        let groups = self.magical_groups().iter();
        total(groups.map(|g| self.dues_in_nuyen(rules, g)))
    }

    /// The strictures of the group that are broken: those marked, and exclusive membership
    /// while there is another group.
    pub fn broken_strictures(&self, group: &MagicalGroup) -> Vec<Stricture> {
        let several = self.magical_groups().len() > 1;
        let strictures = group.strictures.iter();
        let broken = strictures.filter(|(stricture, broken)| {
            **broken || several && **stricture == Stricture::ExclusiveMembership
        });
        broken.map(|(stricture, _)| *stricture).collect()
    }

    /// Added to the Drain of all magical skills: one for each broken stricture.
    pub fn stricture_drain(&self) -> i8 {
        let groups = self.magical_groups().iter();
        let broken: usize = groups.map(|g| self.broken_strictures(g).len()).sum();
        i8::try_from(broken).unwrap_or(i8::MAX)
    }

    /// What the broken strictures of the group take until atoned for: all its penalties, once for
    /// each (ruling, user 2026-12-31).
    pub fn group_losses(&self, group: &MagicalGroup) -> BTreeMap<Attribute, u8> {
        let broken = u8::try_from(self.broken_strictures(group).len()).unwrap_or(u8::MAX);
        let lowered = group.penalties.iter().filter_map(|p| p.lowers());
        lowered
            .filter(|_| broken > 0)
            .map(|a| (a, broken))
            .collect()
    }

    /// What the broken strictures of all groups take off the attribute.
    pub fn stricture_loss(&self, attribute: Attribute) -> u8 {
        let groups = self.magical_groups().iter();
        let losses = groups.filter_map(|g| self.group_losses(g).get(&attribute).copied());
        losses.fold(0, u8::saturating_add)
    }

    /// The natural Magic less what broken strictures take: what it is good for, not what was
    /// bought.
    pub(super) fn magic_left(&self, rules: &Rules) -> u8 {
        let magic = self.natural(rules, Attribute::Magic);
        magic.saturating_sub(self.stricture_loss(Attribute::Magic))
    }

    /// Why the character can't be in a group of the name, if so; `place` is its own in the list
    /// when it is there already.
    pub fn magical_group_problem(
        &self,
        rules: &Rules,
        name: &str,
        place: Option<usize>,
    ) -> Option<&'static str> {
        if self.magic.is_none() || self.magic_attribute(rules) != Some(Attribute::Magic) {
            return Some(tr!("only the Awakened join magical groups"));
        }
        if name.trim().is_empty() {
            return Some(tr!("a magical group needs a name"));
        }
        let mut others = self.magical_groups().iter().enumerate();
        others
            .any(|(i, g)| Some(i) != place && g.name == name)
            .then_some(tr!("the character is in a group of that name"))
    }

    /// Groups without Magic, and bonds that can't be side by side.
    pub(super) fn group_report(&self, rules: &Rules, who: &str, errors: &mut Vec<Problem>) {
        let groups = self.magical_groups();
        if !groups.is_empty() && self.magic_attribute(rules) != Some(Attribute::Magic) {
            errors.add(
                Area::Magic,
                tr!("magical groups: not available to {who}", who),
            );
        }
        if groups.iter().filter(|g| g.is_exclusive()).count() > 1 {
            let problem = tr!("magical groups: only one can have exclusive membership");
            errors.add(Area::Magic, problem.to_owned());
        }
        // One can be added for each stricture (SG p.129, SG-DE p.150).
        for group in groups {
            let (penalties, strictures) = (group.penalties.len(), group.strictures.len());
            if penalties > strictures {
                let problem = tr!(
                    "magical group {name}: {penalties} penalties, at most one for each of {strictures} strictures",
                    name = group.name,
                    penalties,
                    strictures
                );
                errors.add(Area::Magic, problem);
            }
        }
        let mut initiations = self.initiations().iter();
        let with_group = initiations.any(|i| i.group && i.category() == Category::Metamagics);
        if with_group && !self.had_magical_group() {
            let problem = tr!("initiation with a group: needs the bond to a magical group");
            errors.add(Area::Magic, problem.to_owned());
        }
    }
}
