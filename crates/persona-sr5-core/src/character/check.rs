use super::*;
use crate::names::{contact_label, listed_specialization, picked_name};

impl Character {
    /// Unknown ids and malformed picks. Budgets and rating limits are not checked here.
    pub fn check(&self, rules: &Rules) -> Vec<Problem> {
        let mut errors = Vec::new();
        let choices = self.rule_choices(rules).err();
        errors.add_all(Area::Rules, choices.unwrap_or_default());
        if rules.metatype(&self.metatype).is_none() {
            errors.add(
                Area::Creation,
                tr!("unknown metatype `{metatype}`", metatype = self.metatype),
            );
        }
        self.check_magic_type(rules, &mut errors);
        self.check_free_skills(rules, &mut errors);
        if let Some(magic) = &self.magic {
            self.check_spells(rules, magic, &mut errors);
            self.check_initiations(rules, &mut errors);
            self.check_resonance(rules, magic, &mut errors);
            self.check_powers(rules, magic, &mut errors);
        }
        self.check_given_powers(rules, &mut errors);
        self.check_attributes(rules, &mut errors);
        self.check_skills(rules, &mut errors);
        self.check_knowledge(rules, &mut errors);
        self.check_contacts(rules, &mut errors);
        self.check_qualities(rules, &mut errors);
        let gear = self.gear.iter().flat_map(|p| p.problems(rules, None));
        errors.extend(gear);
        errors.extend(self.granted_gear_problems(rules));
        let homes = self.lifestyles.iter();
        let homes = homes.flat_map(|p| self.home_problems(rules, p));
        errors.add_all(Area::Lifestyle, homes);
        errors.extend(self.implant_problems(rules));
        errors.extend(self.book_problems(rules));
        errors
    }

    /// Whether the creation method gives points for ranks.
    fn has_points(&self) -> bool {
        !matches!(self.creation, Creation::PointBuy { .. })
    }

    /// The magic type with its aspect, attribute and tradition.
    fn check_magic_type(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        match &self.magic {
            None => {
                let start = self.magic_start(rules).map(|(a, _)| a);
                if let Some(a) = start.filter(|a| !self.attributes.contains_key(a)) {
                    errors.add(
                        Area::Attributes,
                        tr!("{attribute}: missing", attribute = attribute_name(a)),
                    );
                }
                for attribute in self.attributes.keys().chain(self.attribute_points.keys()) {
                    if matches!(attribute, Attribute::Magic | Attribute::Resonance)
                        && start != Some(*attribute)
                    {
                        errors.add(
                            Area::Attributes,
                            tr!(
                                "{attribute}: needs a magic type",
                                attribute = attribute_name(*attribute)
                            ),
                        );
                    }
                }
            }
            Some(magic) => match rules.magic_types.iter().find(|t| t.id == magic.kind) {
                None => errors.add(
                    Area::Creation,
                    tr!("unknown magic type `{kind}`", kind = magic.kind),
                ),
                Some(kind) => {
                    let name = tr!("magic type `{id}`", id = kind.id);
                    match &magic.aspect {
                        None if !kind.aspects.is_empty() => {
                            errors.add(Area::Creation, tr!("{name}: needs an aspect", name));
                        }
                        Some(a) if !kind.aspects.contains(a) => {
                            errors.add(
                                Area::Creation,
                                tr!("{name}: cannot take aspect `{aspect}`", name, aspect = a),
                            );
                        }
                        _ => {}
                    }
                    if !self.attributes.contains_key(&kind.attribute) {
                        errors.add(
                            Area::Attributes,
                            tr!(
                                "{attribute}: missing",
                                attribute = attribute_name(kind.attribute)
                            ),
                        );
                    }
                    for other in [Attribute::Magic, Attribute::Resonance] {
                        if other != kind.attribute
                            && (self.attributes.contains_key(&other)
                                || self.attribute_points.contains_key(&other))
                        {
                            errors.add(
                                Area::Attributes,
                                tr!(
                                    "{attribute}: not with {name}",
                                    attribute = attribute_name(other),
                                    name
                                ),
                            );
                        }
                    }
                    if let Some(t) = &magic.tradition
                        && !rules.traditions.iter().any(|r| r.id == *t)
                    {
                        errors.add(Area::Magic, tr!("unknown tradition `{id}`", id = t));
                    }
                    if !self.has_points() && !magic.free_skills.is_empty() {
                        errors.add(
                            Area::FreeSkills,
                            tr!("{name}: free skills need priority or sum-to-ten", name),
                        );
                    }
                }
            },
        }
    }

    /// The free skills of the magic type's priority.
    fn check_free_skills(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        // Distinct (ruling A3).
        let free_skills = self.magic.as_ref().map_or(&[][..], |m| &m.free_skills);
        for (i, id) in free_skills.iter().enumerate() {
            let name = tr!("free skill `{id}`", id);
            if !rules.skills.iter().any(|s| s.id == *id) {
                errors.add(Area::FreeSkills, tr!("unknown {name}", name));
            } else if free_skills[..i].contains(id) {
                errors.add(Area::FreeSkills, tr!("{name}: listed twice", name));
            } else if self.skills.iter().filter(|p| p.id == *id).count() != 1 {
                errors.add(
                    Area::FreeSkills,
                    tr!("{name}: needs exactly one [[skill]] entry", name),
                );
            }
        }
    }

