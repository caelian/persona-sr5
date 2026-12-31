//! What a `detail` can be chosen from; anything else is the player's own text.

use super::*;
use crate::rules::{Gear, GearChoice, Quality, Weapon};

impl Rules {
    /// What the exotic skill can be for: the weapons used with it, also natural ones, which
    /// go by their quality. Empty for any other skill.
    pub fn exotic_uses(&self, skill: &str) -> Vec<&str> {
        if !self.skills.iter().any(|s| s.id == skill && s.specific) {
            return Vec::new();
        }
        let with_it = |w: &Weapon| w.skill == skill;
        let weapons = self.gear.iter();
        let weapons = weapons.filter(|g| g.weapons.iter().any(with_it));
        let natural = self.qualities.iter();
        let natural = natural.filter(|q| q.weapon.as_ref().is_some_and(with_it));
        let weapons = weapons.map(|g| g.id.as_str());
        weapons.chain(natural.map(|q| q.id.as_str())).collect()
    }
}

impl Gear {
    /// What an item is for or called, as far as that is listed; `skill` is the one it names.
    pub fn listed_details<'a>(&'a self, rules: &'a Rules, skill: Option<&str>) -> Vec<&'a str> {
        let knowledge = |languages: bool| {
            let listed = rules.knowledge_skills.iter();
            let listed = listed.filter(|k| (k.kind == KnowledgeKind::Language) == languages);
            listed.map(|k| k.id.as_str()).collect()
        };
        match self.choice {
            Some(GearChoice::Detail) => self.suggestions.iter().map(String::as_str).collect(),
            Some(GearChoice::Knowledge) => knowledge(false),
            Some(GearChoice::Language) => knowledge(true),
            Some(GearChoice::Spell(category)) => {
                let spells = rules.spells.iter().filter(|s| s.category == category);
                spells.map(|s| s.id.as_str()).collect()
            }
            _ => {
                let exotic = self.exotic_skill(rules).map(|s| s.id.as_str());
                exotic
                    .or(skill)
                    .map_or(Vec::new(), |id| rules.exotic_uses(id))
            }
        }
    }
}

impl GearPick {
    pub fn listed_details<'a>(&self, rules: &'a Rules) -> Vec<&'a str> {
        let gear = self.gear(rules);
        gear.map_or(Vec::new(), |g| {
            g.listed_details(rules, self.skill.as_deref())
        })
    }

    /// The first detail of the item or a part that is given as listed, but isn't.
    pub fn unknown_detail(&self, rules: &Rules) -> Option<&str> {
        self.all().into_iter().find_map(|pick| {
            let own = unknown_detail(&pick.listed_details(rules), pick.detail.as_ref());
            own.or_else(|| pick.power.as_ref()?.unknown_detail(rules))
        })
    }

    fn update_details(&mut self, rules: &Rules) {
        let listed = self.listed_details(rules);
        update_detail(rules, ("gear", &self.id), &listed, &mut self.detail);
        if let Some(power) = &mut self.power {
            power.update_details(rules);
        }
        for part in &mut self.with {
            part.update_details(rules);
        }
    }
}

impl PowerPick {
    pub fn listed_details<'a>(&self, rules: &'a Rules) -> Vec<&'a str> {
        match (&self.skill, self.power(rules)) {
            (Some(skill), _) => rules.exotic_uses(skill),
            (None, Some(power)) => power.details.iter().map(String::as_str).collect(),
            (None, None) => Vec::new(),
        }
    }

    pub fn unknown_detail(&self, rules: &Rules) -> Option<&str> {
        unknown_detail(&self.listed_details(rules), self.detail.as_ref())
    }

    fn update_details(&mut self, rules: &Rules) {
        let listed = self.listed_details(rules);
        update_detail(rules, ("adept-powers", &self.id), &listed, &mut self.detail);
    }
}

impl QualityPick {
    pub fn listed_details<'a>(&self, rules: &'a Rules) -> Vec<&'a str> {
        if let Some(skill) = &self.skill {
            return rules.exotic_uses(skill);
        }
        let quality = rules.qualities.iter().find(|q| q.id == self.id);
        match quality {
            Some(q) if chooses_dependency(&q.effects) => {
                let gear = rules.gear.iter().filter(|g| g.addiction.is_some());
                let more = rules.addictions.iter().map(|a| a.id.as_str());
                gear.map(|g| g.id.as_str()).chain(more).collect()
            }
            // Only toxic magicians learn spells of the toxic ones (SG p.87, SG-DE p.91).
            Some(q) if q.detail_element => {
                let elements = rules.elements.iter().filter(|e| !e.toxic);
                elements.map(|e| e.id.as_str()).collect()
            }
            Some(q) => q.details.iter().map(String::as_str).collect(),
            None => Vec::new(),
        }
    }

    pub fn unknown_detail(&self, rules: &Rules) -> Option<&str> {
        unknown_detail(&self.listed_details(rules), self.detail.as_ref())
    }

    /// Whether it leaves out what the quality has to name, such as the allergen.
    pub fn lacks_detail(&self, quality: &Quality) -> bool {
        let named = self.detail.as_ref();
        quality.takes_detail(&self.parts) && named.is_none_or(|d| d.stored().trim().is_empty())
    }

    pub(super) fn update_details(&mut self, rules: &Rules) {
        let listed = self.listed_details(rules);
        update_detail(rules, ("qualities", &self.id), &listed, &mut self.detail);
    }
}

