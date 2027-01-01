//! What masteries let the player choose, such as further types of spirits; it costs nothing.

use super::*;
use crate::names::{choice_name, display_name};
use crate::rules::{ChoiceCount, ChoiceOf, Choices, TraditionSpirits};

/// How the choice of a quality is called in its texts.
const TITLE: &str = "choice";

impl QualityPick {
    fn all_choices<'a>(&self, rules: &'a Rules) -> Option<&'a Choices> {
        let quality = rules.qualities.iter().find(|q| q.id == self.id)?;
        quality.choices.as_ref()
    }

    /// The first choice that isn't there for the quality at all.
    pub(super) fn unknown_choice(&self, rules: &Rules) -> Option<&str> {
        let known = |id: &String| match self.all_choices(rules).map(|c| &c.of) {
            None => false,
            Some(ChoiceOf::Spirits) => rules.spirits.iter().any(|s| s.id == *id),
            Some(ChoiceOf::Options(options)) => options.iter().any(|o| o.id == *id),
        };
        let mut chosen = self.choices.iter();
        chosen.find(|id| !known(id)).map(String::as_str)
    }

    /// What is chosen, such as "Further spirit type".
    pub fn choice_title(&self, rules: &Rules) -> String {
        choice_name(rules, Category::Qualities, &self.id, TITLE)
    }

    pub fn choice_label(&self, rules: &Rules, id: &str) -> String {
        match self.all_choices(rules).map(|c| &c.of) {
            Some(ChoiceOf::Spirits) => display_name(rules, Category::Spirits, id),
            _ => choice_name(rules, Category::Qualities, &self.id, id),
        }
    }
}

impl Character {
    /// How many choices the pick has to make now.
    pub fn choice_count(&self, rules: &Rules, pick: &QualityPick) -> usize {
        let Some(choices) = pick.all_choices(rules) else {
            return 0;
        };
        let mystic = self.magic.as_ref().is_some_and(|m| m.kind == MYSTIC_ADEPT);
        if choices.mystic_adepts && !mystic {
            return 0;
        }
        match &choices.count {
            ChoiceCount::Fixed(count) => (*count).into(),
            ChoiceCount::PerLevel => pick.rating.unwrap_or(0).into(),
            ChoiceCount::PerRanks { skill, ranks } => {
                let rating = self.rating_of(rules, SkillKey::Active(skill, None));
                (rating / *ranks).into()
            }
        }
    }

    /// What the pick may choose at `place`, beside its other choices; `i` is its own place in
    /// the list.
    pub fn choice_options<'a>(
        &self,
        rules: &'a Rules,
        pick: &QualityPick,
        i: Option<usize>,
        place: usize,
    ) -> Vec<&'a str> {
        let Some(choices) = pick.all_choices(rules) else {
            return Vec::new();
        };
        let taken = |id: &str| {
            let mut others = pick.choices.iter().enumerate();
            !choices.again && others.any(|(other, chosen)| other != place && chosen == id)
        };
        let options: Vec<&str> = match &choices.of {
            ChoiceOf::Spirits => {
                let tradition = self.tradition(rules).and_then(|t| t.spirits.as_ref());
                let own = tradition
                    .into_iter()
                    .flat_map(TraditionSpirits::by_category);
                let own: Vec<_> = own.flat_map(|(_, ids)| ids).collect();
                let further = self.further_spirits_beside(rules, i);
                // Never the restricted ones: necro, toxic, blood, insect and shadow spirits, shedim
                // (ruling, user 2026-12-30).
                let spirits = rules.spirits.iter().filter(|s| s.is_meant_by(ANY_SPIRIT));
                let new = spirits.filter(|s| !own.iter().any(|id| s.is_meant_by(id)));
                let new = new.map(|s| s.id.as_str());
                let allows = |id: &&str| {
                    rules.entry_allowed(Category::Spirits, id, |book| self.rules.allows(book))
                };
                new.filter(|id| !further.contains(id))
                    .filter(allows)
                    .collect()
            }
            ChoiceOf::Options(options) => {
                let quality = rules.qualities.iter().find(|q| q.id == pick.id);
                let open = options.iter().filter(|o| {
                    quality.is_some_and(|q| self.meets_at(rules, q, pick, o.requires.as_ref()))
                });
                open.map(|o| o.id.as_str()).collect()
            }
        };
        options.into_iter().filter(|id| !taken(id)).collect()
    }

    /// What is wrong with the choices of the pick; `i` is its own place in the list.
    pub fn choices_problem(
        &self,
        rules: &Rules,
        pick: &QualityPick,
        i: Option<usize>,
    ) -> Option<String> {
        let what = pick.choice_title(rules);
        let (count, max) = (pick.choices.len(), self.choice_count(rules, pick));
        if count > max {
            return Some(tr!(
                "{what}: {count} chosen, at most {max}",
                what,
                count,
                max
            ));
        }
        let mut chosen = pick.choices.iter().enumerate();
        let barred = chosen.find(|(place, id)| {
            let options = self.choice_options(rules, pick, i, *place);
            !options.contains(&id.as_str())
        });
        if let Some((_, id)) = barred {
            let name = pick.choice_label(rules, id);
            return Some(tr!("{what}: {name} can't be chosen", what, name));
        }
        // Those that know nearly every spirit may run out of new ones.
        let left = self.choice_options(rules, pick, i, count).len();
        let max = match pick.all_choices(rules).map(|c| &c.of) {
            Some(ChoiceOf::Spirits) => max.min(count + left),
            _ => max,
        };
        (count < max).then(|| match max {
            1 => tr!("{what} missing", what),
            _ => tr!("{what}: {count} of {max} chosen", what, count, max),
        })
    }

    /// The spirits chosen for the qualities, but for that at `except`.
    pub(super) fn chosen_spirits<'a>(
        &self,
        rules: &'a Rules,
        except: Option<usize>,
    ) -> Vec<&'a str> {
        let picks = self.qualities.iter().enumerate();
        let picks = picks.filter(|(i, _)| Some(*i) != except);
        let chosen = picks.flat_map(|(_, pick)| {
            let of = pick.all_choices(rules).map(|c| &c.of);
            let count = match of {
                Some(ChoiceOf::Spirits) => self.choice_count(rules, pick),
                _ => 0,
            };
            pick.choices.iter().take(count)
        });
        let known = |id: &String| rules.spirits.iter().find(|s| s.id == *id);
        chosen.filter_map(known).map(|s| s.id.as_str()).collect()
    }
}