    /// Spells, preparations, rituals and techniques.
    fn check_spells(&self, rules: &Rules, magic: &Magic, errors: &mut Vec<Problem>) {
        for (list, picks) in [
            (tr!("spell"), &magic.spells),
            (tr!("preparation"), &magic.preparations),
        ] {
            for (i, pick) in picks.iter().enumerate() {
                let name = format!("{list} `{}`", pick.id);
                let Some(spell) = rules.spells.iter().find(|s| s.id == pick.id) else {
                    errors.add(Area::Magic, tr!("unknown {name}", name));
                    continue;
                };
                if picks[..i].contains(pick) {
                    errors.add(Area::Magic, tr!("{name}: listed twice", name));
                }
                // Core p.287-288 / GRW p.281, p.293.
                if let Some(problem) =
                    version_problem(rules, spell.version, pick.attribute, &pick.detail)
                {
                    errors.add(Area::Magic, format!("{name}: {problem}"));
                }
            }
        }
        let given = self.given_rituals(rules);
        for (i, pick) in magic.rituals.iter().enumerate() {
            let name = tr!("ritual `{id}`", id = pick.id);
            let Some(ritual) = rules.rituals.iter().find(|r| r.id == pick.id) else {
                errors.add(Area::Magic, tr!("unknown {name}", name));
                continue;
            };
            if magic.rituals[..i].contains(pick) || given.contains(pick) {
                errors.add(Area::Magic, tr!("{name}: listed twice", name));
            }
            if let Some(problem) = version_problem(rules, ritual.version, None, &pick.detail) {
                errors.add(Area::Magic, format!("{name}: {problem}"));
            }
        }
        for (list, picks, techniques) in [
            (tr!("enchantment"), &magic.enchantments, &rules.enchantments),
            (tr!("enhancement"), &magic.enhancements, &rules.enhancements),
        ] {
            for (i, id) in picks.iter().enumerate() {
                let name = format!("{list} `{id}`");
                if !techniques.iter().any(|t| t.id == *id) {
                    errors.add(Area::Magic, tr!("unknown {name}", name));
                } else if picks[..i].contains(id) {
                    errors.add(Area::Magic, tr!("{name}: listed twice", name));
                }
            }
        }
    }

    /// Complex forms and sprites.
    fn check_resonance(&self, rules: &Rules, magic: &Magic, errors: &mut Vec<Problem>) {
        for (i, pick) in magic.complex_forms.iter().enumerate() {
            let name = tr!("complex form `{id}`", id = pick.id);
            let Some(form) = rules.complex_forms.iter().find(|f| f.id == pick.id) else {
                errors.add(Area::Resonance, tr!("unknown {name}", name));
                continue;
            };
            if magic.complex_forms[..i].contains(pick) {
                errors.add(Area::Resonance, tr!("{name}: listed twice", name));
            }
            match (form.per_matrix_attribute, pick.matrix_attribute) {
                (true, None) => errors.add(
                    Area::Resonance,
                    tr!("{name}: needs a `matrix-attribute`", name),
                ),
                (false, Some(_)) => {
                    errors.add(Area::Resonance, tr!("{name}: takes no version", name))
                }
                _ => {}
            }
        }
        for pick in &magic.sprites {
            let name = tr!("sprite `{id}`", id = pick.id);
            if pick.sprite(rules).is_none() {
                errors.add(Area::Resonance, tr!("unknown {name}", name));
            }
            if pick.tasks == 0 {
                errors.add(
                    Area::Resonance,
                    tr!("{name}: needs at least one task", name),
                );
            }
        }
    }

    /// Adept powers.
    fn check_powers(&self, rules: &Rules, magic: &Magic, errors: &mut Vec<Problem>) {
        for (i, pick) in magic.powers.iter().enumerate() {
            let name = tr!("power `{id}`", id = pick.id);
            let Some(power) = pick.power(rules) else {
                errors.add(Area::Powers, tr!("unknown {name}", name));
                continue;
            };
            if magic.powers[..i]
                .iter()
                .any(|p| p.clashes(pick, power.per_level.is_some()))
            {
                errors.add(Area::Powers, tr!("{name}: listed twice", name));
            }
            let problems = power_problems(rules, power, pick).into_iter();
            errors.add_all(Area::Powers, problems.map(|p| format!("{name}: {p}")));
        }
    }

    /// Free powers that nothing gives, and Way discounts.
    fn check_given_powers(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        for pick in self.mentor_powers(rules).0 {
            errors.add(
                Area::Powers,
                tr!(
                    "power `{id}`: not a free power of the mentor or tradition",
                    id = pick.id
                ),
            );
        }
        let powers = self.magic.iter().flat_map(|m| &m.powers);
        for pick in powers.filter(|p| p.way) {
            if let Some(problem) = self.way_discount_problem(rules, pick) {
                errors.add(
                    Area::Powers,
                    tr!(
                        "power `{id}`: Way discount: {problem}",
                        id = pick.id,
                        problem
                    ),
                );
            }
        }
    }

