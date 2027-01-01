//! What the player chose from a list, or wrote instead.

use super::*;

/// The id of something listed, or the player's own text, which is never looked up.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema)]
#[serde(
    untagged,
    deny_unknown_fields,
    expecting = "expected an id, or `{ custom = \"own text\" }`"
)]
pub enum Picked {
    Listed(String),
    Custom { custom: String },
}

impl Default for Picked {
    fn default() -> Self {
        Picked::custom("")
    }
}

impl Picked {
    pub fn listed(id: impl Into<String>) -> Self {
        Picked::Listed(id.into())
    }

    pub fn custom(text: impl Into<String>) -> Self {
        Picked::Custom {
            custom: text.into(),
        }
    }

    pub fn id(&self) -> Option<&str> {
        match self {
            Picked::Listed(id) => Some(id),
            Picked::Custom { .. } => None,
        }
    }

    /// The id or the text, as stored.
    pub fn stored(&self) -> &str {
        let (Picked::Listed(text) | Picked::Custom { custom: text }) = self;
        text
    }
}

/// Specializations of a skill: the listed ones, then the player's own.
fn specialties(listed: &[String], own: &[String]) -> Vec<Picked> {
    let listed = listed.iter().map(Picked::listed);
    listed.chain(own.iter().map(Picked::custom)).collect()
}

impl SkillPick {
    pub fn specialization_count(&self) -> usize {
        self.specializations.len() + self.custom_specializations.len()
    }

    pub(super) fn specialties(&self) -> Vec<Picked> {
        specialties(&self.specializations, &self.custom_specializations)
    }
}

impl KnowledgePick {
    pub fn specialization_count(&self) -> usize {
        self.specializations.len() + self.custom_specializations.len()
    }

    pub(super) fn specialties(&self) -> Vec<Picked> {
        specialties(&self.specializations, &self.custom_specializations)
    }

    fn update_choices(&mut self, rules: &Rules) {
        update_knowledge(rules, &mut self.name);
        for special in std::mem::take(&mut self.specializations) {
            match rules.knowledge_specialization_meant(&self.name, &special) {
                Picked::Listed(id) => self.specializations.push(id),
                Picked::Custom { custom } => self.custom_specializations.push(custom),
            }
        }
    }
}

fn update_knowledge(rules: &Rules, name: &mut Picked) {
    if let Picked::Listed(text) = name {
        *name = rules.knowledge_meant(text);
    }
}

impl Contact {
    /// The role used to stand in the name: "Fixer", "Fixer – Old Quill". Only a listed one is
    /// taken out of it, so that no name is torn apart.
    fn update_role(&mut self, rules: &Rules) {
        if self.role.is_some() {
            return;
        }
        let apart = [" – ", " — ", " - ", ": "];
        let apart = apart.iter().find_map(|sign| self.name.split_once(sign));
        let (front, rest) = apart.unwrap_or((&self.name, ""));
        if let Some(id) = rules.contact_role_named(front) {
            self.role = Some(Picked::listed(id));
            self.name = rest.trim().to_owned();
        }
    }
}

impl Advance {
    fn update_choices(&mut self, rules: &Rules) {
        match self {
            Advance::Knowledge { name, .. } => update_knowledge(rules, name),
            Advance::KnowledgeSpecialization { knowledge, name } => {
                update_knowledge(rules, knowledge);
                if let Picked::Listed(text) = name {
                    *name = rules.knowledge_specialization_meant(knowledge, text);
                }
            }
            Advance::Specialization { skill, name, .. } => {
                let skill = rules.skills.iter().find(|s| s.id == *skill);
                let listed = |id: &String| skill.is_some_and(|s| s.specializations.contains(id));
                if let Picked::Listed(text) = name
                    && !listed(text)
                {
                    *name = Picked::custom(text.as_str());
                }
                self.update_details(rules);
            }
            Advance::Contact { before, after } => {
                for contact in before.iter_mut().chain(after) {
                    contact.update_role(rules);
                }
            }
            Advance::Quality { before, after } => {
                for pick in before.iter_mut().chain(after) {
                    pick.update_choices(rules);
                }
            }
            _ => self.update_details(rules),
        }
    }
}

impl QualityPick {
    fn update_choices(&mut self, rules: &Rules) {
        if let Some(knowledge) = &mut self.knowledge {
            update_knowledge(rules, knowledge);
        }
        self.update_details(rules);
    }
}

impl Character {
    /// Files used to hold listed things by name, in whatever language it was, and the player's
    /// own text without a mark: what is an id or a name becomes the id, all else own text.
    /// For a file just read; does nothing to what is stored right already.
    pub fn update_choices(&mut self, rules: &Rules) {
        for pick in &mut self.knowledge {
            pick.update_choices(rules);
        }
        for pick in &mut self.qualities {
            pick.update_choices(rules);
        }
        for contact in &mut self.contacts {
            contact.update_role(rules);
        }
        self.update_details(rules);
        if let Some(career) = &mut self.career {
            career.created.update_choices(rules);
            let advances = career.log.iter_mut().filter_map(|e| e.advance.as_mut());
            advances.for_each(|advance| advance.update_choices(rules));
        }
    }
}

#[cfg(test)]
mod tests;
