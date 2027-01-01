use super::*;
use crate::language::decimal;
use crate::names::{choice_name, contact_label, picked_name};

/// The pool for knowledge and language skills, there with every creation method.
pub const KNOWLEDGE_POINTS: &str = "free knowledge points";

impl Character {
    /// Broken references and picks, or the creation report once there are none.
    pub fn problems(&self, rules: &Rules) -> CreationReport {
        let errors = self.check(rules);
        if errors.is_empty() {
            // The report assumes valid references.
            self.creation_report(rules)
        } else {
            CreationReport {
                errors,
                warnings: Vec::new(),
            }
        }
    }

    /// The limits that always hold and, until the career starts, those of creation with its
    /// pools and budgets.
    pub(crate) fn creation_report(&self, rules: &Rules) -> CreationReport {
        let mut report = CreationReport::default();
        let creating = self.career.is_none();
        if creating {
            self.method_report(rules, &mut report);
        }
        self.attribute_report(rules, &mut report);
        self.skill_report(rules, &mut report);
        self.knowledge_report(rules, &mut report);
        self.quality_report(rules, &mut report);
        self.drake_report(rules, &mut report);
        if creating {
            self.tradition_report(rules, &mut report);
        }
        self.requirement_report(rules, &mut report);
        self.skill_access_report(rules, &mut report);
        self.quality_clash_report(rules, &mut report);
        if let Some(magic) = &self.magic {
            self.formula_report(rules, magic, &mut report);
            self.aspect_report(rules, magic, &mut report);
            self.follower_report(rules, magic, &mut report);
            let who = self.who();
            self.initiation_report(rules, &who, &mut report.errors);
            self.group_report(rules, &who, &mut report.errors);
            self.resonance_report(rules, magic, &mut report);
            self.power_report(rules, magic, &mut report);
            self.power_level_report(rules, magic, &mut report);
            self.power_point_report(rules, magic, &mut report);
        }
        if self.burned_in_play(rules) {
            for problems in [&mut report.errors, &mut report.warnings] {
                problems.retain(|p: &Problem| {
                    !matches!(p.area, Area::Magic | Area::Powers | Area::Resonance)
                });
            }
        }
        self.free_organization_report(rules, &mut report.warnings);
        if creating {
            self.budget_report(rules, &mut report);
        } else {
            self.career_report(rules, &mut report);
        }
        self.gear_report(rules, &mut report);
        self.lifestyle_report(rules, &mut report);
        self.essence_report(rules, &mut report);
        self.way_report(rules, &mut report);
        report
    }

    /// The burned out keep in play what they can no longer use (Core p.278 / GRW p.276).
    fn burned_in_play(&self, rules: &Rules) -> bool {
        self.career.is_some() && self.burned_out(rules)
    }

    /// What the report calls a character to whom something is not available.
    fn who(&self) -> String {
        let magic = self.magic.as_ref();
        magic.map_or(tr!("mundanes").to_owned(), |m| format!("`{}`", m.kind))
    }

    /// Whether the character can't have the skill and is not excused by having burned out.
    fn lacks_skill(&self, rules: &Rules, skill: &Skill) -> bool {
        !self.meets_requires(rules, skill.requires.as_ref()) && !self.burned_in_play(rules)
    }