    /// Ratings below the minimum, and the points spent on them.
    fn check_attributes(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        if let Some((attribute, start)) = self.magic_start(rules) {
            let rating = self.attributes.get(&attribute).copied().unwrap_or(0);
            let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
            if points > rating.saturating_sub(start) {
                errors.add(
                    Area::Attributes,
                    tr!(
                        "{attribute}: more points than ranks above the starting rating",
                        attribute = attribute_name(attribute)
                    ),
                );
            }
        }
        if let Some(metatype) = rules.metatype(&self.metatype) {
            for attribute in NATURAL {
                let range = metatype.attributes.get(attribute).unwrap();
                let Some(&rating) = self.attributes.get(&attribute) else {
                    errors.add(
                        Area::Attributes,
                        tr!(
                            "{attribute}: missing",
                            attribute = attribute_name(attribute)
                        ),
                    );
                    continue;
                };
                if rating < range.min {
                    errors.add(
                        Area::Attributes,
                        tr!(
                            "{attribute}: below metatype minimum {min}",
                            attribute = attribute_name(attribute),
                            min = range.min
                        ),
                    );
                }
                let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
                if points > rating.saturating_sub(range.min) {
                    errors.add(
                        Area::Attributes,
                        tr!(
                            "{attribute}: more points than ranks above minimum",
                            attribute = attribute_name(attribute)
                        ),
                    );
                }
            }
        }
        if !self.has_points() && !self.attribute_points.is_empty() {
            errors.add(Area::Attributes, points_error("attribute-points"));
        }
    }

    /// Skills and skill groups.
    fn check_skills(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        for (id, &rating) in &self.skill_groups {
            if !rules.skill_groups.iter().any(|g| g.id == *id) {
                errors.add(Area::Skills, tr!("unknown skill group `{id}`", id));
            }
            let free = self.free_group_rating(rules, id);
            if rating < free {
                errors.add(
                    Area::Skills,
                    tr!("skill group `{id}`: below its free rating {free}", id, free),
                );
            }
        }
        for (i, pick) in self.skills.iter().enumerate() {
            let name = pick.label();
            let Some(skill) = rules.skills.iter().find(|s| s.id == pick.id) else {
                errors.add(Area::Skills, tr!("unknown {name}", name));
                continue;
            };
            if self.skills[..i]
                .iter()
                .any(|p| p.id == pick.id && p.detail == pick.detail)
            {
                errors.add(Area::Skills, tr!("{name}: listed twice", name));
            }
            if skill.specific != pick.detail.is_some() {
                errors.add(
                    Area::Skills,
                    if skill.specific {
                        tr!("{name}: needs a detail", name)
                    } else {
                        tr!("{name}: takes no detail", name)
                    },
                );
            }
            if let Some(id) = unknown_detail(&rules.exotic_uses(&pick.id), pick.detail.as_ref()) {
                errors.add(Area::Skills, tr!("{name}: unknown detail `{id}`", name, id));
            }
            for s in &pick.specializations {
                if !skill.specializations.contains(s) {
                    errors.add(
                        Area::Skills,
                        tr!("{name}: unknown specialization `{id}`", name, id = s),
                    );
                }
            }
            let group = skill
                .group
                .as_ref()
                .map_or(0, |g| self.group_rating(rules, g));
            if pick.rating < group {
                errors.add(
                    Area::Skills,
                    tr!("{name}: below its group rating {group}", name, group),
                );
            }
            let free = self.free_skill_rating(rules, &pick.id);
            if pick.rating < free {
                errors.add(
                    Area::Skills,
                    tr!("{name}: below its free rating {free}", name, free),
                );
            }
            if pick.points > pick.rating.saturating_sub(group.max(free)) {
                errors.add(Area::Skills, tr!("{name}: more points than ranks", name));
            }
            let specializations = pick.specialization_count();
            if usize::from(pick.specialization_points) > specializations {
                errors.add(
                    Area::Skills,
                    tr!(
                        "{name}: more specialization points than specializations",
                        name
                    ),
                );
            }
            if !self.has_points() && (pick.points > 0 || pick.specialization_points > 0) {
                errors.add(Area::Skills, points_error(&name));
            }
        }
    }

    /// Knowledge skills and languages.
    fn check_knowledge(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        for k in &self.knowledge {
            let name = picked_name(rules, Category::KnowledgeSkills, &k.name);
            let name = tr!("knowledge `{name}`", name);
            let id = k.name.id();
            if id.is_some_and(|id| rules.knowledge_skill(id).is_none()) {
                errors.add(Area::Knowledge, tr!("unknown {name}", name));
            }
            for s in &k.specializations {
                if listed_specialization(rules, id.unwrap_or(""), s).is_none() {
                    errors.add(
                        Area::Knowledge,
                        tr!("{name}: unknown specialization `{id}`", name, id = s),
                    );
                }
            }
            match (k.native, k.rating) {
                (true, _) if k.kind != KnowledgeKind::Language => {
                    errors.add(
                        Area::Knowledge,
                        tr!("{name}: only a language can be native", name),
                    );
                }
                (true, Some(_)) => errors.add(
                    Area::Knowledge,
                    tr!("{name}: a native language has no rating", name),
                ),
                (true, None) if k.points > 0 => {
                    errors.add(Area::Knowledge, tr!("{name}: more points than ranks", name))
                }
                (false, None | Some(0)) => {
                    errors.add(Area::Knowledge, tr!("{name}: needs a rating", name))
                }
                (false, Some(rating)) if k.points > rating => {
                    errors.add(Area::Knowledge, tr!("{name}: more points than ranks", name));
                }
                _ => {}
            }
            if k.native && k.specialization_count() > 0 {
                errors.add(
                    Area::Knowledge,
                    tr!("{name}: a native language has no specialization", name),
                );
            }
            if usize::from(k.specialization_points) > k.specialization_count() {
                errors.add(
                    Area::Knowledge,
                    tr!(
                        "{name}: more specialization points than specializations",
                        name
                    ),
                );
            }
        }
    }

