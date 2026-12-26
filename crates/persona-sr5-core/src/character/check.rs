use super::*;

impl Character {
    /// Unknown ids and malformed picks. Budgets and rating limits are not checked here.
    pub fn check(&self, rules: &Rules) -> Vec<Problem> {
        let mut errors = Vec::new();
        let choices = self.rule_choices(rules).err();
        errors.add_all(Area::Rules, choices.unwrap_or_default());
        let points_allowed = !matches!(self.creation, Creation::PointBuy { .. });
        let points_error = |what: &str| format!("{what}: points need priority or sum-to-ten");

        let metatype = rules.metatype(&self.metatype);
        if metatype.is_none() {
            errors.add(
                Area::Creation,
                format!("unknown metatype `{}`", self.metatype),
            );
        }
        match &self.magic {
            None => {
                let start = self.magic_start(rules).map(|(a, _)| a);
                if let Some(a) = start.filter(|a| !self.attributes.contains_key(a)) {
                    errors.add(Area::Attributes, format!("{a:?}: missing"));
                }
                for attribute in self.attributes.keys().chain(self.attribute_points.keys()) {
                    if matches!(attribute, Attribute::Magic | Attribute::Resonance)
                        && start != Some(*attribute)
                    {
                        errors.add(
                            Area::Attributes,
                            format!("{attribute:?}: needs a magic type"),
                        );
                    }
                }
            }
            Some(magic) => match rules.magic_types.iter().find(|t| t.id == magic.kind) {
                None => errors.add(
                    Area::Creation,
                    format!("unknown magic type `{}`", magic.kind),
                ),
                Some(kind) => {
                    let name = format!("magic type `{}`", kind.id);
                    match &magic.aspect {
                        None if !kind.aspects.is_empty() => {
                            errors.add(Area::Creation, format!("{name}: needs an aspect"));
                        }
                        Some(a) if !kind.aspects.contains(a) => {
                            errors.add(Area::Creation, format!("{name}: cannot take aspect `{a}`"));
                        }
                        _ => {}
                    }
                    if !self.attributes.contains_key(&kind.attribute) {
                        errors.add(Area::Attributes, format!("{:?}: missing", kind.attribute));
                    }
                    for other in [Attribute::Magic, Attribute::Resonance] {
                        if other != kind.attribute
                            && (self.attributes.contains_key(&other)
                                || self.attribute_points.contains_key(&other))
                        {
                            errors.add(Area::Attributes, format!("{other:?}: not with {name}"));
                        }
                    }
                    if let Some(t) = &magic.tradition
                        && !rules.traditions.iter().any(|r| r.id == *t)
                    {
                        errors.add(Area::Magic, format!("unknown tradition `{t}`"));
                    }
                    if !points_allowed && !magic.free_skills.is_empty() {
                        errors.add(
                            Area::FreeSkills,
                            format!("{name}: free skills need priority or sum-to-ten"),
                        );
                    }
                }
            },
        }
        // Distinct (ruling A3).
        let free_skills = self.magic.as_ref().map_or(&[][..], |m| &m.free_skills);
        for (i, id) in free_skills.iter().enumerate() {
            let name = format!("free skill `{id}`");
            if !rules.skills.iter().any(|s| s.id == *id) {
                errors.add(Area::FreeSkills, format!("unknown {name}"));
            } else if free_skills[..i].contains(id) {
                errors.add(Area::FreeSkills, format!("{name}: listed twice"));
            } else if self.skills.iter().filter(|p| p.id == *id).count() != 1 {
                errors.add(
                    Area::FreeSkills,
                    format!("{name}: needs exactly one [[skill]] entry"),
                );
            }
        }
        if let Some(magic) = &self.magic {
            for (list, picks) in [
                ("spell", &magic.spells),
                ("preparation", &magic.preparations),
            ] {
                for (i, pick) in picks.iter().enumerate() {
                    let name = format!("{list} `{}`", pick.id);
                    let Some(spell) = rules.spells.iter().find(|s| s.id == pick.id) else {
                        errors.add(Area::Magic, format!("unknown {name}"));
                        continue;
                    };
                    if picks[..i].contains(pick) {
                        errors.add(Area::Magic, format!("{name}: listed twice"));
                    }
                    // Core p.287-288 / GRW p.281, p.293.
                    if let Some(problem) =
                        version_problem(rules, spell.version, pick.attribute, &pick.detail)
                    {
                        errors.add(Area::Magic, format!("{name}: {problem}"));
                    }
                }
            }
            for (i, pick) in magic.rituals.iter().enumerate() {
                let name = format!("ritual `{}`", pick.id);
                let Some(ritual) = rules.rituals.iter().find(|r| r.id == pick.id) else {
                    errors.add(Area::Magic, format!("unknown {name}"));
                    continue;
                };
                if magic.rituals[..i].contains(pick) {
                    errors.add(Area::Magic, format!("{name}: listed twice"));
                }
                if let Some(problem) = version_problem(rules, ritual.version, None, &pick.detail) {
                    errors.add(Area::Magic, format!("{name}: {problem}"));
                }
            }
            for (i, pick) in magic.complex_forms.iter().enumerate() {
                let name = format!("complex form `{}`", pick.id);
                let Some(form) = rules.complex_forms.iter().find(|f| f.id == pick.id) else {
                    errors.add(Area::Resonance, format!("unknown {name}"));
                    continue;
                };
                if magic.complex_forms[..i].contains(pick) {
                    errors.add(Area::Resonance, format!("{name}: listed twice"));
                }
                match (form.per_matrix_attribute, pick.matrix_attribute) {
                    (true, None) => errors.add(
                        Area::Resonance,
                        format!("{name}: needs a `matrix-attribute`"),
                    ),
                    (false, Some(_)) => {
                        errors.add(Area::Resonance, format!("{name}: takes no version"))
                    }
                    _ => {}
                }
            }
            for pick in &magic.sprites {
                let name = format!("sprite `{}`", pick.id);
                if pick.sprite(rules).is_none() {
                    errors.add(Area::Resonance, format!("unknown {name}"));
                }
                if pick.tasks == 0 {
                    errors.add(Area::Resonance, format!("{name}: needs at least one task"));
                }
            }
            for (i, pick) in magic.powers.iter().enumerate() {
                let name = format!("power `{}`", pick.id);
                let Some(power) = pick.power(rules) else {
                    errors.add(Area::Powers, format!("unknown {name}"));
                    continue;
                };
                if magic.powers[..i]
                    .iter()
                    .any(|p| p.clashes(pick, power.per_level.is_some()))
                {
                    errors.add(Area::Powers, format!("{name}: listed twice"));
                }
                let problems = power_problems(rules, power, pick).into_iter();
                errors.add_all(Area::Powers, problems.map(|p| format!("{name}: {p}")));
            }
        }
        for pick in self.mentor_powers(rules).0 {
            errors.add(
                Area::Powers,
                format!(
                    "power `{}`: not a free power of the mentor or tradition",
                    pick.id
                ),
            );
        }
        let powers = self.magic.iter().flat_map(|m| &m.powers);
        for pick in powers.filter(|p| p.way) {
            if let Some(problem) = self.way_discount_problem(rules, pick) {
                errors.add(
                    Area::Powers,
                    format!("power `{}`: Way discount: {problem}", pick.id),
                );
            }
        }
        if let Some((attribute, start)) = self.magic_start(rules) {
            let rating = self.attributes.get(&attribute).copied().unwrap_or(0);
            let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
            if points > rating.saturating_sub(start) {
                errors.add(
                    Area::Attributes,
                    format!("{attribute:?}: more points than ranks above the starting rating"),
                );
            }
        }
        if let Some(metatype) = metatype {
            for attribute in NATURAL {
                let range = metatype.attributes.get(attribute).unwrap();
                let Some(&rating) = self.attributes.get(&attribute) else {
                    errors.add(Area::Attributes, format!("{attribute:?}: missing"));
                    continue;
                };
                if rating < range.min {
                    errors.add(
                        Area::Attributes,
                        format!("{attribute:?}: below metatype minimum {}", range.min),
                    );
                }
                let points = self.attribute_points.get(&attribute).copied().unwrap_or(0);
                if points > rating.saturating_sub(range.min) {
                    errors.add(
                        Area::Attributes,
                        format!("{attribute:?}: more points than ranks above minimum"),
                    );
                }
            }
        }
        if !points_allowed && !self.attribute_points.is_empty() {
            errors.add(Area::Attributes, points_error("attribute-points"));
        }

        for (id, &rating) in &self.skill_groups {
            if !rules.skill_groups.iter().any(|g| g.id == *id) {
                errors.add(Area::Skills, format!("unknown skill group `{id}`"));
            }
            let free = self.free_group_rating(rules, id);
            if rating < free {
                errors.add(
                    Area::Skills,
                    format!("skill group `{id}`: below its free rating {free}"),
                );
            }
        }
        for (i, pick) in self.skills.iter().enumerate() {
            let name = pick.label();
            let Some(skill) = rules.skills.iter().find(|s| s.id == pick.id) else {
                errors.add(Area::Skills, format!("unknown {name}"));
                continue;
            };
            if self.skills[..i]
                .iter()
                .any(|p| p.id == pick.id && p.detail == pick.detail)
            {
                errors.add(Area::Skills, format!("{name}: listed twice"));
            }
            if skill.specific != pick.detail.is_some() {
                errors.add(
                    Area::Skills,
                    if skill.specific {
                        format!("{name}: needs a detail")
                    } else {
                        format!("{name}: takes no detail")
                    },
                );
            }
            for s in &pick.specializations {
                if !skill.specializations.contains(s) {
                    errors.add(
                        Area::Skills,
                        format!("{name}: unknown specialization `{s}`"),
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
                    format!("{name}: below its group rating {group}"),
                );
            }
            let free = self.free_skill_rating(rules, &pick.id);
            if pick.rating < free {
                errors.add(
                    Area::Skills,
                    format!("{name}: below its free rating {free}"),
                );
            }
            if pick.points > pick.rating.saturating_sub(group.max(free)) {
                errors.add(Area::Skills, format!("{name}: more points than ranks"));
            }
            let specializations = pick.specializations.len() + pick.custom_specializations.len();
            if usize::from(pick.specialization_points) > specializations {
                errors.add(
                    Area::Skills,
                    format!("{name}: more specialization points than specializations"),
                );
            }
            if !points_allowed && (pick.points > 0 || pick.specialization_points > 0) {
                errors.add(Area::Skills, points_error(&name));
            }
        }

        for k in &self.knowledge {
            let name = format!("knowledge `{}`", k.name);
            match (k.native, k.rating) {
                (true, _) if k.kind != KnowledgeKind::Language => {
                    errors.add(
                        Area::Knowledge,
                        format!("{name}: only a language can be native"),
                    );
                }
                (true, Some(_)) => errors.add(
                    Area::Knowledge,
                    format!("{name}: a native language has no rating"),
                ),
                (true, None) if k.points > 0 => {
                    errors.add(Area::Knowledge, format!("{name}: more points than ranks"))
                }
                (false, None | Some(0)) => {
                    errors.add(Area::Knowledge, format!("{name}: needs a rating"))
                }
                (false, Some(rating)) if k.points > rating => {
                    errors.add(Area::Knowledge, format!("{name}: more points than ranks"));
                }
                _ => {}
            }
            if k.native && !k.specializations.is_empty() {
                errors.add(
                    Area::Knowledge,
                    format!("{name}: a native language has no specialization"),
                );
            }
            if usize::from(k.specialization_points) > k.specializations.len() {
                errors.add(
                    Area::Knowledge,
                    format!("{name}: more specialization points than specializations"),
                );
            }
        }

        for c in &self.contacts {
            if c.connection == 0 || c.loyalty == 0 {
                errors.add(
                    Area::Contacts,
                    format!("contact `{}`: connection and loyalty start at 1", c.name),
                );
            }
        }

        for (i, pick) in self.qualities.iter().enumerate() {
            let name = format!("quality `{}`", pick.id);
            let area = || Area::Quality(pick.id.clone());
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                errors.add(area(), format!("unknown {name}"));
                continue;
            };
            let twice = |other: &QualityPick| other.clashes(pick, quality.repeatable);
            if self.qualities[..i].iter().any(twice) {
                errors.add(area(), format!("{name}: listed twice"));
            }
            match pick.rating {
                None if !quality.ratings.is_empty() => {
                    errors.add(area(), format!("{name}: needs a rating"))
                }
                Some(r) if r == 0 || usize::from(r) > quality.ratings.len() => {
                    errors.add(
                        area(),
                        format!("{name}: rating {r} not in 1-{}", quality.ratings.len()),
                    );
                }
                _ => {}
            }
            if !quality.parts_valid(&pick.parts) {
                errors.add(
                    area(),
                    format!("{name}: `parts` must name one option for each karma part"),
                );
            }
            let choices = quality.effects.iter().find_map(|e| match e {
                Effect::Choose { attribute, .. } => Some(attribute),
                _ => None,
            });
            match (choices, pick.attribute) {
                (Some(_), None) => errors.add(area(), format!("{name}: needs an attribute")),
                (Some(choices), Some(a)) if !choices.contains(&a) => {
                    errors.add(area(), format!("{name}: cannot choose {a:?}"));
                }
                (None, Some(_)) => errors.add(area(), format!("{name}: takes no attribute")),
                _ => {}
            }
            let splits = chooses_limit(&quality.effects);
            let levels: u32 = pick.limits.values().map(|n| u32::from(*n)).sum();
            if splits && levels != u32::from(pick.rating.unwrap_or(0)) {
                errors.add(
                    area(),
                    format!("{name}: `limits` must add up to the rating"),
                );
            } else if !splits && !pick.limits.is_empty() {
                errors.add(area(), format!("{name}: takes no limits"));
            }
            let mentor = self.mentor(rules, pick);
            match (quality.mentor, &pick.mentor) {
                (Some(_), None) => errors.add(area(), format!("{name}: needs a mentor")),
                (Some(kind), Some(id)) => match mentor {
                    None => errors.add(area(), format!("{name}: unknown mentor `{id}`")),
                    Some(m) if kind == MentorKind::Animal && !m.animal => {
                        errors.add(area(), format!("{name}: mentor `{id}` is no animal"))
                    }
                    Some(_) => {}
                },
                (None, Some(_)) => errors.add(area(), format!("{name}: takes no mentor")),
                _ => {}
            }
            let mystic = self.magic.as_ref().is_some_and(|m| m.kind == MYSTIC_ADEPT);
            let picks_side = quality.mentor.is_some() && quality.way.is_none() && mystic;
            match (picks_side, pick.side) {
                (true, None) => {
                    errors.add(area(), format!("{name}: needs a mentor advantage side"))
                }
                (false, Some(_)) => errors.add(area(), format!("{name}: takes no side")),
                _ => {}
            }
            if pick.hand.is_some() && quality.repeatable != Repeatable::PerHand {
                errors.add(area(), format!("{name}: takes no hand"));
            }
            let alternatives = mentor
                .filter(|_| {
                    self.mentor_sides(rules, pick)
                        .contains(&MentorSide::Magician)
                })
                .map(|m| &m.magician_choice)
                .filter(|c| !c.is_empty());
            match (alternatives, &pick.advantage) {
                (Some(_), None) => {
                    errors.add(area(), format!("{name}: needs a magician advantage"))
                }
                (Some(c), Some(id)) if !c.contains_key(id) => {
                    errors.add(area(), format!("{name}: unknown magician advantage `{id}`"))
                }
                (None, Some(_)) => {
                    errors.add(area(), format!("{name}: takes no magician advantage"))
                }
                _ => {}
            }
            let skill_choice = mentor.filter(|m| chooses_skill(&m.all));
            match (
                chooses_skill(&quality.effects) || skill_choice.is_some(),
                &pick.skill,
                &pick.knowledge,
            ) {
                (true, None, None) => errors.add(area(), format!("{name}: needs a skill")),
                (true, Some(_), Some(_)) => errors.add(
                    area(),
                    format!("{name}: names both a skill and a knowledge skill"),
                ),
                (false, None, None) => {}
                (false, ..) => errors.add(area(), format!("{name}: takes no skill")),
                (true, Some(id), None) => match rules.skills.iter().find(|s| s.id == *id) {
                    None => errors.add(area(), format!("{name}: unknown skill `{id}`")),
                    Some(s) if s.specific && pick.detail.is_none() => {
                        errors.add(area(), format!("{name}: skill `{id}` needs a detail"))
                    }
                    Some(s) if !s.specific && pick.detail.is_some() => {
                        errors.add(area(), format!("{name}: skill `{id}` takes no detail"))
                    }
                    Some(s) if skill_choice.is_some_and(|m| !mentor_offers_skill(m, s)) => errors
                        .add(
                            area(),
                            format!("{name}: the mentor does not offer skill `{id}`"),
                        ),
                    Some(_) => {}
                },
                (true, None, Some(_)) if skill_choice.is_some() => errors.add(
                    area(),
                    format!("{name}: the mentor offers no knowledge skill"),
                ),
                (true, None, Some(known)) => {
                    if !self.knowledge.iter().any(|k| k.name == *known) {
                        errors.add(area(), format!("{name}: no knowledge skill `{known}`"));
                    }
                }
            }
            match (chooses_group(&quality.effects), &pick.group) {
                (true, None) => errors.add(area(), format!("{name}: needs a skill group")),
                (false, Some(_)) => errors.add(area(), format!("{name}: takes no skill group")),
                (true, Some(id)) if !rules.skill_groups.iter().any(|g| g.id == *id) => {
                    errors.add(area(), format!("{name}: unknown skill group `{id}`"))
                }
                _ => {}
            }
            match (chooses_matrix_action(&quality.effects), &pick.matrix_action) {
                (true, None) => errors.add(area(), format!("{name}: needs a Matrix action")),
                (false, Some(_)) => errors.add(area(), format!("{name}: takes no Matrix action")),
                // Core p.72 + p.80 / GRW p.85 + p.92: only actions with a test.
                (true, Some(id)) => match rules.matrix_actions.iter().find(|a| a.id == *id) {
                    None => errors.add(area(), format!("{name}: unknown Matrix action `{id}`")),
                    Some(a) if a.test.is_none() => {
                        errors.add(area(), format!("{name}: Matrix action `{id}` has no test"))
                    }
                    Some(_) => {}
                },
                (false, None) => {}
            }
            match (chooses_spirit(&quality.effects), &pick.spirit) {
                (true, None) => errors.add(area(), format!("{name}: needs a spirit type")),
                (false, Some(_)) => errors.add(area(), format!("{name}: takes no spirit type")),
                (true, Some(id)) if !rules.spirits.iter().any(|s| s.id == *id) => {
                    errors.add(area(), format!("{name}: unknown spirit type `{id}`"))
                }
                _ => {}
            }
            if chooses_dependency(&quality.effects) {
                if pick.depends(rules).is_none() {
                    errors.add(area(), format!(
                        "{name}: needs a `dependency`, as `detail` names nothing with a known one"
                    ));
                }
                if pick.dependency.is_some() && pick.dependency != pick.depends(rules) {
                    errors.add(area(), format!("{name}: `detail` has another `dependency`"));
                }
            } else if pick.dependency.is_some() {
                errors.add(area(), format!("{name}: takes no dependency"));
            }
            match (&quality.drake, &pick.drake_type) {
                (Some(_), None) => errors.add(Area::Drake, format!("{name}: needs a drake type")),
                (None, Some(_)) => errors.add(Area::Drake, format!("{name}: takes no drake type")),
                (Some(_), Some(id)) if !rules.drake_types.iter().any(|d| d.id == *id) => {
                    errors.add(Area::Drake, format!("{name}: unknown drake type `{id}`"))
                }
                _ => {}
            }
            if quality.drake.is_some() {
                self.drake_pick_problems(rules, pick, &name, &mut errors);
            } else if pick.element.is_some() || !pick.drake_powers.is_empty() {
                errors.add(
                    Area::Drake,
                    format!("{name}: takes no element or drake powers"),
                );
            }
            let owed_max = quality.drake.as_ref().and(quality.karma).unwrap_or(0);
            if u16::from(pick.owed) > owed_max {
                errors.add(
                    Area::Drake,
                    format!("{name}: owes {} Karma, at most {owed_max}", pick.owed),
                );
            }
        }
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
            errors.add(Area::Drake, format!("{name}: unknown element `{id}`"));
        }
        let kind = self.drake_type(rules);
        for (id, &times) in &pick.drake_powers {
            let Some(power) = rules.drake_powers.iter().find(|p| p.id == *id) else {
                errors.add(Area::Drake, format!("{name}: unknown drake power `{id}`"));
                continue;
            };
            let max = self.drake_power_max(rules, power);
            if times == 0 || times > max {
                errors.add(
                    Area::Drake,
                    format!("{name}: drake power `{id}` {times} times, from 1 to {max}"),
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
                None => errors.add(Area::Rules, format!("unknown book `{id}`")),
                Some(b) if b.translation_of.is_some() => {
                    let original = rules.original_book(id);
                    errors.add(
                        Area::Rules,
                        format!("book `{id}`: a translation, list `{original}`"),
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
        let picks: [(Area, &str, &str, Vec<&String>); 21] = [
            (
                Area::Creation,
                "metatypes",
                "metatype",
                vec![&self.metatype],
            ),
            (
                Area::Creation,
                "magic-types",
                "magic type",
                magic.map(|m| &m.kind).into_iter().collect(),
            ),
            (
                Area::Magic,
                "traditions",
                "tradition",
                magic
                    .and_then(|m| m.tradition.as_ref())
                    .into_iter()
                    .collect(),
            ),
            (
                Area::Skills,
                "skill-groups",
                "skill group",
                self.skill_groups.keys().collect(),
            ),
            (
                Area::Skills,
                "skills",
                "skill",
                self.skills.iter().map(|p| &p.id).collect(),
            ),
            (
                Area::Qualities,
                "qualities",
                "quality",
                self.qualities.iter().map(|p| &p.id).collect(),
            ),
            (
                Area::Magic,
                "mentor-spirits",
                "mentor",
                self.qualities
                    .iter()
                    .filter_map(|p| p.mentor.as_ref())
                    .collect(),
            ),
            (
                Area::Magic,
                "spirits",
                "spirit type",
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
                    .collect(),
            ),
            (
                Area::Drake,
                "drake-types",
                "drake type",
                self.qualities
                    .iter()
                    .filter_map(|p| p.drake_type.as_ref())
                    .collect(),
            ),
            (
                Area::Drake,
                "drake-powers",
                "drake power",
                self.qualities
                    .iter()
                    .flat_map(|p| p.drake_powers.keys())
                    .collect(),
            ),
            (
                Area::Qualities,
                "matrix-actions",
                "matrix action",
                self.qualities
                    .iter()
                    .filter_map(|p| p.matrix_action.as_ref())
                    .collect(),
            ),
            (
                Area::Magic,
                "spells",
                "spell",
                magic.map_or(vec![], |m| {
                    m.spells
                        .iter()
                        .chain(&m.preparations)
                        .map(|p| &p.id)
                        .collect()
                }),
            ),
            (
                Area::Magic,
                "rituals",
                "ritual",
                magic.map_or(vec![], |m| m.rituals.iter().map(|p| &p.id).collect()),
            ),
            (
                Area::Powers,
                "adept-powers",
                "power",
                powers().map(|p| &p.id).collect(),
            ),
            (
                Area::Powers,
                "elements",
                "element",
                powers()
                    .filter_map(|p| p.element.as_ref())
                    .chain(self.qualities.iter().filter_map(|p| p.element.as_ref()))
                    .collect(),
            ),
            (
                Area::Resonance,
                "complex-forms",
                "complex form",
                magic.map_or(vec![], |m| m.complex_forms.iter().map(|p| &p.id).collect()),
            ),
            (
                Area::Resonance,
                "sprites",
                "sprite",
                magic.map_or(vec![], |m| m.sprites.iter().map(|p| &p.id).collect()),
            ),
            (
                Area::Gear,
                "gear",
                "gear",
                self.gear
                    .iter()
                    .flat_map(GearPick::all)
                    .map(|p| &p.id)
                    .collect(),
            ),
            (
                Area::Lifestyle,
                "lifestyles",
                "lifestyle",
                self.lifestyles.iter().map(|p| &p.id).collect(),
            ),
            (
                Area::Lifestyle,
                "lifestyle-options",
                "lifestyle option",
                self.lifestyles
                    .iter()
                    .flat_map(LifestylePick::all_options)
                    .collect(),
            ),
            (
                Area::Lifestyle,
                "entertainments",
                "entertainment",
                self.lifestyles
                    .iter()
                    .flat_map(|p| &p.entertainments)
                    .map(|e| &e.id)
                    .collect(),
            ),
        ];
        for (area, category, name, ids) in picks {
            for id in ids {
                // Unknown ids (no text) are reported above.
                let known = rules.text(category, id).is_some();
                if known && !rules.entry_allowed(category, id, |b| self.rules.allows(b)) {
                    let area = match area {
                        Area::Qualities if category == "qualities" => Area::Quality(id.clone()),
                        Area::Gear => Area::Item(id.clone()),
                        _ => area.clone(),
                    };
                    errors.add(area, format!("{name} `{id}`: not in the allowed books"));
                }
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
        (Some(_), true, _) => problems.push("takes no level".to_owned()),
        (Some(level), false, None) if level > 0 => {}
        (Some(level), false, Some(n)) if (1..=n).contains(&level) => {}
        (_, false, None) => problems.push("needs a level".to_owned()),
        (_, false, Some(n)) => problems.push(format!("needs a level from 1 to {n}")),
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
        None => "takes no choice",
        // Core p.309 / GRW p.308-309.
        Some(PowerChoice::Attribute) => "needs a Physical `attribute`",
        Some(PowerChoice::Skill) => "needs a `skill`",
        Some(PowerChoice::Limit) => "needs a `limit`",
        Some(PowerChoice::Element) => "needs an `element`",
        Some(PowerChoice::Detail) => "needs a `detail`",
    };
    let physical = AttributeKind::Physical.attributes();
    let bad_attribute = pick.attribute.is_some_and(|a| !physical.contains(&a));
    let blank = pick.skill.is_none() && pick.detail.as_deref().is_some_and(|d| d.trim().is_empty());
    let problem = if !only_wanted || bad_attribute || blank {
        Some(message.to_owned())
    } else {
        let skill = pick.skill.as_deref();
        skill
            .and_then(|id| power_skill_problem(rules, power, id, pick.detail.as_deref()))
            .or_else(|| {
                let id = pick.element.as_ref()?;
                match rules.elements.iter().find(|e| e.id == *id) {
                    None => Some(format!("unknown element `{id}`")),
                    Some(e) if !power.allows_element(e) => {
                        Some(format!("element `{id}` not allowed"))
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
        (None, ..) => "takes no version",
        (Some(SpellVersion::Attribute), Some(a), None)
            if a != Attribute::Edge && NATURAL.contains(&a) =>
        {
            return None;
        }
        (Some(SpellVersion::Attribute), ..) => "needs a physical or mental `attribute`",
        (Some(SpellVersion::Detail), None, Some(d)) if !d.trim().is_empty() => return None,
        (Some(SpellVersion::Detail), ..) => "needs a `detail`",
        (Some(SpellVersion::Spirit), None, Some(d)) => {
            return (!rules.spirits.iter().any(|s| s.id == *d))
                .then(|| format!("unknown spirit type `{d}`"));
        }
        (Some(SpellVersion::Spirit), ..) => "needs a spirit type as `detail`",
    };
    Some(problem.to_owned())
}
