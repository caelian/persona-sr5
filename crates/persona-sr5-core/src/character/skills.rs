use super::*;

impl Character {
    /// The free rating if `id` is one of the Priority option's free skills, else 0.
    pub fn free_skill_rating(&self, rules: &Rules, id: &SkillId) -> u8 {
        let free = self
            .magic
            .as_ref()
            .is_some_and(|m| m.free_skills.iter().any(|s| s == id));
        let choice = self
            .magic_option(rules)
            .and_then(|o| o.free_skills.as_ref());
        choice.filter(|_| free).map_or(0, |c| c.rating)
    }

    /// Whether `id` can join the free skills: the option has room left, and the
    /// skill passes its filter, is available to the magic type and not chosen yet.
    pub fn free_skill_allowed(&self, rules: &Rules, id: &SkillId) -> bool {
        let (Some(magic), Some(choice), Some(skill)) = (
            &self.magic,
            self.magic_option(rules)
                .and_then(|o| o.free_skills.as_ref()),
            rules.skills.iter().find(|s| s.id == *id),
        ) else {
            return false;
        };
        magic.free_skills.len() < usize::from(choice.count)
            && !magic.free_skills.iter().any(|s| s == id)
            && choice.allows(skill)
            && self.skill_available(rules, skill)
    }

    /// Whether the character may have the skill: its `requires` and no quality
    /// forbidding it.
    pub fn skill_available(&self, rules: &Rules, skill: &Skill) -> bool {
        self.meets_requires(rules, skill.requires.as_ref())
            && self.forbidden_by(rules, skill).is_none()
    }

    /// `skill_available` by id; false for an unknown id.
    pub fn skill_id_available(&self, rules: &Rules, id: &SkillId) -> bool {
        let skill = rules.skills.iter().find(|s| s.id == *id);
        skill.is_some_and(|s| self.skill_available(rules, s))
    }