    /// Contacts.
    fn check_contacts(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        for c in &self.contacts {
            let name = contact_label(rules, c);
            if let Some(id) = c.role.as_ref().and_then(Picked::id)
                && rules.text(Category::ContactRoles, id).is_none()
            {
                errors.add(Area::Contacts, tr!("contact: unknown role `{id}`", id));
            }
            if let Some(id) = c.organization.as_ref().and_then(Picked::id)
                && rules.organization(id).is_none()
            {
                errors.add(
                    Area::Contacts,
                    tr!("contact: unknown organization `{id}`", id),
                );
            }
            if c.connection == 0 || c.loyalty == 0 {
                errors.add(
                    Area::Contacts,
                    tr!("contact `{name}`: connection and loyalty start at 1", name),
                );
            }
        }
    }

    /// Qualities with all that is chosen for them.
    fn check_qualities(&self, rules: &Rules, errors: &mut Vec<Problem>) {
        for (i, pick) in self.qualities.iter().enumerate() {
            let name = tr!("quality `{id}`", id = pick.id);
            let area = || Area::Quality(pick.id.clone());
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                errors.add(area(), tr!("unknown {name}", name));
                continue;
            };
            let twice = |other: &QualityPick| other.clashes(pick, quality.repeatable);
            if self.qualities[..i].iter().any(twice) {
                errors.add(area(), tr!("{name}: listed twice", name));
            }
            // Told once, at the pick that goes over it.
            let at_creation = quality.creation_karma_max;
            let at_creation = at_creation.filter(|_| self.career.is_none());
            if let Some(max) = at_creation.or(quality.karma_max) {
                let karma = |picks: &[QualityPick]| -> u16 {
                    let same = picks.iter().filter(|p| p.id == pick.id);
                    same.map(|p| self.quality_karma(quality, p)).sum()
                };
                if karma(&self.qualities[..i]) <= max && karma(&self.qualities[..=i]) > max {
                    errors.add(area(), tr!("{name}: at most {max} Karma in all", name, max));
                }
            }
            check_quality_rating(quality, pick, &name, errors);
            self.check_quality_mentor(rules, quality, pick, &name, errors);
            self.check_quality_skill(rules, quality, pick, &name, errors);
            self.check_quality_choices(rules, quality, pick, &name, errors);
            self.check_quality_drake(rules, quality, pick, &name, errors);
        }
    }

    /// The mentor with what is chosen for it, and the hand.
    fn check_quality_mentor(
        &self,
        rules: &Rules,
        quality: &Quality,
        pick: &QualityPick,
        name: &str,
        errors: &mut Vec<Problem>,
    ) {
        let area = || Area::Quality(pick.id.clone());
        let mentor = self.mentor(rules, pick);
        match (quality.mentor, &pick.mentor) {
            (Some(_), None) => errors.add(area(), tr!("{name}: needs a mentor", name)),
            (Some(kind), Some(id)) => match mentor {
                None => errors.add(area(), tr!("{name}: unknown mentor `{id}`", name, id)),
                Some(m) if kind == MentorKind::Animal && !m.animal => {
                    errors.add(area(), tr!("{name}: mentor `{id}` is no animal", name, id))
                }
                Some(_) => {}
            },
            (None, Some(_)) => errors.add(area(), tr!("{name}: takes no mentor", name)),
            _ => {}
        }
        let mystic = self.magic.as_ref().is_some_and(|m| m.kind == MYSTIC_ADEPT);
        let picks_side = quality.mentor.is_some() && quality.way.is_none() && mystic;
        match (picks_side, pick.side) {
            (true, None) => errors.add(area(), tr!("{name}: needs a mentor advantage side", name)),
            (false, Some(_)) => errors.add(area(), tr!("{name}: takes no side", name)),
            _ => {}
        }
        if pick.hand.is_some() && quality.repeatable != Repeatable::PerHand {
            errors.add(area(), tr!("{name}: takes no hand", name));
        }
        let sides = self.mentor_sides(rules, pick);
        let magician = sides.contains(&MentorSide::Magician);
        let alternatives = mentor.and_then(|m| m.alternatives(magician));
        match (alternatives, &pick.advantage) {
            (Some(_), None) => errors.add(area(), tr!("{name}: needs a choice of advantage", name)),
            (Some(c), Some(id)) if !c.contains_key(id) => {
                errors.add(area(), tr!("{name}: unknown advantage `{id}`", name, id))
            }
            (None, Some(_)) => {
                errors.add(area(), tr!("{name}: takes no choice of advantage", name))
            }
            _ => {}
        }
    }

    /// The skill that the quality or its mentor is for.
    fn check_quality_skill(
        &self,
        rules: &Rules,
        quality: &Quality,
        pick: &QualityPick,
        name: &str,
        errors: &mut Vec<Problem>,
    ) {
        let area = || Area::Quality(pick.id.clone());
        let mentor = self.mentor(rules, pick);
        let skill_choice = mentor.filter(|m| chooses_skill(&m.all));
        match (
            chooses_skill(&quality.effects) || skill_choice.is_some(),
            &pick.skill,
            &pick.knowledge,
        ) {
            (true, None, None) => errors.add(area(), tr!("{name}: needs a skill", name)),
            (true, Some(_), Some(_)) => errors.add(
                area(),
                tr!("{name}: names both a skill and a knowledge skill", name),
            ),
            (false, None, None) => {}
            (false, ..) => errors.add(area(), tr!("{name}: takes no skill", name)),
            (true, Some(id), None) => match rules.skills.iter().find(|s| s.id == *id) {
                None => errors.add(area(), tr!("{name}: unknown skill `{id}`", name, id)),
                Some(s) if s.specific && pick.detail.is_none() => {
                    errors.add(area(), tr!("{name}: skill `{id}` needs a detail", name, id))
                }
                Some(s) if !s.specific && pick.detail.is_some() => errors.add(
                    area(),
                    tr!("{name}: skill `{id}` takes no detail", name, id),
                ),
                Some(s) if skill_choice.is_some_and(|m| !mentor_offers_skill(m, s)) => errors.add(
                    area(),
                    tr!("{name}: the mentor does not offer skill `{id}`", name, id),
                ),
                Some(_) => {}
            },
            (true, None, Some(_)) if skill_choice.is_some() => errors.add(
                area(),
                tr!("{name}: the mentor offers no knowledge skill", name),
            ),
            (true, None, Some(known)) => {
                if !self.knowledge.iter().any(|k| k.name == *known) {
                    let known = known.stored();
                    errors.add(
                        area(),
                        tr!("{name}: no knowledge skill `{known}`", name, known),
                    );
                }
            }
        }
    }

    /// The detail, and what else the quality lets choose.
    fn check_quality_choices(
        &self,
        rules: &Rules,
        quality: &Quality,
        pick: &QualityPick,
        name: &str,
        errors: &mut Vec<Problem>,
    ) {
        let area = || Area::Quality(pick.id.clone());
        if let Some(id) = pick.unknown_detail(rules) {
            errors.add(area(), tr!("{name}: unknown detail `{id}`", name, id));
        }
        if let Some(id) = pick.unknown_choice(rules) {
            errors.add(area(), tr!("{name}: unknown choice `{id}`", name, id));
        }
        match (chooses_group(&quality.effects), &pick.group) {
            (true, None) => errors.add(area(), tr!("{name}: needs a skill group", name)),
            (false, Some(_)) => errors.add(area(), tr!("{name}: takes no skill group", name)),
            (true, Some(id)) if !rules.skill_groups.iter().any(|g| g.id == *id) => {
                errors.add(area(), tr!("{name}: unknown skill group `{id}`", name, id))
            }
            _ => {}
        }
        match (chooses_matrix_action(&quality.effects), &pick.matrix_action) {
            (true, None) => errors.add(area(), tr!("{name}: needs a Matrix action", name)),
            (false, Some(_)) => errors.add(area(), tr!("{name}: takes no Matrix action", name)),
            // Core p.72 + p.80 / GRW p.85 + p.92: only actions with a test.
            (true, Some(id)) => match rules.matrix_actions.iter().find(|a| a.id == *id) {
                None => errors.add(
                    area(),
                    tr!("{name}: unknown Matrix action `{id}`", name, id),
                ),
                Some(a) if a.test.is_none() => errors.add(
                    area(),
                    tr!("{name}: Matrix action `{id}` has no test", name, id),
                ),
                Some(_) => {}
            },
            (false, None) => {}
        }
        match (chooses_spirit(&quality.effects), &pick.spirit) {
            (true, None) => errors.add(area(), tr!("{name}: needs a spirit type", name)),
            (false, Some(_)) => errors.add(area(), tr!("{name}: takes no spirit type", name)),
            (true, Some(id)) if !rules.spirits.iter().any(|s| s.id == *id) => {
                errors.add(area(), tr!("{name}: unknown spirit type `{id}`", name, id))
            }
            _ => {}
        }
        if chooses_dependency(&quality.effects) {
            if pick.depends(rules).is_none() {
                let problem = tr!(
                    "{name}: needs a `dependency`, as `detail` names nothing with a known one",
                    name
                );
                errors.add(area(), problem);
            }
            if pick.dependency.is_some() && pick.dependency != pick.depends(rules) {
                errors.add(
                    area(),
                    tr!("{name}: `detail` has another `dependency`", name),
                );
            }
        } else if pick.dependency.is_some() {
            errors.add(area(), tr!("{name}: takes no dependency", name));
        }
    }

    /// The drake that the quality makes of the character.
    fn check_quality_drake(
        &self,
        rules: &Rules,
        quality: &Quality,
        pick: &QualityPick,
        name: &str,
        errors: &mut Vec<Problem>,
    ) {
        match (&quality.drake, &pick.drake_type) {
            (Some(_), None) => errors.add(Area::Drake, tr!("{name}: needs a drake type", name)),
            (None, Some(_)) => errors.add(Area::Drake, tr!("{name}: takes no drake type", name)),
            (Some(_), Some(id)) if !rules.drake_types.iter().any(|d| d.id == *id) => errors.add(
                Area::Drake,
                tr!("{name}: unknown drake type `{id}`", name, id),
            ),
            _ => {}
        }
        if quality.drake.is_some() {
            self.drake_pick_problems(rules, pick, name, errors);
        } else if pick.element.is_some() || !pick.drake_powers.is_empty() {
            errors.add(
                Area::Drake,
                tr!("{name}: takes no element or drake powers", name),
            );
        }
        let owed_max = quality.drake.as_ref().and(quality.karma).unwrap_or(0);
        if u16::from(pick.owed) > owed_max {
            errors.add(
                Area::Drake,
                tr!(
                    "{name}: owes {owed} Karma, at most {max}",
                    name,
                    owed = pick.owed,
                    max = owed_max
                ),
            );
        }
    }

    fn drake_pick_problems(
        &self,
        rules: &Rules,
        pick: &QualityPick,
        name: &str,
        errors: &mut Vec<Problem>,
    ) {
        if let Some(id) = &pick.element
            && !rules.elements.iter().any(|e| e.id == *id)
        {
            errors.add(Area::Drake, tr!("{name}: unknown element `{id}`", name, id));
        }
        let kind = self.drake_type(rules);
        for (id, &times) in &pick.drake_powers {
            let Some(power) = rules.drake_powers.iter().find(|p| p.id == *id) else {
                errors.add(
                    Area::Drake,
                    tr!("{name}: unknown drake power `{id}`", name, id),
                );
                continue;
            };
            let max = self.drake_power_max(rules, power);
            if times == 0 || times > max {
                errors.add(
                    Area::Drake,
                    tr!(
                        "{name}: drake power `{id}` {times} times, from 1 to {max}",
                        name,
                        id,
                        times,
                        max
                    ),
                );
            }
            // An unknown type is reported on its own.
            if let Some(problem) = kind.and_then(|k| power.purchase_problem(k)) {
                errors.add(Area::Drake, format!("{name}: {problem}"));
            }
        }
    }

    /// Unknown or translated ids among the allowed books, and picks of entries no allowed book has.
    fn book_problems(&self, rules: &Rules) -> Vec<Problem> {
        let mut errors = Vec::new();
        for id in self.rules.allowed_books() {
            match rules.books.iter().find(|b| b.id == *id) {
                None => errors.add(Area::Rules, tr!("unknown book `{id}`", id)),
                Some(b) if b.translation_of.is_some() => {
                    let original = rules.original_book(id);
                    errors.add(
                        Area::Rules,
                        tr!(
                            "book `{id}`: a translation, list `{original}`",
                            id,
                            original
                        ),
                    );
                }
                Some(_) => {}
            }
        }
        let magic = self.magic.as_ref();
        let foci = self.gear.iter().flat_map(GearPick::all);
        let powers = || {
            let own = magic.into_iter().flat_map(|m| &m.powers);
            let items = self.gear.iter().flat_map(GearPick::all);
            own.chain(items.filter_map(|p| p.power.as_ref()))
        };
        let grades_with = |category: Category| {
            let given = self.initiations().iter();
            let given = given.filter(|i| i.category() == category);
            given.map(|i| &*i.metamagic).collect()
        };
        let picks: [(Area, Category, &str, Vec<&str>); 26] = [
            (
                Area::Creation,
                Category::Metatypes,
                tr!("metatype"),
                vec![&self.metatype],
            ),
            (
                Area::Creation,
                Category::MagicTypes,
                tr!("magic type"),
                magic.map(|m| &*m.kind).into_iter().collect(),
            ),
            (
                Area::Magic,
                Category::Traditions,
                tr!("tradition"),
                magic
                    .and_then(|m| m.tradition.as_ref())
                    .into_iter()
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Skills,
                Category::SkillGroups,
                tr!("skill group"),
                self.skill_groups.keys().map(String::as_str).collect(),
            ),
            (
                Area::Skills,
                Category::Skills,
                tr!("skill"),
                self.skills.iter().map(|p| &*p.id).collect(),
            ),
            (
                Area::Qualities,
                Category::Qualities,
                tr!("quality"),
                self.qualities.iter().map(|p| &*p.id).collect(),
            ),
            (
                Area::Magic,
                Category::MentorSpirits,
                tr!("mentor"),
                self.qualities
                    .iter()
                    .filter_map(|p| p.mentor.as_ref())
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Magic,
                Category::Spirits,
                tr!("spirit type"),
                self.qualities
                    .iter()
                    .filter_map(|p| p.spirit.as_ref())
                    .chain(foci.filter_map(|p| p.spirit.as_ref()))
                    .chain(
                        magic
                            .into_iter()
                            .flat_map(|m| &m.rituals)
                            .filter_map(|p| ritual_spirit(rules, p)),
                    )
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Drake,
                Category::DrakeTypes,
                tr!("drake type"),
                self.qualities
                    .iter()
                    .filter_map(|p| p.drake_type.as_ref())
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Drake,
                Category::DrakePowers,
                tr!("drake power"),
                self.qualities
                    .iter()
                    .flat_map(|p| p.drake_powers.keys())
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Qualities,
                Category::MatrixActions,
                tr!("matrix action"),
                self.qualities
                    .iter()
                    .filter_map(|p| p.matrix_action.as_ref())
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Magic,
                Category::Spells,
                tr!("spell"),
                magic.map_or(vec![], |m| {
                    m.spells
                        .iter()
                        .chain(&m.preparations)
                        .map(|p| &*p.id)
                        .collect()
                }),
            ),
            (
                Area::Magic,
                Category::Rituals,
                tr!("ritual"),
                magic.map_or(vec![], |m| m.rituals.iter().map(|p| &*p.id).collect()),
            ),
            (
                Area::Magic,
                Category::Metamagics,
                tr!("metamagic"),
                grades_with(Category::Metamagics),
            ),
            (
                Area::Resonance,
                Category::Echoes,
                tr!("echo"),
                grades_with(Category::Echoes),
            ),
            (
                Area::Magic,
                Category::Enchantments,
                tr!("enchantment"),
                magic.map_or(vec![], |m| {
                    m.enchantments.iter().map(String::as_str).collect()
                }),
            ),
            (
                Area::Magic,
                Category::Enhancements,
                tr!("enhancement"),
                magic.map_or(vec![], |m| {
                    m.enhancements.iter().map(String::as_str).collect()
                }),
            ),
            (
                Area::Powers,
                Category::AdeptPowers,
                tr!("power"),
                powers().map(|p| &*p.id).collect(),
            ),
            (
                Area::Powers,
                Category::Elements,
                tr!("element"),
                powers()
                    .filter_map(|p| p.element.as_ref())
                    .chain(self.qualities.iter().filter_map(|p| p.element.as_ref()))
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Resonance,
                Category::ComplexForms,
                tr!("complex form"),
                magic.map_or(vec![], |m| m.complex_forms.iter().map(|p| &*p.id).collect()),
            ),
            (
                Area::Resonance,
                Category::Sprites,
                tr!("sprite"),
                magic.map_or(vec![], |m| m.sprites.iter().map(|p| &*p.id).collect()),
            ),
            (
                Area::Gear,
                Category::Gear,
                tr!("gear"),
                self.gear
                    .iter()
                    .flat_map(GearPick::all)
                    .map(|p| &*p.id)
                    .collect(),
            ),
            (
                Area::Lifestyle,
                Category::Lifestyles,
                tr!("lifestyle"),
                self.lifestyles.iter().map(|p| &*p.id).collect(),
            ),
            (
                Area::Lifestyle,
                Category::LifestyleOptions,
                tr!("lifestyle option"),
                self.lifestyles
                    .iter()
                    .flat_map(LifestylePick::all_options)
                    .map(String::as_str)
                    .collect(),
            ),
            (
                Area::Lifestyle,
                Category::Entertainments,
                tr!("entertainment"),
                self.lifestyles
                    .iter()
                    .flat_map(|p| &p.entertainments)
                    .map(|e| &*e.id)
                    .collect(),
            ),
            (
                Area::Contacts,
                Category::Organizations,
                tr!("organization"),
                self.contacts
                    .iter()
                    .filter_map(|c| match &c.organization {
                        Some(Picked::Listed(id)) => Some(id),
                        _ => None,
                    })
                    .map(String::as_str)
                    .collect(),
            ),
        ];
        for (area, category, name, ids) in picks {
            for id in ids {
                // Unknown ids (no text) are reported above.
                let known = rules.text(category, id).is_some();
                if known && !rules.entry_allowed(category, id, |b| self.rules.allows(b)) {
                    let area = match area {
                        Area::Qualities if category == Category::Qualities => {
                            Area::Quality(id.into())
                        }
                        Area::Gear => Area::Item(id.to_owned()),
                        _ => area.clone(),
                    };
                    errors.add(
                        area,
                        tr!("{name} `{id}`: not in the allowed books", name, id),
                    );
                }
            }
        }
        for pick in &self.qualities {
            let quality = rules.qualities.iter().find(|q| q.id == pick.id);
            let chosen = quality
                .into_iter()
                .flat_map(|q| q.chosen_options(&pick.parts));
            for option in chosen.filter(|o| !o.allowed(&self.rules)) {
                let name = tr!("quality `{id}`", id = pick.id);
                let part = &option.id;
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!("{name}, `{part}`: not in the allowed books", name, part),
                );
            }
        }
        errors
    }
}