    /// The creation method with its priorities.
    fn method_report(&self, rules: &Rules, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        // Play levels modify the Priority system only (Core p.64, GRW p.100).
        if matches!(self.creation, Creation::PointBuy { level: Some(_) }) {
            errors.add(Area::Creation, tr!("point-buy has no play levels"));
        }
        if !self.rules.allows_method(self.creation.method()) {
            errors.add(
                Area::Creation,
                tr!("creation method: not in the allowed books"),
            );
        }

        if let Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. } =
            &self.creation
        {
            let letters = p.letters();
            if matches!(self.creation, Creation::Priority { .. }) {
                // Core p.65 / GRW p.66.
                let mut seen = BTreeSet::new();
                let twice: BTreeSet<_> = letters.iter().filter(|l| !seen.insert(*l)).collect();
                for letter in twice {
                    errors.add(
                        Area::Creation,
                        tr!(
                            "priority {letter}: chosen more than once",
                            letter = format!("{letter:?}")
                        ),
                    );
                }
            } else {
                let cost = p.sum_to_ten(rules);
                let total = rules.creation.sum_to_ten_total;
                if cost > total {
                    errors.add(
                        Area::Creation,
                        tr!(
                            "Sum to Ten: {cost} points spent, {total} available",
                            cost,
                            total
                        ),
                    );
                } else if cost < total {
                    warnings.add(
                        Area::Creation,
                        tr!("Sum to Ten: {left} points unspent", left = total - cost),
                    );
                }
            }
            if !rules.priority[&p.metatype]
                .special_attribute_points
                .contains_key(&self.metatype)
            {
                errors.add(
                    Area::Creation,
                    tr!(
                        "metatype `{metatype}`: not available at priority {letter}",
                        metatype = self.metatype,
                        letter = format!("{:?}", p.metatype)
                    ),
                );
            }
            let options = &rules.priority[&p.magic].magic;
            match &self.magic {
                Some(m)
                    if rules.magic_types.iter().any(|t| t.id == m.kind)
                        && !options.contains_key(&m.kind) =>
                {
                    errors.add(
                        Area::Creation,
                        tr!(
                            "magic type `{kind}`: not available at priority {letter}",
                            kind = m.kind,
                            letter = format!("{:?}", p.magic)
                        ),
                    );
                }
                None if !options.is_empty() => {
                    warnings.add(
                        Area::Creation,
                        tr!(
                            "magic priority {letter}: no magic type chosen",
                            letter = format!("{:?}", p.magic)
                        ),
                    );
                }
                _ => {}
            }
            self.free_skill_report(rules, report);
        }
    }

    /// The free skills of the magic type's priority.
    fn free_skill_report(&self, rules: &Rules, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        if let (Some(magic), Some(option)) = (&self.magic, self.magic_option(rules)) {
            let name = tr!("magic type `{id}`", id = magic.kind);
            let choice = option.free_skills.as_ref();
            let count = usize::from(choice.map_or(0, |c| c.count));
            let chosen = magic.free_skills.len();
            if chosen > count {
                errors.add(
                    Area::FreeSkills,
                    tr!(
                        "{name}: {chosen} free skills, at most {count}",
                        name,
                        chosen,
                        count
                    ),
                );
            } else if chosen < count {
                warnings.add(
                    Area::FreeSkills,
                    tr!(
                        "{name}: {chosen} of {count} free skills chosen",
                        name,
                        chosen,
                        count
                    ),
                );
            }
            for id in &magic.free_skills {
                let skill = rules.skills.iter().find(|s| s.id == *id);
                if let (Some(c), Some(s)) = (choice, skill)
                    && !c.allows(s)
                {
                    errors.add(
                        Area::FreeSkills,
                        tr!("free skill `{id}`: not allowed for {name}", id, name),
                    );
                }
            }
        }
    }

    /// The limits of attributes.
    fn attribute_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let creating = self.career.is_none();
        if let Some(metatype) = rules.metatype(&self.metatype) {
            let mut at_max = Vec::new();
            for &attribute in self.attributes.keys() {
                let rating = self.natural(rules, attribute);
                if let Some(max) = self.attribute_max(rules, attribute)
                    && rating > max
                {
                    errors.add(
                        Area::Attributes,
                        tr!(
                            "{attribute}: above maximum {max}",
                            attribute = attribute_name(attribute),
                            max
                        ),
                    );
                }
                // Measured against the metatype maximum: GRW p.101 counts one
                // above it with Exceptional Attribute as at the maximum too.
                // Magic and Resonance have none and are exempt (Core p.66 / GRW p.67).
                if let Some(natural) = metatype.attributes.get(attribute)
                    && attribute != Attribute::Edge
                    && rating >= natural.max
                {
                    at_max.push(attribute_name(attribute));
                }
            }
            if creating && at_max.len() > 1 {
                errors.add(
                    Area::Attributes,
                    tr!(
                        "only one physical or mental attribute may be at its natural maximum: {list}",
                        list = at_max.join(", ")
                    ),
                );
            }
        }
        // GRW p.66 starts at the priority rating, Core p.65 at 0; DE wins.
        if creating
            && let Some((attribute, start)) = self.magic_start(rules)
            && let Some(&rating) = self.attributes.get(&attribute)
            && rating < start
        {
            errors.add(
                Area::Attributes,
                tr!(
                    "{attribute}: below starting rating {start}",
                    attribute = attribute_name(attribute),
                    start
                ),
            );
        }
    }

    /// The limits of skills and skill groups.
    fn skill_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let creating = self.career.is_none();
        let group_max = self.group_max(rules);
        for (id, &rating) in &self.skill_groups {
            if rating > group_max {
                errors.add(
                    Area::Skills,
                    tr!("skill group `{id}`: above {max}", id, max = group_max),
                );
            }
        }
        for pick in &self.skills {
            let max = self.skill_max(rules, SkillKey::Active(&pick.id, pick.detail.as_ref()));
            if pick.rating > max {
                errors.add(
                    Area::Skills,
                    tr!("{label}: above {max}", label = pick.label(), max),
                );
            }
            // Core p.89 + p.129 / GRW p.72 + p.129, also for Karma in step seven. RF and
            // SL-DE are silent, so point-buy follows the general rule (user, 2026-12-19).
            let specializations = pick.specialization_count();
            if creating && specializations > 1 {
                errors.add(
                    Area::Skills,
                    tr!(
                        "{label}: only one specialization at creation",
                        label = pick.label()
                    ),
                );
            }
            if specializations == 0
                && rules
                    .skills
                    .iter()
                    .any(|s| s.id == pick.id && s.specialization_required)
            {
                errors.add(
                    Area::Skills,
                    tr!("{label}: needs a specialization", label = pick.label()),
                );
            }
        }
    }

    /// The limits of knowledge skills and languages.
    fn knowledge_report(&self, rules: &Rules, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let creating = self.career.is_none();
        for pick in &self.knowledge {
            let name = picked_name(rules, Category::KnowledgeSkills, &pick.name);
            let max = self.skill_max(rules, SkillKey::Knowledge(&pick.name));
            if pick.rating.is_some_and(|r| r > max) {
                errors.add(
                    Area::Knowledge,
                    tr!("knowledge `{name}`: above {max}", name, max),
                );
            }
            if creating && pick.specialization_count() > 1 {
                errors.add(
                    Area::Knowledge,
                    tr!(
                        "knowledge `{name}`: only one specialization at creation",
                        name
                    ),
                );
            }
        }

        // Core p.89 + p.91 / GRW p.75: one free native language, a second with Bilingual.
        let natives = self.knowledge.iter().filter(|k| k.native).count();
        let natives_max = usize::from(self.native_languages_max(rules));
        if natives > natives_max {
            errors.add(
                Area::Knowledge,
                tr!(
                    "native languages: {natives}, at most {max}",
                    natives,
                    max = natives_max
                ),
            );
        } else if creating && natives == 0 {
            warnings.add(Area::Knowledge, tr!("no native language"));
        }
    }

    /// What the qualities need, picked or granted.
    fn quality_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let burned = self.burned_in_play(rules);
        for (i, pick) in self.qualities.iter().enumerate() {
            let Some(quality) = rules.qualities.iter().find(|q| q.id == pick.id) else {
                continue;
            };
            if pick.lacks_detail(quality) {
                let id = &pick.id;
                let what = choice_name(rules, Category::Qualities, id, "detail");
                errors.add(
                    Area::Quality(id.clone()),
                    tr!("quality `{id}`: {what} missing", id, what),
                );
            }
            if let Some(problem) = self
                .choices_problem(rules, pick, Some(i))
                .filter(|_| !burned)
            {
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!("quality `{id}`: {problem}", id = pick.id, problem),
                );
            }
            let per_hand = quality.repeatable == Repeatable::PerHand;
            if let Some(problem) = self.hand_problem(rules, i).filter(|_| per_hand) {
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!("quality `{id}`: {problem}", id = pick.id, problem),
                );
            }
            if !burned && !self.meets_quality(rules, quality, pick) {
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!("quality `{id}`: requirements not met", id = pick.id),
                );
            }
            if let (Some(min), Some(key)) = (quality.skill_min, pick.skill_key())
                && self.rating_of(rules, key) < min
            {
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!("quality `{id}`: skill rated below {min}", id = pick.id, min),
                );
            }
        }
        for granted in self.granted_qualities(rules) {
            let quality = rules.qualities.iter().find(|q| q.id == *granted.id);
            let requires = quality.and_then(|q| q.requires.as_ref());
            // Other sources give them whatever the character is.
            let trait_of_metatype =
                granted.by == Source::entry(Category::Metatypes, &self.metatype);
            if trait_of_metatype && !self.meets_requires(rules, requires) {
                errors.add(
                    Area::Quality(granted.id.to_owned()),
                    tr!("quality `{id}`: requirements not met", id = granted.id),
                );
            }
        }
    }

    /// What a drake owes and has to wait for.
    fn drake_report(&self, rules: &Rules, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let creating = self.career.is_none();
        if let Some((pick, _)) = self.drake(rules)
            && pick.owed > 0
        {
            warnings.add(
                Area::Drake,
                tr!(
                    "drake: {owed} Karma owed, no dracoform before it is paid",
                    owed = pick.owed
                ),
            );
        }
        // HS p.163 / CK p.159: only "as the campaign progresses" (ruling, user 2026-12-22).
        if creating
            && self
                .drake(rules)
                .is_some_and(|(p, _)| !p.drake_powers.is_empty())
        {
            errors.add(Area::Drake, tr!("drake powers: only bought in play"));
        }
        // HS p.164 / CK p.160; allowed as printed (ruling, user 2026-12-22).
        if self.magic_attribute(rules) == Some(Attribute::Resonance)
            && self.qualities.iter().any(|q| q.id == LATENT_DRACOMORPHOSIS)
        {
            warnings.add(
                Area::Quality(LATENT_DRACOMORPHOSIS.to_owned()),
                tr!(
                    "quality `{id}`: Resonance is lost at the first dracomorphosis",
                    id = LATENT_DRACOMORPHOSIS
                ),
            );
        }
    }

    /// What the tradition gives for free and is not picked yet.
    fn tradition_report(&self, rules: &Rules, report: &mut CreationReport) {
        let warnings = &mut report.warnings;
        if let Some(tradition) = self.tradition(rules) {
            for id in &tradition.free_qualities {
                let Some(quality) = rules.qualities.iter().find(|q| q.id == *id) else {
                    continue;
                };
                let picked = self
                    .qualities
                    .iter()
                    // A Way's mentor leaves no room for the Mentor Spirit quality.
                    .any(|p| p.id == *id || quality.mentor.is_some() && p.mentor.is_some());
                let pick = QualityPick {
                    id: id.clone(),
                    ..Default::default()
                };
                if !picked && self.meets_quality(rules, quality, &pick) {
                    warnings.add(
                        Area::Magic,
                        tr!("tradition: free quality `{id}` not picked", id),
                    );
                }
            }
            if let Some(max) = tradition.free_mastery
                && self.free_mastery(rules).is_none()
            {
                warnings.add(
                    Area::Magic,
                    tr!(
                        "tradition: free mastery quality of up to {max} Karma not picked",
                        max
                    ),
                );
            }
        }
    }

    /// What powers, rituals, spells, mentors and techniques require.
    fn requirement_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let magic = self.magic.as_ref();
        // Ruling (user, 2026-12-22): a mentor's free powers waive their prerequisites.
        let powers = magic.into_iter().flat_map(|m| &m.powers);
        for pick in powers.filter(|pick| !pick.mentor) {
            if pick
                .power(rules)
                .is_some_and(|p| !self.may_buy_power(rules, p))
            {
                errors.add(
                    Area::Powers,
                    tr!("power `{id}`: requirements not met", id = pick.id),
                );
            }
        }
        let rituals = magic
            .into_iter()
            .flat_map(|m| &m.rituals)
            .filter_map(|pick| {
                let ritual = rules.rituals.iter().find(|r| r.id == pick.id)?;
                Some((tr!("ritual"), &ritual.id, &ritual.requires))
            });
        let spells = magic
            .into_iter()
            .flat_map(|m| m.spells.iter().chain(&m.preparations))
            .filter_map(|pick| {
                let spell = rules.spells.iter().find(|s| s.id == pick.id)?;
                Some((tr!("spell"), &spell.id, &spell.requires))
            });
        let mentors = self.qualities.iter().filter_map(|pick| {
            let mentor = self.mentor(rules, pick)?;
            Some((tr!("mentor"), &mentor.id, &mentor.requires))
        });
        let techniques = magic.into_iter().flat_map(|m| {
            [
                (tr!("enchantment"), &m.enchantments, &rules.enchantments),
                (tr!("enhancement"), &m.enhancements, &rules.enhancements),
            ]
        });
        let techniques = techniques.flat_map(|(kind, picks, all)| {
            let known = all.iter().filter(|t| picks.contains(&t.id));
            known.map(move |t| (kind, &t.id, Some(&t.requires)))
        });
        let required = rituals.chain(spells).chain(mentors);
        let required = required.map(|(kind, id, requires)| (kind, id, requires.as_ref()));
        for (kind, id, requires) in required.chain(techniques) {
            if !self.meets_requires(rules, requires) {
                errors.add(
                    Area::Magic,
                    tr!("{kind} `{id}`: requirements not met", kind, id),
                );
            }
        }
    }

    /// Skills and groups that the character cannot have.
    fn skill_access_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let who = self.who();
        let unavailable = |s: &Skill| self.lacks_skill(rules, s);
        // Magical and Resonance skills per magic type, Core p.69 + p.89 + p.142-143 /
        // GRW p.70 + p.75 + p.142-143 (rulings A8-A12 in skills.toml).
        for pick in self.skills.iter().filter(|p| p.rating > 0) {
            let Some(s) = rules.skills.iter().find(|s| s.id == pick.id) else {
                continue;
            };
            if unavailable(s) {
                errors.add(
                    Area::Skills,
                    tr!("{label}: not available to {who}", label = pick.label(), who),
                );
            } else if let Some(q) = self.forbidden_by(rules, s) {
                errors.add(
                    Area::Skills,
                    tr!(
                        "{label}: ruled out by `{quality}`",
                        label = pick.label(),
                        quality = q
                    ),
                );
            }
        }
        for (id, _) in self.skill_groups.iter().filter(|&(_, &r)| r > 0) {
            if rules.members(id).any(unavailable) {
                errors.add(
                    Area::Skills,
                    tr!("skill group `{id}`: not available to {who}", id, who),
                );
            }
        }
        for g in &rules.skill_groups {
            if self.group_rating(rules, &g.id) > 0
                && let Some(q) = self.group_forbidden_by(rules, &g.id)
            {
                errors.add(
                    Area::Skills,
                    tr!(
                        "skill group `{id}`: ruled out by `{quality}`",
                        id = g.id,
                        quality = q
                    ),
                );
            }
        }
    }

    /// Qualities that exclude each other, or are of no use to the character.
    fn quality_clash_report(&self, rules: &Rules, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let who = self.who();
        let unavailable = |s: &Skill| self.lacks_skill(rules, s);
        // SG p.176 / SG-DE p.206.
        if let Some(way) = self.qualities.iter().filter(|p| is_way(rules, p)).nth(1) {
            errors.add(Area::Quality(way.id.clone()), tr!("only one Way at a time"));
        }
        // Core p.76 / GRW p.86.
        if let Some(pick) = self.qualities.iter().filter(|p| p.mentor.is_some()).nth(1) {
            errors.add(
                Area::Quality(pick.id.clone()),
                tr!("only one mentor spirit at a time"),
            );
        }
        // Core p.81 / GRW p.92: never a group the character could not use anyway.
        for pick in &self.qualities {
            if let Some(g) = &pick.group
                && rules.members(g).any(unavailable)
            {
                errors.add(
                    Area::Quality(pick.id.clone()),
                    tr!(
                        "quality `{id}`: skill group `{group}` not available to {who}",
                        id = pick.id,
                        group = g,
                        who
                    ),
                );
            }
        }
        // Ruling (user, Q5): Spirit Affinity and Spirit Bane only on different types.
        let spirit = |id: QualityId| {
            let pick = self.qualities.iter().find(|p| p.id == id);
            pick.and_then(|p| p.spirit.as_deref())
        };
        if let Some(id) = spirit(QualityId::new("quality/spirit-affinity"))
            .filter(|&s| spirit(QualityId::new("quality/spirit-bane")) == Some(s))
        {
            errors.add(
                Area::Qualities,
                tr!(
                    "spirit affinity and spirit bane: both on spirit type `{id}`",
                    id
                ),
            );
        }
        // Ruling (user): Codeslinger and Codeblock only on actions the character can take.
        for id in self
            .qualities
            .iter()
            .filter_map(|p| p.matrix_action.as_ref())
        {
            let test = rules.matrix_actions.iter().find(|a| a.id == *id);
            if let Some(t) = test.and_then(|a| a.test.as_ref())
                && !self.attributes.contains_key(&t.attribute)
            {
                errors.add(
                    Area::Qualities,
                    tr!("matrix action `{id}`: not available to {who}", id, who),
                );
            }
        }
    }

    /// Spells, rituals and preparations.
    fn formula_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let creating = self.career.is_none();
        let who = self.who();
        // Ruling (user): each list needs the skill that uses it.
        let rituals = magic.rituals.iter();
        let rituals = rituals.filter(|pick| {
            let mut all = rules.rituals.iter();
            let ritual = all.find(|r| r.id == pick.id);
            ritual.is_some_and(|r| !self.can_perform(rules, r))
        });
        let lists = [
            (
                tr!("spells"),
                magic.spells.len(),
                SkillId::new("skill/spellcasting"),
            ),
            (
                tr!("preparations"),
                magic.preparations.len(),
                SkillId::new("skill/alchemy"),
            ),
            (
                tr!("rituals"),
                rituals.count(),
                SkillId::new("skill/ritual-spellcasting"),
            ),
        ];
        for (list, count, skill) in lists {
            if count > 0 && !self.skill_id_available(rules, &skill) {
                errors.add(
                    Area::Magic,
                    tr!(
                        "{list}: skill `{skill}` not available to {who}",
                        list,
                        skill,
                        who
                    ),
                );
            }
        }

        let learned = self.limited_formulae();
        let (free, max) = self.formula_limits(rules);
        // An adept only has the spells that qualities give, in play too.
        if learned > max && (creating || magic.kind == ADEPT) {
            errors.add(
                Area::Magic,
                tr!(
                    "spells, rituals and preparations: {learned}, at most {max}",
                    learned,
                    max
                ),
            );
        }
        if creating && learned < free {
            warnings.add(
                Area::Magic,
                tr!("{learned} of {free} free spells chosen", learned, free),
            );
        }

        let swapped = self.swapped_spells(rules);
        if creating && u16::from(magic.swapped_spells) > swapped {
            errors.add(
                Area::Magic,
                tr!(
                    "swapped spells: {count}, at most {max}",
                    count = magic.swapped_spells,
                    max = swapped
                ),
            );
        }
        let lost = self.swap_karma(rules) - self.karma(rules).swapped_spells;
        if creating && lost > 0 {
            warnings.add(Area::Magic, tr!("swapped spells: {lost} Karma lost", lost));
        }
    }

    /// Mentors whose advantage the aspect cannot use.
    fn aspect_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let warnings = &mut report.warnings;
        // Ruling Q3: aspected magicians get the magician advantage, flagged when
        // their aspect cannot use it.
        if let (ASPECTED_MAGICIAN, Some(aspect)) = (magic.kind.as_str(), &magic.aspect) {
            for pick in &self.qualities {
                let Some(mentor) = self.mentor(rules, pick) else {
                    continue;
                };
                let effects = magician_advantage(mentor, pick).into_iter().flatten();
                let mut skills = magician_skills(effects).peekable();
                // Nothing modelled, or no alternative picked yet.
                if skills.peek().is_none() {
                    continue;
                }
                let usable = skills.any(|id| {
                    rules
                        .skills
                        .iter()
                        .any(|s| s.id == id && s.group.as_ref() == Some(aspect))
                });
                if !usable {
                    warnings.add(
                        Area::Magic,
                        tr!(
                            "mentor `{id}`: magician advantage unusable with aspect `{aspect}`",
                            id = mentor.id,
                            aspect
                        ),
                    );
                }
            }
        }
    }

    /// Whether the character has the tradition it needs.
    fn follower_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let who = self.who();
        match (self.follows_tradition(rules), &magic.tradition) {
            (true, None) => errors.add(Area::Magic, tr!("{who}: needs a tradition", who)),
            // Ruling Q2: kept in the file, only flagged.
            (false, Some(t)) if !self.may_follow_tradition(rules) => warnings.add(
                Area::Magic,
                tr!("tradition `{id}`: not used by {who}", id = t, who),
            ),
            _ => {}
        }
    }

    /// Complex forms and sprites.
    fn resonance_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let creating = self.career.is_none();
        let who = self.who();
        let forms = magic.complex_forms.len();
        if forms > 0 && self.magic_attribute(rules) != Some(Attribute::Resonance) {
            errors.add(
                Area::Resonance,
                tr!("complex forms: not available to {who}", who),
            );
        }
        let (free, max) = self.complex_form_limits(rules);
        if forms > max {
            errors.add(
                Area::Resonance,
                tr!("complex forms: {forms}, at most {max}", forms, max),
            );
        }
        if creating && forms < free {
            warnings.add(
                Area::Resonance,
                tr!("{forms} of {free} free complex forms chosen", forms, free),
            );
        }

        let sprites = magic.sprites.len();
        if sprites > 0 && self.magic_attribute(rules) != Some(Attribute::Resonance) {
            errors.add(Area::Resonance, tr!("sprites: not available to {who}", who));
        }
        let max = self.sprites_max(rules);
        if sprites > max {
            errors.add(
                Area::Resonance,
                tr!("sprites: {sprites}, at most Logic {max}", sprites, max),
            );
        }
    }

    /// Who has adept powers and buys Power Points.
    fn power_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let creating = self.career.is_none();
        let who = self.who();
        let magic_rating = self.natural(rules, Attribute::Magic);
        if !magic.powers.is_empty() && !self.is_adept() {
            errors.add(
                Area::Powers,
                tr!("adept powers: not available to {who}", who),
            );
        }
        match magic.power_points {
            Some(_) if magic.kind != MYSTIC_ADEPT => errors.add(
                Area::Powers,
                tr!("power-points: only mystic adepts buy Power Points"),
            ),
            Some(points) if creating && points > magic_rating => errors.add(
                Area::Powers,
                tr!(
                    "power points: {points}, at most Magic {max}",
                    points,
                    max = magic_rating
                ),
            ),
            _ => {}
        }
    }

    /// The levels of adept powers.
    fn power_level_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let errors = &mut report.errors;
        let magic_rating = self.natural(rules, Attribute::Magic);
        for (i, pick) in magic.powers.iter().enumerate() {
            // Stacked picks are capped together, reported at the first.
            if pick.level.is_none() || magic.powers[..i].iter().any(|p| p.same_choice(pick)) {
                continue;
            }
            let level = self.stacked_level(pick);
            if level > magic_rating {
                errors.add(
                    Area::Powers,
                    tr!(
                        "power `{id}`: level {level}, at most Magic {max}",
                        id = pick.id,
                        level,
                        max = magic_rating
                    ),
                );
            }
            // `check` already reports a single pick over the cap; only stacked ones add up here.
            if let Some(max) = pick.power(rules).and_then(|p| p.max_level)
                && level > max
                && level > pick.level.unwrap_or(0)
            {
                errors.add(
                    Area::Powers,
                    tr!(
                        "power `{id}`: level {level}, at most {max}",
                        id = pick.id,
                        level,
                        max
                    ),
                );
            }
            if let Some((id, rating, max)) = self.improved_ability_max(rules, pick)
                && level > max
            {
                let problem = tr!(
                    "power `adept-power/improved-ability`: level {level}, at most {max} for `{id}` rated {rating}",
                    level,
                    max,
                    id,
                    rating
                );
                errors.add(Area::Powers, problem);
            }
        }
    }

    /// Way discounts, free powers and the Power Points spent.
    fn power_point_report(&self, rules: &Rules, magic: &Magic, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let discounts = magic.powers.iter().filter(|p| p.way).count();
        let max = self.way_discount_max(rules);
        if discounts > max {
            errors.add(
                Area::Powers,
                tr!("Way discounts: {discounts}, at most {max}", discounts, max),
            );
        }
        for free in self.mentor_powers(rules).1 {
            let powers: Vec<_> = free.powers.iter().map(|p| format!("`{p}`")).collect();
            warnings.add(
                Area::Powers,
                tr!(
                    "free power {powers} not picked",
                    powers = powers.join(tr!(" or "))
                ),
            );
        }
        let (spent, available) = self.power_points(rules);
        let atoned = available + f64::from(self.stricture_loss(Attribute::Magic));
        if spent > available {
            // What comes back with atonement is no reason to give up a power for good.
            let problems = match spent > atoned {
                true => errors,
                false => warnings,
            };
            problems.add(
                Area::Powers,
                tr!(
                    "Power Points: {spent} spent, {available} available",
                    spent = decimal(spent),
                    available = decimal(available)
                ),
            );
        } else if spent < available {
            warnings.add(
                Area::Powers,
                tr!(
                    "Power Points: {left} unspent",
                    left = decimal(available - spent)
                ),
            );
        }
    }

    /// What creation allows of contacts and qualities, its points, Karma and what the Karma
    /// turns into.
    fn budget_report(&self, rules: &Rules, report: &mut CreationReport) {
        let CreationReport { errors, warnings } = report;
        let limits = &rules.creation;
        self.contact_report(rules, errors);
        for c in &self.contacts {
            let limited = c.organization.is_none() && !self.is_high_contact(rules, c);
            if limited && c.karma(rules) > limits.contact_karma_max.into() {
                errors.add(
                    Area::Contacts,
                    tr!(
                        "contact `{name}`: more than {max} Karma",
                        name = contact_label(rules, c),
                        max = limits.contact_karma_max
                    ),
                );
            }
        }

        let karma = self.karma(rules);
        for (kind, spent, max) in [
            (
                tr!("positive"),
                karma.positive_qualities - karma.drake,
                limits.positive_quality_karma_max,
            ),
            (
                tr!("negative"),
                karma.negative_qualities,
                limits.negative_quality_karma_max,
            ),
        ] {
            if spent > u32::from(max) {
                errors.add(
                    Area::Qualities,
                    tr!(
                        "{kind} qualities: {spent} Karma, at most {max}",
                        kind,
                        spent,
                        max
                    ),
                );
            }
        }

        for Pool {
            name,
            area,
            used,
            available,
            exact,
        } in self.pools(rules)
        {
            if used > available || (exact && used < available) {
                errors.add(
                    area.clone(),
                    tr!(
                        "{name}: {used} spent, {available} available",
                        name = text(name),
                        used,
                        available
                    ),
                );
            } else if used < available {
                warnings.add(
                    area.clone(),
                    tr!(
                        "{name}: {left} unspent",
                        name = text(name),
                        left = available - used
                    ),
                );
            }
        }

        // Core p.88: group points can't raise single skills, nor skill points a
        // bought group; it can only be broken with Karma in step seven. The free
        // aspect group counts as bought (ruling, user 2026-12-19).
        if matches!(
            self.creation,
            Creation::Priority { .. } | Creation::SumToTen { .. }
        ) {
            for pick in &self.skills {
                let group = rules
                    .skills
                    .iter()
                    .find(|s| s.id == pick.id)
                    .and_then(|s| s.group.as_ref())
                    .filter(|g| self.group_rating(rules, g) > 0);
                if let Some(group) = group
                    && (pick.points > 0 || pick.specialization_points > 0)
                {
                    errors.add(
                        Area::Skills,
                        tr!(
                            "{label}: points can't raise the bought group `{group}`",
                            label = pick.label(),
                            group
                        ),
                    );
                }
            }
        }

        let most = self.gear_karma_max(rules);
        if self.gear_karma > most {
            errors.add(
                Area::Gear,
                tr!(
                    "nuyen: {karma} Karma converted, at most {max}",
                    karma = self.gear_karma,
                    max = most
                ),
            );
        }
        let level = self.level_rules(rules);
        let (spent, budget) = self.karma_budget(rules);
        let unspent = budget - spent;
        if unspent < 0 {
            errors.add(
                Area::Creation,
                tr!("Karma: {spent} spent, {budget} available", spent, budget),
            );
        }
        match level {
            // RF p.65 / SL-DE p.149: none carries over.
            None if unspent > 0 => {
                warnings.add(
                    Area::Creation,
                    tr!("Karma: {unspent} unspent, lost after creation", unspent),
                );
            }
            Some(level) => {
                let carry = i64::from(limits.karma_carry_over_max);
                if unspent > carry {
                    warnings.add(
                        Area::Creation,
                        tr!(
                            "Karma: {unspent} unspent, only {carry} carry over",
                            unspent,
                            carry
                        ),
                    );
                }
                let pool = budget + i64::from(karma.negative_qualities)
                    - i64::from(karma.positive_qualities);
                if pool > i64::from(level.karma_pool_max) {
                    let problem = tr!(
                        "Karma pool: {pool}, at most {max} (starting + negative - positive qualities)",
                        pool,
                        max = level.karma_pool_max
                    );
                    errors.add(Area::Creation, problem);
                }
            }
            None => {}
        }
    }

    /// Creation points used and available: the Priority/Sum to Ten pools, then
    /// the free knowledge points (every method).
    pub fn pools(&self, rules: &Rules) -> Vec<Pool> {
        let a = |attribute| u32::from(self.natural(rules, attribute));
        let free = (a(Attribute::Intuition) + a(Attribute::Logic))
            * u32::from(rules.creation.knowledge_points_per_attribute);
        // Core p.89 / GRW p.75: spent in the same way as other skill points.
        let ranks = self.knowledge_ranks(rules, |k, cost| u32::from(k.points) * cost.points);
        let specializations = self.knowledge.iter().map(|k| {
            let cost = self.knowledge_cost(rules, k);
            u32::from(k.specialization_points) * cost.specialization_points
        });
        let knowledge = ranks + specializations.sum::<u32>();
        let mut knowledge_used = knowledge;
        let mut pools = Vec::new();

        if let Creation::Priority { priorities: p, .. } | Creation::SumToTen { priorities: p, .. } =
            &self.creation
        {
            let attribute_points = |special: bool| -> u32 {
                self.attribute_points
                    .iter()
                    .filter(|(a, _)| {
                        matches!(a, Attribute::Edge | Attribute::Magic | Attribute::Resonance)
                            == special
                    })
                    .map(|(_, &n)| u32::from(n))
                    .sum()
            };
            // Core p.66 / GRW p.67: unspent special attribute points disappear.
            if let Some(&available) = rules.priority[&p.metatype]
                .special_attribute_points
                .get(&self.metatype)
            {
                pools.push(Pool {
                    name: "special attribute points",
                    area: Area::Attributes,
                    used: attribute_points(true),
                    available: u32::from(available),
                    exact: false,
                });
            }
            // Core p.88: knowledge beyond the free points costs skill points.
            knowledge_used = knowledge.min(free);
            let skill_points = knowledge - knowledge_used
                + self
                    .skills
                    .iter()
                    .map(|pick| {
                        let cost = self.skill_cost(rules, &pick.id);
                        u32::from(pick.points) * cost.points
                            + u32::from(pick.specialization_points) * cost.specialization_points
                    })
                    .sum::<u32>();
            // Core p.66 / p.88, GRW p.67: every point must be spent.
            let row = &rules.priority;
            for (name, area, used, available) in [
                (
                    "attribute points",
                    Area::Attributes,
                    attribute_points(false),
                    row[&p.attributes].attribute_points,
                ),
                (
                    "skill points",
                    Area::Skills,
                    skill_points,
                    row[&p.skills].skill_points,
                ),
                (
                    "skill group points",
                    Area::Skills,
                    self.skill_groups
                        .iter()
                        .map(|(g, &r)| {
                            u32::from(r.saturating_sub(self.free_group_rating(rules, g)))
                                * self.group_cost(rules, g).points
                        })
                        .sum(),
                    row[&p.skills].skill_group_points,
                ),
            ] {
                pools.push(Pool {
                    name,
                    area,
                    used,
                    available: u32::from(available),
                    exact: true,
                });
            }
        }

        pools.push(Pool {
            name: KNOWLEDGE_POINTS,
            area: Area::Knowledge,
            used: knowledge_used,
            available: free,
            exact: false,
        });
        let available = self.high_contact_karma(rules);
        if available > 0 {
            let contacts = self.contacts.iter();
            let high = contacts.filter(|c| self.is_high_contact(rules, c));
            pools.push(Pool {
                name: "influential contact points",
                area: Area::Contacts,
                used: high.map(|c| c.karma(rules)).sum(),
                available,
                exact: false,
            });
        }
        pools
    }

    /// What the character gets free of Karma, how much of it and how much it has: more
    /// than the free ones is no mistake, it costs Karma.
    pub fn free_of_karma(&self, rules: &Rules) -> [(&'static str, usize, usize); 3] {
        let magic = self.magic.as_ref();
        [
            (
                tr!("Free contacts"),
                self.free_contact_karma(rules) as usize,
                self.karma(rules).contacts as usize,
            ),
            (
                tr!("Free spells"),
                self.formula_limits(rules).0,
                self.limited_formulae(),
            ),
            (
                tr!("Free complex forms"),
                self.complex_form_limits(rules).0,
                magic.map_or(0, |m| m.complex_forms.len()),
            ),
        ]
    }

    /// Adds up to `times` points with `add` while the pool pays for them in full, without
    /// touching another pool. At half price every other point is free, also when none are left.
    /// In play there are none to spend.
    pub(crate) fn spend_points(
        &mut self,
        rules: &Rules,
        pool: &str,
        times: u8,
        add: impl Fn(&mut Character),
    ) {
        if self.career.is_some() {
            return;
        }
        for _ in 0..times {
            let before = self.pools(rules);
            let paying = |p: &Pool| p.name == pool && p.used <= p.available;
            if !before.iter().any(paying) {
                return;
            }
            let mut after = self.clone();
            add(&mut after);
            let paid = after.pools(rules).iter().zip(&before).all(|(new, old)| {
                if new.name == pool {
                    new.used <= new.available
                } else {
                    new.used == old.used
                }
            });
            if !paid {
                return;
            }
            *self = after;
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct CreationReport {
    pub errors: Vec<Problem>,
    /// Legal, but probably not what the player wants.
    pub warnings: Vec<Problem>,
}

/// Points over `available` are an error; under it a warning, or an error if `exact`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Pool {
    pub name: &'static str,
    #[serde(skip)]
    pub area: Area,
    pub used: u32,
    pub available: u32,
    pub exact: bool,
}

/// The skills whose tests a mentor's magician advantage changes.
// shortcut: reads `dice` and `spirit-services`, all that mentor advantages use; widen if one adds another.
fn magician_skills<'a>(effects: impl Iterator<Item = &'a Effect>) -> impl Iterator<Item = SkillId> {
    effects.flat_map(|effect| {
        let ids: Vec<SkillId> = match effect {
            Effect::Dice {
                pool: Some(PoolTarget::SpellCategory(_)),
                ..
            } => ["skill/spellcasting", "skill/ritual-spellcasting", "skill/alchemy"]
                .map(SkillId::new)
                .into(),
            Effect::Dice {
                pool: Some(PoolTarget::Skill(SkillRef::Id(id)) | PoolTarget::Spirit { skill: id, .. }),
                ..
            } => vec![id.clone()],
            Effect::Modify {
                stat: Stat::SpiritServices(_),
                ..
            } => vec![SkillId::new("skill/summoning")],
            _ => vec![],
        };
        ids
    })
}