impl Advance {
    pub(super) fn update_details(&mut self, rules: &Rules) {
        match self {
            Advance::Skill { id, detail, .. }
            | Advance::Specialization {
                skill: id, detail, ..
            } => update_exotic(rules, id, detail),
            Advance::Gear { before, after } => {
                for pick in before.iter_mut().chain(after) {
                    pick.update_details(rules);
                }
            }
            Advance::Focus {
                power: Some(power), ..
            } => power.update_details(rules),
            _ => {}
        }
    }
}

impl Character {
    pub(super) fn update_details(&mut self, rules: &Rules) {
        for pick in &mut self.skills {
            update_exotic(rules, &pick.id, &mut pick.detail);
        }
        for pick in &mut self.gear {
            pick.update_details(rules);
        }
        for pick in self.magic.iter_mut().flat_map(|m| &mut m.powers) {
            pick.update_details(rules);
        }
    }
}

/// The id of a detail that is given as `listed`, but isn't.
pub fn unknown_detail<'a>(listed: &[&str], detail: Option<&'a Picked>) -> Option<&'a str> {
    let id = detail?.id()?;
    (!listed.contains(&id)).then_some(id)
}

fn update_exotic(rules: &Rules, skill: &str, detail: &mut Option<Picked>) {
    update_detail(rules, ("skills", skill), &rules.exotic_uses(skill), detail);
}

fn update_detail(rules: &Rules, of: (&str, &str), listed: &[&str], detail: &mut Option<Picked>) {
    if let Some(Picked::Listed(text)) = detail {
        *detail = Some(rules.detail_meant(of, listed, text));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_in_old_files_are_updated() {
        let rules = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data").as_ref());
        let rules = rules.unwrap();
        // Details in the order below, as a file has them.
        let character = |details: [&str; 14]| {
            let mut details = details.iter();
            let mut table = |head: &str| format!("{head}\ndetail = {}\n", details.next().unwrap());
            let melee = "[[skill]]\nid = \"skill/exotic-melee-weapon\"\nrating = 1";
            let ranged = melee.replace("melee", "ranged");
            let mut text = String::from(
                "name = \"X\"\nmetatype = \"metatype/human\"\ncreation = { method = \"point-buy\" }\n",
            );
            for head in [
                melee,
                melee,
                &ranged,
                "[[gear]]\nid = \"weapon/monofilament-whip\"",
                "[[gear]]\nid = \"identity/fake-sin\"",
                "[[gear.with]]\nid = \"identity/fake-license\"",
                "[[gear]]\nid = \"software/linguasoft\"",
                "[[gear]]\nid = \"magic/combat-spell-formula\"",
                "[[gear]]\nid = \"focus/qi\"\n[gear.power]\nid = \"adept-power/improved-sense\"",
                "[[quality]]\nid = \"quality/allergy\"",
                "[[quality]]\nid = \"quality/addiction\"",
                "[[quality]]\nid = \"quality/aptitude\"\nskill = \"skill/exotic-melee-weapon\"",
                "[magic]\ntype = \"magic-type/adept\"\n[[magic.power]]\nid = \"adept-power/improved-sense\"",
            ] {
                text += &table(head);
            }
            let logged = table("");
            let logged = logged.trim();
            text += "[career.created]\nname = \"X\"\nmetatype = \"metatype/human\"\n\
                     creation = { method = \"point-buy\" }\n";
            text += &format!(
                "[[career.log]]\nadvance = {{ kind = \"skill\", id = \"skill/exotic-melee-weapon\", \
                 rating = 1, {logged} }}\n"
            );
            Character::from_toml(&text).unwrap()
        };
        let whip = "\"weapon/monofilament-whip\"";
        let mut old = character([
            "\"Monofilamentpeitsche\"",
            "\"Horns\"",
            "\"Bow-gun\"",
            "\"monofilament whip\"",
            "\"Jane Doe\"",
            "\"Verborgenes Tragen\"",
            "\"Sperethiel\"",
            "\"Manabolt\"",
            "\"Direction Sense\"",
            "\"Sonnenlicht\"",
            "\"drug/jazz\"",
            "\"Monofilament whip\"",
            "\"smell\"",
            "\"Monofilament whip\"",
        ]);
        let new = character([
            whip,
            "\"quality/goring-horns\"",
            "{ custom = \"Bow-gun\" }",
            whip,
            "{ custom = \"Jane Doe\" }",
            "\"concealed-carry\"",
            "\"knowledge-skill/sperethiel\"",
            "\"spell/manabolt\"",
            "\"direction-sense\"",
            "\"sunlight\"",
            "\"drug/jazz\"",
            whip,
            "{ custom = \"smell\" }",
            whip,
        ]);
        old.update_choices(&rules);
        assert_eq!(old, new);
        // Once more changes nothing.
        old.update_choices(&rules);
        assert_eq!(old, new);
    }
}