/// What is wrong with the pick's level or choice.
pub(super) fn power_problems(rules: &Rules, power: &AdeptPower, pick: &PowerPick) -> Vec<String> {
    let mut problems = Vec::new();
    match (pick.level, power.cost.is_some(), power.level_cap()) {
        (None, true, _) => {}
        (Some(_), true, _) => problems.push(tr!("takes no level").to_owned()),
        (Some(level), false, None) if level > 0 => {}
        (Some(level), false, Some(n)) if (1..=n).contains(&level) => {}
        (_, false, None) => problems.push(tr!("needs a level").to_owned()),
        (_, false, Some(n)) => problems.push(tr!("needs a level from 1 to {max}", max = n)),
    }
    let given = [
        (PowerChoice::Attribute, pick.attribute.is_some()),
        (PowerChoice::Skill, pick.skill.is_some()),
        (PowerChoice::Limit, pick.limit.is_some()),
        (PowerChoice::Element, pick.element.is_some()),
        (
            PowerChoice::Detail,
            pick.detail.is_some() && pick.skill.is_none(),
        ),
    ];
    let only_wanted = given
        .iter()
        .all(|&(c, set)| set == (power.choice == Some(c)));
    let message = match power.choice {
        None => tr!("takes no choice"),
        // Core p.309 / GRW p.308-309.
        Some(PowerChoice::Attribute) => tr!("needs a Physical `attribute`"),
        Some(PowerChoice::Skill) => tr!("needs a `skill`"),
        Some(PowerChoice::Limit) => tr!("needs a `limit`"),
        Some(PowerChoice::Element) => tr!("needs an `element`"),
        Some(PowerChoice::Detail) => tr!("needs a `detail`"),
    };
    let physical = AttributeKind::Physical.attributes();
    let bad_attribute = pick.attribute.is_some_and(|a| !physical.contains(&a));
    let blank = pick.skill.is_none()
        && pick
            .detail
            .as_ref()
            .is_some_and(|d| d.stored().trim().is_empty());
    let problem = if !only_wanted || bad_attribute || blank {
        Some(message.to_owned())
    } else {
        let skill = pick.skill.as_ref();
        skill
            .and_then(|id| power_skill_problem(rules, power, id, pick.detail.as_ref()))
            .or_else(|| {
                Some(tr!(
                    "unknown detail `{id}`",
                    id = pick.unknown_detail(rules)?
                ))
            })
            .or_else(|| {
                let id = pick.element.as_ref()?;
                match rules.elements.iter().find(|e| e.id == *id) {
                    None => Some(tr!("unknown element `{id}`", id)),
                    Some(e) if !power.allows_element(e) => {
                        Some(tr!("element `{id}` not allowed", id))
                    }
                    Some(_) => None,
                }
            })
    };
    problems.extend(problem);
    problems
}