    /// The quality with an effect `hit` is true for.
    fn quality_with<'a>(
        &'a self,
        rules: &'a Rules,
        hit: impl Fn(&Effect, Source) -> bool,
    ) -> Option<&'a str> {
        let mut by = None;
        self.each_effect(rules, |effect, pick| {
            if hit(effect, pick) {
                by = Some(pick.name());
            }
        });
        by
    }

    /// The quality whose `forbid-skills` covers the skill.
    pub(super) fn forbidden_by<'a>(&'a self, rules: &'a Rules, skill: &Skill) -> Option<&'a str> {
        self.quality_with(
            rules,
            |e, pick| matches!(e, Effect::ForbidSkills(set) if covers(set, pick, skill)),
        )
    }

    /// The quality whose `forbid-groups` covers a member of the group, or whose
    /// `forbid-skills` covers one.
    pub(super) fn group_forbidden_by<'a>(
        &'a self,
        rules: &'a Rules,
        group: &str,
    ) -> Option<&'a str> {
        self.quality_with(rules, |e, pick| {
            matches!(e, Effect::ForbidGroups(set)
                if rules.members(group).any(|s| covers(set, pick, s)))
        })
        .or_else(|| {
            rules
                .members(group)
                .find_map(|s| self.forbidden_by(rules, s))
        })
    }

    /// Whether the character may learn the skill group as a group.
    pub fn group_available(&self, rules: &Rules, group: &str) -> bool {
        self.group_forbidden_by(rules, group).is_none()
    }

    /// Whether a quality makes the skill unaware: no defaulting while unrated.
    pub(super) fn unaware(&self, rules: &Rules, skill: &Skill) -> bool {
        self.quality_with(
            rules,
            |e, pick| matches!(e, Effect::Unaware(set) if covers(set, pick, skill)),
        )
        .is_some()
    }

    /// The free rating if `group` is the aspected magician's aspect and the
    /// option gives it (checklist Core p.101), else 0.
    pub fn free_group_rating(&self, rules: &Rules, group: &str) -> u8 {
        let aspect = self
            .magic
            .as_ref()
            .is_some_and(|m| m.aspect.as_deref() == Some(group));
        let choice = self
            .magic_option(rules)
            .and_then(|o| o.free_skill_groups.as_ref());
        choice
            .filter(|c| aspect && c.groups.iter().any(|g| g == group))
            .map_or(0, |c| c.rating)
    }

    /// Bought with group points or free from the magic priority, whichever is higher.
    pub fn group_rating(&self, rules: &Rules, group: &str) -> u8 {
        let bought = self.skill_groups.get(group).copied().unwrap_or(0);
        bought.max(self.free_group_rating(rules, group))
    }

    /// Lists the members of rated groups on their own, at the ratings they have.
    pub(crate) fn split_groups(&mut self, rules: &Rules) {
        for skill in &rules.skills {
            let listed = |p: &SkillPick| p.id == skill.id && p.detail.is_none();
            let rating = skill
                .group
                .as_ref()
                .map_or(0, |g| self.group_rating(rules, g));
            if rating > 0 && !self.skills.iter().any(listed) {
                self.skills.push(SkillPick {
                    id: skill.id.clone(),
                    rating,
                    ..SkillPick::default()
                });
            }
        }
        self.skill_groups.clear();
    }

    /// Whether the ratings alone tell what is a group, see [`Character::settle_groups`].
    pub(crate) fn groups_by_rating(&self) -> bool {
        self.career.is_none() && matches!(self.creation, Creation::PointBuy { .. })
    }

    /// In point-buy the ratings alone tell what was bought as a group: whatever is cheapest,
    /// however the player got there (ruling, user 2026-12-26). With the other methods the
    /// player says where group points go, and in play nothing is split again.
    pub fn settle_groups(&mut self, rules: &Rules) {
        if !self.groups_by_rating() {
            return;
        }
        self.split_groups(rules);
        for group in &rules.skill_groups {
            let (rating, _) = self.cheapest_group(rules, &group.id);
            if rating == 0 {
                continue;
            }
            self.skill_groups.insert(group.id.clone(), rating);
            let member = |id: &SkillId| rules.members(&group.id).any(|s| s.id == *id);
            self.skills.retain(|p| {
                p.rating != rating
                    || p.detail.is_some()
                    || p.specialization_count() > 0
                    || !member(&p.id)
            });
        }
    }

    /// Group ratings count for members that are not listed.
    pub fn skill_rating(&self, rules: &Rules, id: &SkillId, detail: Option<&Picked>) -> u8 {
        if let Some(pick) = self
            .skills
            .iter()
            .find(|p| p.id == *id && p.detail.as_ref() == detail)
        {
            return pick.rating;
        }
        rules
            .skills
            .iter()
            .find(|s| s.id == *id)
            .and_then(|s| s.group.as_ref())
            .map_or(0, |g| self.group_rating(rules, g))
    }

    /// What the character has the skill for, `None` where it needs no detail; learned or by
    /// an activesoft.
    pub fn skill_details(&self, rules: &Rules, skill: &Skill) -> Vec<Option<Picked>> {
        let picked = self.skills.iter().filter(|p| p.id == skill.id);
        let picked = picked.map(|p| &p.detail);
        let softs = self.activesofts(rules).into_iter();
        let softs = softs.filter(|p| p.skill.as_ref() == Some(&skill.id));
        let mut details: Vec<_> = (!skill.specific).then_some(None).into_iter().collect();
        for detail in picked.chain(softs.map(|p| &p.detail)) {
            if detail.is_some() && !details.contains(detail) {
                details.push(detail.clone());
            }
        }
        details
    }

    /// Free native languages: the creation base plus quality effects.
    pub fn native_languages_max(&self, rules: &Rules) -> u8 {
        self.stat(
            rules,
            rules.creation.native_languages,
            Stat::NativeLanguages,
        )
    }

    /// A native language has no rating and counts as 0.
    pub fn rating_of(&self, rules: &Rules, key: SkillKey) -> u8 {
        match key {
            SkillKey::Active(id, detail) => self.skill_rating(rules, id, detail),
            SkillKey::Knowledge(name) => self
                .knowledge
                .iter()
                .find(|k| k.name == *name)
                .and_then(|k| k.rating)
                .unwrap_or(0),
        }
    }

    /// The highest rating a skill group may have.
    pub(crate) fn group_max(&self, rules: &Rules) -> u8 {
        match self.career {
            Some(_) => rules.creation.skill_max_in_play,
            None => rules.creation.active_skill_max,
        }
    }

    /// The highest rating the skill may have.
    pub fn skill_max(&self, rules: &Rules, key: SkillKey) -> u8 {
        let base = match key {
            _ if self.career.is_some() => rules.creation.skill_max_in_play,
            SkillKey::Active(..) => rules.creation.active_skill_max,
            SkillKey::Knowledge(_) => rules.creation.knowledge_skill_max,
        };
        let bonus = self.modifier(rules, |stat, pick| {
            i32::from(match stat {
                Stat::SkillMax(SkillRef::Chosen) => pick.skill_key() == Some(key),
                Stat::SkillMax(SkillRef::Id(id)) => {
                    matches!(key, SkillKey::Active(skill, _) if skill == id)
                }
                _ => false,
            })
        });
        (i32::from(base) + bonus).clamp(0, 255) as u8
    }
}

/// Whether the effect's skill set, read for the pick it comes from, holds the skill.
pub(super) fn covers(set: &SkillSet, pick: Source, skill: &Skill) -> bool {
    match set {
        SkillSet::Group(SkillRef::Id(id)) => skill.group.as_ref() == Some(id),
        SkillSet::Group(SkillRef::Chosen) => {
            skill.group.is_some() && skill.group.as_deref() == pick.group()
        }
        SkillSet::Category(c) => *c == skill.category,
        SkillSet::Knowledge(_) | SkillSet::Reading => false,
        SkillSet::All => true,
        SkillSet::Skill(id) => skill.id == *id,
    }
}

/// The same for a knowledge skill or language.
pub(super) fn covers_knowledge(set: &SkillSet, pick: &KnowledgePick) -> bool {
    match set {
        SkillSet::Knowledge(kinds) => kinds.contains(&pick.kind),
        SkillSet::Reading => pick.needs_reading,
        SkillSet::All => true,
        SkillSet::Group(_) | SkillSet::Category(_) | SkillSet::Skill(_) => false,
    }
}