/// Why a spell or ritual pick's version doesn't fit the entry's `version`.
fn version_problem(
    rules: &Rules,
    version: Option<SpellVersion>,
    attribute: Option<Attribute>,
    detail: &Option<String>,
) -> Option<String> {
    let problem = match (version, attribute, detail) {
        (None, None, None) => return None,
        (None, ..) => tr!("takes no version"),
        (Some(SpellVersion::Attribute), Some(a), None)
            if a != Attribute::Edge && NATURAL.contains(&a) =>
        {
            return None;
        }
        (Some(SpellVersion::Attribute), ..) => tr!("needs a physical or mental `attribute`"),
        (Some(SpellVersion::Detail), None, Some(d)) if !d.trim().is_empty() => return None,
        (Some(SpellVersion::Detail), ..) => tr!("needs a `detail`"),
        (Some(SpellVersion::Spirit), None, Some(d)) => {
            return (!rules.spirits.iter().any(|s| s.id == *d))
                .then(|| tr!("unknown spirit type `{id}`", id = d));
        }
        (Some(SpellVersion::Spirit), ..) => tr!("needs a spirit type as `detail`"),
    };
    Some(problem.to_owned())
}

fn points_error(what: &str) -> String {
    tr!("{what}: points need priority or sum-to-ten", what)
}

/// The rating of a quality, and what its effects are spread over.
fn check_quality_rating(
    quality: &Quality,
    pick: &QualityPick,
    name: &str,
    errors: &mut Vec<Problem>,
) {
    let area = || Area::Quality(pick.id.clone());
    match pick.rating {
        None if !quality.ratings.is_empty() => {
            errors.add(area(), tr!("{name}: needs a rating", name))
        }
        Some(r) if r == 0 || usize::from(r) > quality.ratings.len() => {
            errors.add(
                area(),
                tr!(
                    "{name}: rating {rating} not in 1-{max}",
                    name,
                    rating = r,
                    max = quality.ratings.len()
                ),
            );
        }
        _ => {}
    }
    if !quality.parts_valid(&pick.parts) {
        errors.add(
            area(),
            tr!(
                "{name}: `parts` must name one option for each karma part",
                name
            ),
        );
    }
    let choices = quality.effects.iter().find_map(|e| match e {
        Effect::Choose { attribute, .. } => Some(attribute),
        _ => None,
    });
    match (choices, pick.attribute) {
        (Some(_), None) => errors.add(area(), tr!("{name}: needs an attribute", name)),
        (Some(choices), Some(a)) if !choices.contains(&a) => {
            errors.add(
                area(),
                tr!(
                    "{name}: cannot choose {attribute}",
                    name,
                    attribute = attribute_name(a)
                ),
            );
        }
        (None, Some(_)) => errors.add(area(), tr!("{name}: takes no attribute", name)),
        _ => {}
    }
    let splits = chooses_limit(&quality.effects);
    let levels: u32 = pick.limits.values().map(|n| u32::from(*n)).sum();
    if splits && levels != u32::from(pick.rating.unwrap_or(0)) {
        errors.add(
            area(),
            tr!("{name}: `limits` must add up to the rating", name),
        );
    } else if !splits && !pick.limits.is_empty() {
        errors.add(area(), tr!("{name}: takes no limits", name));
    }
}
