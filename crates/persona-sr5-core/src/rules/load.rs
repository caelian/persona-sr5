use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::{fmt, fs, io};

use serde::de::DeserializeOwned;

use super::*;
use crate::character::{GearPick, Level, Picked, Priority};
use crate::language::Language;
use crate::names::{DETAIL_LISTS, listed_specialization};

/// A defect in the data; `file` is relative to the data directory.
#[derive(Debug)]
pub struct LoadError {
    pub file: String,
    pub id: Option<String>,
    pub message: String,
}

impl LoadError {
    pub(super) fn new(file: &str, id: Option<&str>, message: impl Into<String>) -> Self {
        Self {
            file: file.to_owned(),
            id: id.map(str::to_owned),
            message: message.into(),
        }
    }
}

/// Whether a name is `name`, however that was typed.
fn same_name(name: &str) -> impl Fn(&str) -> bool {
    let name = name.trim().to_lowercase();
    move |other| other.to_lowercase() == name
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self.id {
            Some(id) => write!(f, "{}: {id}: {}", self.file, self.message),
            None => write!(f, "{}: {}", self.file, self.message),
        }
    }
}

pub(super) const POINT_BUY: &str = "build/point-buy.toml";
pub(super) const CREATION: &str = "build/creation.toml";
pub(super) const PRIORITY: &str = "build/priority.toml";

/// Categories that only suggest what the player may also write freely: they cite no book.
const SUGGESTIONS: [Category; 3] = [
    Category::Addictions,
    Category::ContactRoles,
    Category::KnowledgeSkills,
];

/// (category, id) -> ids of its parts (specializations, choices).
type Index<'a> = BTreeMap<(Category, &'a str), Vec<&'a str>>;

impl Rules {
    pub fn metatype(&self, id: &str) -> Option<&Metatype> {
        self.metatypes.iter().find(|m| m.id == id)
    }

    pub fn members<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a Skill> {
        self.skills
            .iter()
            .filter(move |s| s.group.as_deref() == Some(group))
    }

    pub fn load(dir: &Path) -> Result<Rules, Vec<LoadError>> {
        let mut files = BTreeMap::new();
        read_tree(dir, "", &mut files).map_err(|e| {
            vec![LoadError::new(
                &dir.display().to_string(),
                None,
                e.to_string(),
            )]
        })?;
        Self::from_files(files)
    }

    /// `files` maps paths relative to the data directory, `/`-separated, to contents.
    pub(super) fn from_files(mut files: BTreeMap<String, String>) -> Result<Rules, Vec<LoadError>> {
        let mut errors = Vec::new();
        let base = files.clone();
        let options = rule_files(&mut files, "options", &mut errors)
            .map(|(id, option)| RuleOption { id, ..option })
            .collect();
        let rulesets = rule_files(&mut files, "rulesets", &mut errors)
            .map(|(id, ruleset)| Ruleset { id, ..ruleset })
            .collect();
        let mut rules = Rules {
            books: list(&mut files, "books.toml", "book", &mut errors),
            metatypes: list(&mut files, "metatypes.toml", "metatype", &mut errors),
            magic_types: list(&mut files, "magic-types.toml", "magic-type", &mut errors),
            skill_groups: list(&mut files, "skill-groups.toml", "skill-group", &mut errors),
            skills: list(&mut files, "skills.toml", "skill", &mut errors),
            knowledge_skills: list(
                &mut files,
                "knowledge-skills.toml",
                "knowledge-skill",
                &mut errors,
            ),
            qualities: list(&mut files, "qualities.toml", "quality", &mut errors),
            contact_roles: list(
                &mut files,
                "contact-roles.toml",
                "contact-role",
                &mut errors,
            ),
            organizations: list(
                &mut files,
                "organizations.toml",
                "organization",
                &mut errors,
            ),
            conditions: list(&mut files, "conditions.toml", "condition", &mut errors),
            matrix_actions: list(
                &mut files,
                "matrix-actions.toml",
                "matrix-action",
                &mut errors,
            ),
            resonance_actions: list(
                &mut files,
                "resonance-actions.toml",
                "resonance-action",
                &mut errors,
            ),
            spells: list(&mut files, "spells.toml", "spell", &mut errors),
            rituals: list(&mut files, "rituals.toml", "ritual", &mut errors),
            metamagics: list(&mut files, "metamagics.toml", "metamagic", &mut errors),
            echoes: list(&mut files, "echoes.toml", "echo", &mut errors),
            enchantments: list(&mut files, "enchantments.toml", "enchantment", &mut errors),
            enhancements: list(&mut files, "enhancements.toml", "enhancement", &mut errors),
            magical_societies: list(
                &mut files,
                "magical-societies.toml",
                "magical-society",
                &mut errors,
            ),
            currencies: list(&mut files, "currencies.toml", "currency", &mut errors),
            spell_rules: list(&mut files, "spell-rules.toml", "spell-rule", &mut errors),
            rule_cards: list(&mut files, "rule-cards.toml", "rule-card", &mut errors),
            complex_forms: list(
                &mut files,
                "complex-forms.toml",
                "complex-form",
                &mut errors,
            ),
            sprites: list(&mut files, "sprites.toml", "sprite", &mut errors),
            sprite_powers: list(
                &mut files,
                "sprite-powers.toml",
                "sprite-power",
                &mut errors,
            ),
            adept_powers: list(&mut files, "adept-powers.toml", "adept-power", &mut errors),
            critter_powers: list(
                &mut files,
                "critter-powers.toml",
                "critter-power",
                &mut errors,
            ),
            spirits: list(&mut files, "spirits.toml", "spirit", &mut errors),
            elements: list(&mut files, "elements.toml", "element", &mut errors),
            drake_types: list(&mut files, "drake-types.toml", "drake-type", &mut errors),
            drake_powers: list(&mut files, "drake-powers.toml", "drake-power", &mut errors),
            traditions: list(&mut files, "traditions.toml", "tradition", &mut errors),
            mentor_spirits: list(&mut files, "mentor-spirits.toml", "mentor", &mut errors),
            gear_features: list(
                &mut files,
                "gear-features.toml",
                "gear-feature",
                &mut errors,
            ),
            gear: list(&mut files, "gear.toml", "gear", &mut errors),
            addictions: list(&mut files, "addictions.toml", "addiction", &mut errors),
            lifestyles: list(&mut files, "lifestyles.toml", "lifestyle", &mut errors),
            lifestyle_options: list(
                &mut files,
                "lifestyle-options.toml",
                "lifestyle-option",
                &mut errors,
            ),
            entertainments: list(
                &mut files,
                "entertainments.toml",
                "entertainment",
                &mut errors,
            ),
            point_buy: table(&mut files, POINT_BUY, &mut errors),
            creation: table(&mut files, CREATION, &mut errors),
            priority: table(&mut files, PRIORITY, &mut errors),
            options,
            rulesets,
            texts: BTreeMap::new(),
            files: Arc::new(base),
            patched: BTreeMap::new(),
            copies: Mutex::default(),
        };
        for (file, content) in &files {
            let text_file = match file.split('/').collect::<Vec<_>>()[..] {
                ["lang", lang, name] => name
                    .strip_suffix(".toml")
                    .and_then(Category::named)
                    .map(|category| (lang, category)),
                _ => None,
            };
            let Some((lang, category)) = text_file else {
                errors.push(LoadError::new(file, None, "unknown file"));
                continue;
            };
            let categories = rules.texts.entry(lang.to_owned()).or_default();
            match toml::from_str(content) {
                Ok(entries) => {
                    categories.insert(category, entries);
                }
                Err(e) => errors.push(LoadError::new(file, None, e.to_string())),
            }
        }
        rules.check(&mut errors);
        if errors.is_empty() {
            Ok(rules)
        } else {
            Err(errors)
        }
    }

    /// Entries and specializations without text in `lang`; English must have none.
    pub(crate) fn missing_text(&self, lang: &str) -> Vec<LoadError> {
        let texts = self.texts.get(lang);
        let mut missing = Vec::new();
        for ((category, id), parts) in self.index() {
            let file = format!("lang/{lang}/{category}.toml");
            match texts.and_then(|t| t.get(&category)).and_then(|t| t.get(id)) {
                None => missing.push(LoadError::new(&file, Some(id), "missing text")),
                Some(text) => {
                    let (names, kind) = text.parts(category);
                    for s in parts {
                        if !names.contains_key(s) {
                            let message = format!("missing {kind} `{s}`");
                            missing.push(LoadError::new(&file, Some(id), message));
                        }
                    }
                }
            }
        }
        missing
    }

    /// The entry's text in the language in use, else in English.
    pub fn text(&self, category: Category, id: &str) -> Option<&Text> {
        [Language::in_use().id(), "en"]
            .into_iter()
            .find_map(|lang| self.texts.get(lang)?.get(&category)?.get(id))
    }

    /// The category's texts in every language, those in the one in use first.
    fn in_languages(&self, category: Category) -> impl Iterator<Item = &BTreeMap<String, Text>> {
        let used = Language::in_use().id();
        let others = self.texts.iter().filter(move |(lang, _)| *lang != used);
        let all = self.texts.get(used).into_iter();
        let all = all.chain(others.map(|(_, texts)| texts));
        all.filter_map(move |texts| texts.get(&category))
    }

    /// The id of the specialization or choice of the entry `of` that has this name in some
    /// language.
    fn part_named(&self, category: Category, of: &str, name: &str) -> Option<&str> {
        let named = same_name(name);
        self.in_languages(category).find_map(|texts| {
            let mut parts = texts.get(of)?.parts(category).0.iter();
            Some(parts.find(|(_, name)| named(name))?.0.as_str())
        })
    }

    /// The item that is the same thing as the feature (its `same-as`), if one is sold.
    pub(crate) fn item_of_feature(&self, id: &str) -> Option<&str> {
        let feature = self.gear_features.iter().find(|f| f.id == id)?;
        feature.same_as.as_deref()
    }

    /// Whether `name` is the entry's in any language.
    fn is_named(&self, category: Category, id: &str, name: &str) -> bool {
        let named = same_name(name);
        self.texts
            .values()
            .filter_map(|texts| texts.get(&category)?.get(id))
            .any(|text| named(&text.name))
    }

    /// What a file meant by the text of a detail of the entry `of`: one of the `listed` ids, by
    /// id or name in any language, or the player's own.
    pub(crate) fn detail_meant(&self, of: (Category, &str), listed: &[&str], text: &str) -> Picked {
        let named = |id: &&&str| {
            let mut lists = DETAIL_LISTS.into_iter();
            lists.any(|list| self.is_named(list, id, text))
                // The books name the skill for Goring Horns "Horns".
                || self.quality_name_ends_in(id, text)
        };
        let id = listed.iter().find(|id| **id == text).copied();
        let id = id.or_else(|| {
            let part = self.part_named(of.0, of.1, text);
            part.filter(|id| listed.contains(id))
        });
        match id.or_else(|| listed.iter().find(named).copied()) {
            Some(id) => Picked::listed(id),
            None => Picked::custom(text),
        }
    }

    /// Whether the quality's name ends in `words` in any language.
    fn quality_name_ends_in(&self, id: &str, words: &str) -> bool {
        let words = words.trim().to_lowercase();
        let texts = self.texts.values();
        let mut names = texts.filter_map(|texts| texts.get(&Category::Qualities)?.get(id));
        !words.is_empty() && names.any(|text| text.name.to_lowercase().ends_with(&words))
    }

    /// The listed knowledge skill or language of that name in any language.
    pub(super) fn knowledge_named(&self, name: &str) -> Option<&KnowledgeSkill> {
        let mut listed = self.knowledge_skills.iter();
        listed.find(|k| self.is_named(Category::KnowledgeSkills, &k.id, name))
    }

    /// The listed role of a contact of that name in any language.
    pub(crate) fn contact_role_named(&self, name: &str) -> Option<&str> {
        let mut ids = self.contact_roles.iter().map(|r| r.id.as_str());
        ids.find(|id| self.is_named(Category::ContactRoles, id, name))
    }

    pub(crate) fn organization(&self, id: &str) -> Option<&Organization> {
        self.organizations.iter().find(|o| o.id == id)
    }

    pub fn knowledge_skill(&self, id: &str) -> Option<&KnowledgeSkill> {
        self.knowledge_skills.iter().find(|k| k.id == id)
    }

    /// The listed knowledge skills whose specializations the one with this `id` can have: itself,
    /// then those that answer its open ones.
    pub(crate) fn specializing(&self, id: &str) -> impl Iterator<Item = &KnowledgeSkill> {
        let skill = self.knowledge_skill(id);
        let open = skill.map_or(&[][..], |k| &k.specializations);
        let mut others = self.knowledge_skills.iter();
        let answering = std::iter::from_fn(move || {
            others.find(|k| k.answers.as_ref().is_some_and(|a| open.contains(a)))
        });
        skill.into_iter().chain(answering)
    }

    /// The knowledge skill or language that is meant by a text which may be its id, its name in
    /// any language, or the player's own.
    pub(crate) fn knowledge_meant(&self, text: &str) -> Picked {
        let listed = self.knowledge_skill(text);
        let listed = listed.or_else(|| self.knowledge_named(text));
        listed.map_or_else(|| Picked::custom(text), |k| Picked::listed(&*k.id))
    }

    /// The same for a specialization of the knowledge skill.
    pub(crate) fn knowledge_specialization_meant(&self, skill: &Picked, text: &str) -> Picked {
        let id = skill.id().unwrap_or_default();
        let listed = self.specializing(id).find_map(|k| {
            let mut ids = k.specializations.iter().map(String::as_str);
            let same = ids.find(|id| *id == text);
            same.or_else(|| self.part_named(Category::KnowledgeSkills, &k.id, text))
        });
        match listed.filter(|special| listed_specialization(self, id, special).is_some()) {
            Some(special) => Picked::listed(special),
            None => Picked::custom(text),
        }
    }

    /// Whether any language's text for the entry cites no book, Core or a book `allows`
    /// accepts (asked by original id; a translation counts as its original).
    pub fn entry_allowed(
        &self,
        category: Category,
        id: &str,
        allows: impl Fn(&str) -> bool,
    ) -> bool {
        let allowed = |source: &Source| {
            let book = self.original_book(&source.book);
            book == CORE_BOOK || allows(book)
        };
        self.texts
            .values()
            .filter_map(|texts| texts.get(&category)?.get(id))
            .any(|text| text.source.as_ref().is_none_or(allowed))
    }

    /// The original edition of `book`; itself unless it is a translation.
    pub fn original_book<'a>(&'a self, book: &'a str) -> &'a str {
        self.books
            .iter()
            .find(|b| b.id == book)
            .and_then(|b| b.translation_of.as_deref())
            .unwrap_or(book)
    }

    fn index(&self) -> Index<'_> {
        let none = Vec::new;
        let metatypes = self
            .metatypes
            .iter()
            .map(|m| ((Category::Metatypes, &*m.id), none()));
        let magic_types = self
            .magic_types
            .iter()
            .map(|m| ((Category::MagicTypes, &*m.id), none()));
        let groups = self
            .skill_groups
            .iter()
            .map(|g| ((Category::SkillGroups, &*g.id), none()));
        let skills = self.skills.iter().map(|s| {
            (
                (Category::Skills, &*s.id),
                s.specializations.iter().map(String::as_str).collect(),
            )
        });
        let knowledge_skills = self.knowledge_skills.iter().map(|k| {
            let specializations = k.specializations.iter().map(String::as_str);
            (
                (Category::KnowledgeSkills, &*k.id),
                specializations.collect(),
            )
        });
        let qualities = self.qualities.iter().map(|q| {
            let options = q.karma_parts.values().flatten().map(|o| &*o.id);
            let parts = q.karma_parts.keys().map(String::as_str).chain(options);
            let by_option = q.karma_parts.values().flatten().any(|o| o.detail);
            let detail = (q.detail || by_option).then_some("detail");
            let details = q.details.iter().map(String::as_str);
            let choices = q.choices.iter().flat_map(|c| {
                let options = match &c.of {
                    ChoiceOf::Spirits => &[][..],
                    ChoiceOf::Options(options) => options,
                };
                let options = options.iter().map(|o| o.id.as_str());
                std::iter::once("choice").chain(options)
            });
            (
                (Category::Qualities, &*q.id),
                parts.chain(detail).chain(details).chain(choices).collect(),
            )
        });
        let contact_roles = self.contact_roles.iter();
        let contact_roles = contact_roles.map(|r| ((Category::ContactRoles, &*r.id), none()));
        let organizations = self.organizations.iter();
        let organizations = organizations.map(|o| ((Category::Organizations, &*o.id), none()));
        let conditions = self
            .conditions
            .iter()
            .map(|c| ((Category::Conditions, &*c.id), none()));
        let matrix_actions = self
            .matrix_actions
            .iter()
            .map(|a| ((Category::MatrixActions, &*a.id), none()));
        let resonance_actions = self
            .resonance_actions
            .iter()
            .map(|a| ((Category::ResonanceActions, &*a.id), none()));
        let spells = self
            .spells
            .iter()
            .map(|s| ((Category::Spells, &*s.id), none()));
        let rituals = self
            .rituals
            .iter()
            .map(|r| ((Category::Rituals, &*r.id), none()));
        let metamagics = self
            .metamagics
            .iter()
            .map(|m| ((Category::Metamagics, &*m.id), none()));
        let echoes = self
            .echoes
            .iter()
            .map(|e| ((Category::Echoes, &*e.id), none()));
        let enchantments = self.enchantments.iter();
        let enchantments = enchantments.map(|e| ((Category::Enchantments, &*e.id), none()));
        let enhancements = self.enhancements.iter();
        let enhancements = enhancements.map(|e| ((Category::Enhancements, &*e.id), none()));
        let societies = self.magical_societies.iter();
        let societies = societies.map(|s| ((Category::MagicalSocieties, &*s.id), none()));
        let currencies = self.currencies.iter();
        let currencies = currencies.map(|c| ((Category::Currencies, &*c.id), none()));
        let spell_rules = self
            .spell_rules
            .iter()
            .map(|r| ((Category::SpellRules, &*r.id), none()));
        let rule_cards = self.rule_cards.iter().map(|card| {
            let rows = card.rows.iter().map(|row| row.id.as_str()).collect();
            ((Category::RuleCards, &*card.id), rows)
        });
        let complex_forms = self
            .complex_forms
            .iter()
            .map(|f| ((Category::ComplexForms, &*f.id), none()));
        let sprites = self
            .sprites
            .iter()
            .map(|s| ((Category::Sprites, &*s.id), none()));
        let sprite_powers = self
            .sprite_powers
            .iter()
            .map(|p| ((Category::SpritePowers, &*p.id), none()));
        let adept_powers = self.adept_powers.iter().map(|p| {
            let details = p.details.iter().map(String::as_str).collect();
            ((Category::AdeptPowers, &*p.id), details)
        });
        let critter_powers = self
            .critter_powers
            .iter()
            .map(|p| ((Category::CritterPowers, &*p.id), none()));
        let spirits = self.spirits.iter().map(|s| {
            let details = s.stats.iter().flat_map(|stats| &stats.details);
            (
                (Category::Spirits, &*s.id),
                details.map(String::as_str).collect(),
            )
        });
        let elements = self
            .elements
            .iter()
            .map(|e| ((Category::Elements, &*e.id), none()));
        let drake_types = self
            .drake_types
            .iter()
            .map(|d| ((Category::DrakeTypes, &*d.id), none()));
        let drake_powers = self
            .drake_powers
            .iter()
            .map(|p| ((Category::DrakePowers, &*p.id), none()));
        let traditions = self
            .traditions
            .iter()
            .map(|t| ((Category::Traditions, &*t.id), none()));
        let mentor_spirits = self.mentor_spirits.iter().map(|m| {
            let choices = m.all_choice.keys().chain(m.magician_choice.keys());
            let choices = choices.map(String::as_str).collect();
            ((Category::MentorSpirits, &*m.id), choices)
        });
        let gear_features = self
            .gear_features
            .iter()
            .map(|f| ((Category::GearFeatures, &*f.id), none()));
        let gear = self.gear.iter().map(|g| {
            let suggestions = g.suggestions.iter().map(String::as_str).collect();
            ((Category::Gear, &*g.id), suggestions)
        });
        let addictions = self
            .addictions
            .iter()
            .map(|a| ((Category::Addictions, &*a.id), none()));
        let lifestyles = self
            .lifestyles
            .iter()
            .map(|l| ((Category::Lifestyles, &*l.id), none()));
        let lifestyle_options = self
            .lifestyle_options
            .iter()
            .map(|o| ((Category::LifestyleOptions, &*o.id), none()));
        let entertainments = self
            .entertainments
            .iter()
            .map(|e| ((Category::Entertainments, &*e.id), none()));
        let options = self.options.iter().map(|o| {
            let choices = o.ids().filter(|id| *id != RAW).collect();
            ((Category::Options, &*o.id), choices)
        });
        let rulesets = self
            .rulesets
            .iter()
            .map(|r| ((Category::Rulesets, &*r.id), none()));
        metatypes
            .chain(magic_types)
            .chain(groups)
            .chain(skills)
            .chain(knowledge_skills)
            .chain(qualities)
            .chain(contact_roles)
            .chain(organizations)
            .chain(conditions)
            .chain(matrix_actions)
            .chain(resonance_actions)
            .chain(spells)
            .chain(rituals)
            .chain(metamagics)
            .chain(echoes)
            .chain(enchantments)
            .chain(enhancements)
            .chain(societies)
            .chain(currencies)
            .chain(spell_rules)
            .chain(rule_cards)
            .chain(complex_forms)
            .chain(sprites)
            .chain(sprite_powers)
            .chain(adept_powers)
            .chain(critter_powers)
            .chain(spirits)
            .chain(elements)
            .chain(drake_types)
            .chain(drake_powers)
            .chain(traditions)
            .chain(mentor_spirits)
            .chain(gear_features)
            .chain(gear)
            .chain(addictions)
            .chain(lifestyles)
            .chain(lifestyle_options)
            .chain(entertainments)
            .chain(options)
            .chain(rulesets)
            .collect()
    }

    fn check(&self, errors: &mut Vec<LoadError>) {
        self.check_options(errors);
        self.check_books(errors);
        let index = self.index();
        self.check_skills(&index, errors);
        self.check_organizations(&index, errors);
        self.check_lifestyles(&index, errors);
        self.check_spells(&index, errors);
        self.check_rule_cards(&index, errors);
        self.check_matrix(&index, errors);
        self.check_adept_powers(&index, errors);
        self.check_gear(&index, errors);
        self.check_traditions(&index, errors);
        self.check_mentors(&index, errors);
        self.check_drakes(&index, errors);
        self.check_effects(&index, errors);
        self.check_qualities(&index, errors);
        self.check_metatypes(&index, errors);
        self.check_magic_types(&index, errors);
        self.check_priorities(&index, errors);
        self.check_texts(&index, errors);
    }

    /// Books and the languages they are in.
    fn check_books(&self, errors: &mut Vec<LoadError>) {
        for book in &self.books {
            if !self.texts.contains_key(&book.language) {
                let message = format!("language `{0}` has no lang/{0} directory", book.language);
                errors.push(LoadError::new("books.toml", Some(&book.id), message));
            }
            if let Some(original) = &book.translation_of {
                let message = match self.books.iter().find(|b| b.id == *original) {
                    None => format!("translation of unknown book `{original}`"),
                    Some(b) if b.language == book.language => {
                        format!("translation of `{original}` in the same language")
                    }
                    Some(b) if b.translation_of.is_some() => {
                        format!("translation of `{original}`, itself a translation")
                    }
                    Some(_) => continue,
                };
                errors.push(LoadError::new("books.toml", Some(&book.id), message));
            }
        }
        if self.texts.contains_key("en") {
            errors.extend(self.missing_text("en"));
        } else {
            errors.push(LoadError::new(
                "lang/en",
                None,
                "English texts are required",
            ));
        }
    }

    /// Skills.
    fn check_skills(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for skill in &self.skills {
            let mut problems = Vec::new();
            if let Some(group) = &skill.group {
                require(index, Category::SkillGroups, group, &mut problems);
            }
            if let Some(requires) = &skill.requires {
                requirement_problems(requires, index, &mut problems);
            }
            report(errors, "skills.toml", &skill.id, problems);
        }
    }

    /// Organizations.
    fn check_organizations(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for organization in &self.organizations {
            let mut problems = Vec::new();
            if let Some(requires) = &organization.requires {
                requirement_problems(requires, index, &mut problems);
            }
            report(errors, "organizations.toml", &organization.id, problems);
        }
    }

    /// Lifestyles with their options and entertainments.
    fn check_lifestyles(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for lifestyle in &self.lifestyles {
            let mut problems = Vec::new();
            if let Some(next) = &lifestyle.next {
                require(index, Category::Lifestyles, next, &mut problems);
            }
            for id in &lifestyle.included {
                require(index, Category::LifestyleOptions, id, &mut problems);
            }
            report(errors, "lifestyles.toml", &lifestyle.id, problems);
        }
        for option in &self.lifestyle_options {
            let mut problems = Vec::new();
            for id in &option.excludes {
                require(index, Category::Entertainments, id, &mut problems);
            }
            for id in &option.excludes_options {
                require(index, Category::LifestyleOptions, id, &mut problems);
            }
            if let Some(id) = &option.only {
                require(index, Category::Lifestyles, id, &mut problems);
            }
            if let Some(requires) = &option.requires {
                requirement_problems(requires, index, &mut problems);
            }
            home_effect_problems(&option.effects, index, &mut problems);
            report(errors, "lifestyle-options.toml", &option.id, problems);
        }
        for entertainment in &self.entertainments {
            let mut problems = Vec::new();
            let lifestyles = [&entertainment.free_from, &entertainment.needs_lifestyle];
            for id in lifestyles.into_iter().flatten() {
                require(index, Category::Lifestyles, id, &mut problems);
            }
            if let Some(id) = &entertainment.replaces {
                require(index, Category::Entertainments, id, &mut problems);
            }
            home_effect_problems(&entertainment.effects, index, &mut problems);
            report(errors, "entertainments.toml", &entertainment.id, problems);
        }
    }

    /// Spells, rituals, and what initiates and submerged technomancers learn.
    fn check_spells(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for spell in &self.spells {
            let mut problems = Vec::new();
            let direct = spell.keywords.iter().any(|k| k == "direct");
            if spell.damage.is_some() && direct == spell.is_indirect() {
                problems.push("does damage, so it is either `direct` or `indirect`".to_owned());
            }
            let changed = spell.dv_modifier != 0 || spell.ap_modifier != 0 || spell.ignores_armor;
            if changed && !spell.is_indirect() {
                problems.push("only an `indirect` spell has a DV and AP to change".to_owned());
            }
            if let Some(requires) = &spell.requires {
                requirement_problems(requires, index, &mut problems);
            }
            report(errors, "spells.toml", &spell.id, problems);
        }
        for ritual in &self.rituals {
            let mut problems = Vec::new();
            if ritual.version == Some(SpellVersion::Attribute) {
                problems.push("a ritual has no `attribute` version".to_owned());
            }
            if let Some(requires) = &ritual.requires {
                requirement_problems(requires, index, &mut problems);
            }
            report(errors, "rituals.toml", &ritual.id, problems);
        }
        let metamagics = self.metamagics.iter().map(|m| ("metamagics.toml", m));
        let echoes = self.echoes.iter().map(|e| ("echoes.toml", e));
        for (file, metamagic) in metamagics.chain(echoes) {
            let mut problems = Vec::new();
            if let Some(requires) = &metamagic.requires {
                requirement_problems(requires, index, &mut problems);
            }
            if let Some(ritual) = &metamagic.ritual {
                require(index, Category::Rituals, ritual, &mut problems);
            }
            if let Some(spirit) = &metamagic.spirit {
                require(index, Category::Spirits, spirit, &mut problems);
            }
            if let Some(gear) = &metamagic.gear {
                require(index, Category::Gear, gear, &mut problems);
            }
            grade_effect_problems(&metamagic.effects, index, &mut problems);
            report(errors, file, &metamagic.id, problems);
        }
        for (file, techniques) in [
            ("enchantments.toml", &self.enchantments),
            ("enhancements.toml", &self.enhancements),
        ] {
            for technique in techniques {
                let mut problems = Vec::new();
                requirement_problems(&technique.requires, index, &mut problems);
                grade_effect_problems(&technique.effects, index, &mut problems);
                report(errors, file, &technique.id, problems);
            }
        }
    }

    /// Rule cards.
    fn check_rule_cards(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for card in &self.rule_cards {
            let mut problems = Vec::new();
            let rows = card.rows.iter();
            for fact in rows.flat_map(|row| row.needs.iter().chain(&row.unless)) {
                self.fact_problems(fact, index, &mut problems);
            }
            report(errors, "rule-cards.toml", &card.id, problems);
        }
    }

    /// Actions in the Matrix, and sprites.
    fn check_matrix(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for action in &self.matrix_actions {
            let mut problems = Vec::new();
            if let Some(test) = &action.test {
                require(index, Category::Skills, &test.skill, &mut problems);
            }
            report(errors, "matrix-actions.toml", &action.id, problems);
        }
        for action in &self.resonance_actions {
            let mut problems = Vec::new();
            if let Some(test) = &action.test {
                require(index, Category::Skills, &test.skill, &mut problems);
            }
            report(errors, "resonance-actions.toml", &action.id, problems);
        }
        for sprite in &self.sprites {
            let mut problems = Vec::new();
            for id in &sprite.skills {
                require(index, Category::Skills, id, &mut problems);
            }
            for id in &sprite.powers {
                require(index, Category::SpritePowers, id, &mut problems);
            }
            report(errors, "sprites.toml", &sprite.id, problems);
        }
        for power in &self.sprite_powers {
            let mut problems = Vec::new();
            if let Some(test) = &power.test {
                require(index, Category::Skills, &test.skill, &mut problems);
            }
            report(errors, "sprite-powers.toml", &power.id, problems);
        }
    }

    /// Adept powers.
    fn check_adept_powers(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for power in &self.adept_powers {
            let costs = [
                power.cost.is_some(),
                power.per_level.is_some(),
                !power.levels.is_empty(),
            ];
            let mut problems = Vec::new();
            if costs.iter().filter(|&&set| set).count() != 1 {
                problems.push("needs exactly one of `cost`, `per-level`, `levels`".to_owned());
            }
            // ponytail: quarters add up exactly in f64; a cost in thirds would need an exact type.
            let costs = power
                .cost
                .iter()
                .chain(&power.per_level)
                .chain(&power.levels);
            if costs
                .into_iter()
                .any(|&c| c <= 0.0 || (c * 4.0).fract() != 0.0)
            {
                problems.push("costs are positive multiples of 0.25 Power Points".to_owned());
            }
            if power
                .max_level
                .is_some_and(|max| max == 0 || power.per_level.is_none())
            {
                problems.push("`max-level` is at least 1 and goes with `per-level`".to_owned());
            }
            if let Some(requires) = &power.requires {
                requirement_problems(requires, index, &mut problems);
            }
            if (power.choice == Some(PowerChoice::Skill)) == power.skills.is_empty() {
                problems.push("`skills` goes with a `skill` choice, and only there".to_owned());
            }
            if power.toxic_elements && power.choice != Some(PowerChoice::Element) {
                problems.push("`toxic-elements` goes with an `element` choice".to_owned());
            }
            for set in &power.skills {
                if matches!(set, SkillSet::Group(SkillRef::Chosen)) {
                    problems.push("a power cannot use the `chosen` group".to_owned());
                }
                skill_set_problems(Some(set), index, &mut problems);
            }
            for id in &power.except {
                require(index, Category::Skills, id, &mut problems);
            }
            if !power.details.is_empty() && power.choice != Some(PowerChoice::Detail) {
                problems.push("`details` goes with a `detail` choice".to_owned());
            }
            let parts = PartOptions::from([detail_options(&power.details)]);
            let effects = &power.effects;
            effect_problems(effects, false, 0, Some(&parts), true, index, &mut problems);
            let gives = |e: &Effect| matches!(e, Effect::Grant { .. } | Effect::Choose { .. });
            if power.effects.iter().any(gives) {
                problems.push("a power cannot `grant` or `choose`".to_owned());
            }
            if let Some(weapon) = &power.weapon {
                weapon_problems(weapon, index, &mut problems);
            }
            let choice = power.choice;
            if chooses_skill(&power.effects) && choice != Some(PowerChoice::Skill) {
                problems.push("the `chosen` skill needs a `skill` choice".to_owned());
            }
            if chooses_attribute(&power.effects) && choice != Some(PowerChoice::Attribute) {
                problems.push("the `chosen` attribute needs an `attribute` choice".to_owned());
            }
            if chooses_limit(&power.effects) && choice != Some(PowerChoice::Limit) {
                problems.push("the `chosen` limit needs a `limit` choice".to_owned());
            }
            pick_only_choice_problems(&power.effects, "power", &mut problems);
            report(errors, "adept-powers.toml", &power.id, problems);
        }
    }

    /// Gear and its features.
    fn check_gear(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for GearFeature { id, same_as } in &self.gear_features {
            let mut problems = Vec::new();
            if !["feature/", "wifi/"].iter().any(|k| id.starts_with(k)) {
                problems.push("its id needs to start with `feature/` or `wifi/`".to_owned());
            }
            if let Some(item) = same_as {
                require(index, Category::Gear, item, &mut problems);
            }
            report(errors, "gear-features.toml", id, problems);
        }
        for item in &self.gear {
            let mut problems = item.problems();
            if let Some(Fits::Item(id)) = &item.fits {
                require(index, Category::Gear, id, &mut problems);
            }
            let others = item.includes.iter().chain(&item.needs);
            let others = others.chain(&item.excludes).chain(&item.wifi_with);
            for id in others.chain(&item.conflicts) {
                require(index, Category::Gear, id, &mut problems);
            }
            for id in &item.conflicts {
                let other = self.gear.iter().find(|g| g.id == *id);
                if other.is_some_and(|g| !g.conflicts.contains(&item.id)) {
                    problems.push(format!("`{id}` does not list it in `conflicts`"));
                }
            }
            if let Some(id) = &item.wifi_with {
                let other = self.gear.iter().find(|g| g.id == *id);
                if other.is_some_and(|g| g.wifi_with.as_ref() != Some(&item.id)) {
                    problems.push(format!("`{id}` does not list it in `wifi-with`"));
                }
            }
            for id in &item.replaces {
                require(index, Category::Qualities, id, &mut problems);
            }
            let ratings = item.ratings.map_or(0, |[_, top]| usize::from(top));
            let drug = item.drug.iter().flat_map(|d| [&d.effects, &d.afterwards]);
            for effects in [&item.effects, &item.wifi_effects].into_iter().chain(drug) {
                effect_problems(effects, false, ratings, None, true, index, &mut problems);
            }
            for weapon in &item.weapons {
                weapon_problems(weapon, index, &mut problems);
            }
            if let Some(vehicle) = &item.vehicle {
                let (skill, special) = (&vehicle.skill, &vehicle.specializations);
                require(index, Category::Skills, skill, &mut problems);
                specializations_exist(index, skill, special, &mut problems);
            }
            let usages = item.weapons.iter().filter_map(|w| w.usage.as_ref());
            for id in item
                .features
                .iter()
                .chain(&item.wifi_features)
                .chain(usages)
            {
                require(index, Category::GearFeatures, id, &mut problems);
            }
            report(errors, "gear.toml", &item.id, problems);
        }
    }

    /// Spirits and traditions.
    fn check_traditions(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for spirit in &self.spirits {
            let mut problems = Vec::new();
            if let Some(stats) = &spirit.stats {
                for id in &stats.skills {
                    require(index, Category::Skills, id, &mut problems);
                }
                for id in stats.powers.iter().chain(&stats.optional) {
                    require(index, Category::CritterPowers, id, &mut problems);
                }
                let has = |power| {
                    stats
                        .powers
                        .iter()
                        .chain(&stats.optional)
                        .any(|id| id == power)
                };
                if has(ENHANCED_SENSES) != stats.senses.is_some() {
                    problems.push(format!("`senses` go with `{ENHANCED_SENSES}`"));
                }
                if has(SKILL_POWER) == stats.skill_of.is_empty() {
                    problems.push(format!("`skill-of` goes with `{SKILL_POWER}`"));
                }
            }
            report(errors, "spirits.toml", &spirit.id, problems);
        }
        for tradition in &self.traditions {
            let mut problems = Vec::new();
            if let Some(s) = &tradition.spirits {
                for id in s.types() {
                    if id != ANY_SPIRIT {
                        require(index, Category::Spirits, id, &mut problems);
                    }
                }
            }
            for id in &tradition.free_qualities {
                require(index, Category::Qualities, id, &mut problems);
            }
            for free in &tradition.adept {
                self.free_power_problems(free, index, &mut problems);
            }
            report(errors, "traditions.toml", &tradition.id, problems);
        }
    }

    /// Mentor spirits.
    fn check_mentors(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for mentor in &self.mentor_spirits {
            let mut problems = Vec::new();
            if let Some(requires) = &mentor.requires {
                requirement_problems(requires, index, &mut problems);
            }
            if mentor.magician_choice.len() == 1 {
                problems.push("`magician-choice` needs two alternatives".to_owned());
            }
            if mentor.all_choice.len() == 1 {
                problems.push("`all-choice` needs two alternatives".to_owned());
            }
            if !mentor.all_choice.is_empty() && !mentor.magician_choice.is_empty() {
                problems.push("a pick names one of `all-choice` or `magician-choice`".to_owned());
            }
            let lists: Vec<_> = [&mentor.all, &mentor.magician, &mentor.disadvantage]
                .into_iter()
                .chain(mentor.all_choice.values())
                .chain(mentor.magician_choice.values())
                .collect();
            for effects in &lists {
                effect_problems(effects, false, 0, None, false, index, &mut problems);
                self.grant_problems(effects, &mut problems);
                pick_only_choice_problems(effects, "mentor", &mut problems);
            }
            if lists[1..].iter().any(|effects| chooses_skill(effects)) {
                problems.push("only `all` can use the `chosen` skill".to_owned());
            }
            if chooses_skill(&mentor.all) == mentor.skill_choice.is_empty() {
                problems.push("`skill-choice` goes with a `chosen` skill in `all`".to_owned());
            }
            active_set_problems(&mentor.skill_choice, "skill-choice", index, &mut problems);
            for free in &mentor.adept {
                self.free_power_problems(free, index, &mut problems);
            }
            for id in mentor.test.iter().flat_map(|t| &t.when) {
                require(index, Category::Conditions, id, &mut problems);
            }
            report(errors, "mentor-spirits.toml", &mentor.id, problems);
        }
    }

    /// Drake types and powers.
    fn check_drakes(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for drake in &self.drake_types {
            let mut problems = Vec::new();
            for id in &drake.powers {
                require(index, Category::DrakePowers, id, &mut problems);
            }
            report(errors, "drake-types.toml", &drake.id, problems);
        }
        for power in &self.drake_powers {
            let mut problems = Vec::new();
            for id in &power.types {
                require(index, Category::DrakeTypes, id, &mut problems);
            }
            report(errors, "drake-powers.toml", &power.id, problems);
        }
    }

    /// The effects of metatypes, traditions, drake powers and qualities.
    fn check_effects(&self, index: &Index, errors: &mut Vec<LoadError>) {
        let metatypes = self.metatypes.iter().map(|m| {
            (
                "metatypes.toml",
                "metatype",
                &*m.id,
                &m.effects,
                None,
                0,
                None,
            )
        });
        let traditions = self.traditions.iter().map(|t| {
            (
                "traditions.toml",
                "tradition",
                &*t.id,
                &t.effects,
                None,
                0,
                None,
            )
        });
        let drake_powers = self.drake_powers.iter().map(|p| {
            (
                "drake-powers.toml",
                "drake power",
                &*p.id,
                &p.effects,
                None,
                0,
                None,
            )
        });
        let qualities = self.qualities.iter().map(|q| {
            let requires = q.requires.as_ref();
            let parts = q.karma_parts.iter().map(|(part, options)| {
                let options = options.iter().map(|o| o.id.as_str());
                (part.as_str(), options.collect())
            });
            (
                "qualities.toml",
                "quality",
                &*q.id,
                &q.effects,
                requires,
                q.ratings.len(),
                Some(parts.chain([detail_options(&q.details)]).collect()),
            )
        });
        let entries = metatypes
            .chain(traditions)
            .chain(drake_powers)
            .chain(qualities);
        for (file, who, id, effects, requires, ratings, parts) in entries {
            let mut problems = Vec::new();
            effect_problems(
                effects,
                false,
                ratings,
                parts.as_ref(),
                false,
                index,
                &mut problems,
            );
            self.grant_problems(effects, &mut problems);
            // Only a quality pick can name the skill.
            if parts.is_none() && chooses_skill(effects) {
                problems.push(format!("a {who} cannot use the `chosen` skill"));
            }
            if parts.is_none() && chooses_group(effects) {
                problems.push(format!("a {who} cannot use the `chosen` group"));
            }
            if parts.is_none() && chooses_matrix_action(effects) {
                problems.push(format!("a {who} cannot use the `chosen` Matrix action"));
            }
            if parts.is_none() && chooses_spirit(effects) {
                problems.push(format!("a {who} cannot use the `chosen` spirit"));
            }
            if let Some(requires) = requires {
                requirement_problems(requires, index, &mut problems);
            }
            report(errors, file, id, problems);
        }
    }

    /// What qualities cost, give and let choose.
    fn check_qualities(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for q in &self.qualities {
            let mut problems = Vec::new();
            for given in q.gear.iter().flat_map(GearPick::all) {
                require(index, Category::Gear, &given.id, &mut problems);
                if !given.factory {
                    problems.push(format!("`{}` has to be marked `factory`", given.id));
                }
            }
            let costs = [
                q.karma.is_some(),
                !q.ratings.is_empty(),
                !q.karma_parts.is_empty(),
            ];
            if costs.iter().filter(|&&set| set).count() > 1 {
                problems.push("sets more than one of `karma`, `ratings`, `karma-parts`".to_owned());
            }
            for (part, options) in &q.karma_parts {
                if options.is_empty() {
                    problems.push(format!("karma part `{part}` has no options"));
                }
                let mut seen = BTreeSet::new();
                for option in options.iter().filter(|o| !seen.insert(&o.id)) {
                    problems.push(format!("karma part `{part}` lists `{}` twice", option.id));
                }
                for requires in options.iter().filter_map(|o| o.requires.as_ref()) {
                    requirement_problems(requires, index, &mut problems);
                }
                for book in options.iter().filter_map(|o| o.book.as_ref()) {
                    if !self.books.iter().any(|b| b.id == *book) {
                        problems.push(format!("`{book}` not found in books"));
                    }
                }
            }
            if let Some(choices) = &q.choices {
                if let ChoiceCount::PerRanks { skill, .. } = &choices.count {
                    require(index, Category::Skills, skill, &mut problems);
                }
                if let ChoiceOf::Options(options) = &choices.of {
                    for requires in options.iter().filter_map(|o| o.requires.as_ref()) {
                        requirement_problems(requires, index, &mut problems);
                    }
                }
            }
            if let Some(weapon) = &q.weapon {
                weapon_problems(weapon, index, &mut problems);
            }
            if let Some(way) = &q.way {
                self.way_problems(way, index, &mut problems);
            }
            for id in q.mastery.iter().flat_map(|m| &m.traditions) {
                require(index, Category::Traditions, id, &mut problems);
            }
            if let Some(drake) = &q.drake {
                require(index, Category::Elements, &drake.element, &mut problems);
            }
            report(errors, "qualities.toml", &q.id, problems);
        }
    }

    /// What metatypes cost with each creation method.
    fn check_metatypes(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for id in self.point_buy.metatype_karma.keys() {
            let mut problems = Vec::new();
            require(index, Category::Metatypes, id, &mut problems);
            report(errors, POINT_BUY, id, problems);
        }
        for m in &self.metatypes {
            if let Some(base) = &m.variant_of {
                let base = self.metatype(base);
                if base.is_none_or(|b| b.variant_of.is_some()) {
                    let problem = "`variant-of` is not a metatype of its own";
                    errors.push(LoadError::new("metatypes.toml", Some(&m.id), problem));
                }
            }
            if !self.point_buy.metatype_karma.contains_key(&m.id) {
                errors.push(LoadError::new(
                    POINT_BUY,
                    Some(&m.id),
                    "no `metatype-karma`",
                ));
            }
            if !self
                .priority
                .values()
                .any(|row| row.special_attribute_points.contains_key(&m.id))
            {
                errors.push(LoadError::new(PRIORITY, Some(&m.id), "at no priority"));
            }
        }
    }

    /// Magic types, and what they cost with each creation method.
    fn check_magic_types(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for id in self.point_buy.magic_type_karma.keys() {
            let mut problems = Vec::new();
            require(index, Category::MagicTypes, id, &mut problems);
            report(errors, POINT_BUY, id, problems);
        }
        for m in &self.magic_types {
            if !self.point_buy.magic_type_karma.contains_key(&m.id) {
                errors.push(LoadError::new(
                    POINT_BUY,
                    Some(&m.id),
                    "no `magic-type-karma`",
                ));
            }
            if !matches!(m.attribute, Attribute::Magic | Attribute::Resonance) {
                errors.push(LoadError::new(
                    "magic-types.toml",
                    Some(&m.id),
                    "`attribute` is not magic or resonance",
                ));
            }
            let mut problems = Vec::new();
            for group in &m.aspects {
                require(index, Category::SkillGroups, group, &mut problems);
            }
            report(errors, "magic-types.toml", &m.id, problems);
            if !self
                .priority
                .values()
                .any(|row| row.magic.contains_key(&m.id))
            {
                errors.push(LoadError::new(PRIORITY, Some(&m.id), "at no priority"));
            }
        }
    }

    /// The priority table and the play levels.
    fn check_priorities(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for letter in [
            Priority::A,
            Priority::B,
            Priority::C,
            Priority::D,
            Priority::E,
        ] {
            match self.priority.get(&letter) {
                None => errors.push(LoadError::new(PRIORITY, None, format!("no `{letter:?}`"))),
                Some(row) => {
                    for level in [Level::Street, Level::Standard, Level::Prime] {
                        if !row.resources.contains_key(&level) {
                            let problem = format!("no {level:?} resources at `{letter:?}`");
                            errors.push(LoadError::new(PRIORITY, None, problem));
                        }
                    }
                    for id in row.special_attribute_points.keys() {
                        let mut problems = Vec::new();
                        require(index, Category::Metatypes, id, &mut problems);
                        report(errors, PRIORITY, id, problems);
                    }
                    for (id, option) in &row.magic {
                        let mut problems = Vec::new();
                        require(index, Category::MagicTypes, id, &mut problems);
                        let choices = [&option.free_skills, &option.free_skill_groups];
                        for choice in choices.into_iter().flatten() {
                            for group in &choice.groups {
                                require(index, Category::SkillGroups, group, &mut problems);
                            }
                            if choice.category.is_some() && !choice.groups.is_empty() {
                                problems.push("sets both `category` and `groups`".to_owned());
                            }
                        }
                        report(errors, PRIORITY, id, problems);
                    }
                }
            }
        }
        for level in [Level::Street, Level::Standard, Level::Prime] {
            if !self.creation.level.contains_key(&level) {
                let message = format!("no `level.{}`", format!("{level:?}").to_lowercase());
                errors.push(LoadError::new(CREATION, None, message));
            }
        }
    }

    /// The texts of all languages.
    fn check_texts(&self, index: &Index, errors: &mut Vec<LoadError>) {
        for (lang, categories) in &self.texts {
            for (category, entries) in categories {
                let file = format!("lang/{lang}/{category}.toml");
                for (id, text) in entries {
                    let mut problems = Vec::new();
                    match index.get(&(*category, id.as_str())) {
                        None => problems.push(format!("`{id}` not found in {category}")),
                        Some(parts) => {
                            let (names, kind) = text.parts(*category);
                            for s in names.keys().chain(text.choice_notes.keys()) {
                                if !parts.contains(&s.as_str()) {
                                    problems.push(format!("unknown {kind} `{s}`"));
                                }
                            }
                        }
                    }
                    if let Some(further) = &text.further {
                        let mut books = self.books.iter().filter(|b| b.language == *lang);
                        if !books.any(|b| b.id == further.book) {
                            problems.push(format!("no book `{}` in `{lang}`", further.book));
                        }
                    }
                    let Some(source) = &text.source else {
                        if !SUGGESTIONS.contains(category) {
                            problems.push("missing source".to_owned());
                        }
                        report(errors, &file, id, problems);
                        continue;
                    };
                    let book = &source.book;
                    match self.books.iter().find(|b| b.id == *book) {
                        None => problems.push(format!("unknown book `{book}`")),
                        // English is required, so an entry printed only in another
                        // language's book cites that book in English too.
                        Some(b)
                            if b.language != *lang
                                && !(lang == "en"
                                    && self
                                        .texts
                                        .get(&b.language)
                                        .and_then(|t| t.get(category)?.get(id))
                                        .and_then(|t| t.source.as_ref())
                                        .is_some_and(|s| s.book == *book)) =>
                        {
                            problems.push(format!("book `{book}` is in `{}`", b.language));
                        }
                        Some(_) => {}
                    }
                    report(errors, &file, id, problems);
                }
            }
        }
    }
}

pub(super) fn report(errors: &mut Vec<LoadError>, file: &str, id: &str, problems: Vec<String>) {
    errors.extend(
        problems
            .into_iter()
            .map(|p| LoadError::new(file, Some(id), p)),
    );
}

impl Rules {
    /// Unknown ids in what a row of a rule card depends on.
    fn fact_problems(&self, fact: &CardFact, index: &Index, problems: &mut Vec<String>) {
        match fact {
            CardFact::Any(all) => {
                for fact in all {
                    self.fact_problems(fact, index, problems);
                }
            }
            CardFact::Book(id) if !self.books.iter().any(|b| b.id == *id) => {
                problems.push(format!("unknown book `{id}`"));
            }
            CardFact::Trained(id) | CardFact::Wields(id) => {
                require(index, Category::Skills, id, problems)
            }
            CardFact::Requires(requirement) => requirement_problems(requirement, index, problems),
            CardFact::Book(_)
            | CardFact::Fires(_)
            | CardFact::MountedWeapon
            | CardFact::Magic
            | CardFact::Resonance
            | CardFact::Spells
            | CardFact::Persona
            | CardFact::Aid(_) => {}
        }
    }

    fn way_problems(&self, way: &Way, index: &Index, problems: &mut Vec<String>) {
        if !way.powers.is_empty() && !way.except.is_empty() {
            problems.push("`way` takes `powers` or `except`, not both".to_owned());
        }
        for id in &way.except {
            require(index, Category::AdeptPowers, id, problems);
        }
        for id in &way.foci {
            require(index, Category::Gear, id, problems);
        }
        active_set_problems(&way.qi_foci, "qi-foci", index, problems);
        for listed in &way.powers {
            active_set_problems(&listed.skills, "skills", index, problems);
            let narrows = [
                (!listed.skills.is_empty(), PowerChoice::Skill),
                (!listed.limits.is_empty(), PowerChoice::Limit),
            ];
            self.narrowed_power(&listed.id, narrows, problems);
        }
    }

    /// The power an entry names; the choices it narrows must be the power's.
    fn narrowed_power(
        &self,
        id: &str,
        narrows: [(bool, PowerChoice); 2],
        problems: &mut Vec<String>,
    ) -> Option<&AdeptPower> {
        let power = self.adept_powers.iter().find(|p| p.id == id);
        match power {
            None => problems.push(format!("unknown adept power `{id}`")),
            Some(p) if narrows.iter().any(|&(set, c)| set && p.choice != Some(c)) => {
                problems.push(format!("`{id}` takes no such choice"))
            }
            Some(_) => {}
        }
        power
    }

    fn free_power_problems(&self, free: &MentorPower, index: &Index, problems: &mut Vec<String>) {
        // One of the alternatives may be without the choice (Marmot's Motion Sense).
        let takes = |choice| {
            let mut powers = self.adept_powers.iter();
            powers.any(|p| free.power.contains(&p.id) && p.choice == Some(choice))
        };
        let narrows = [
            (!free.skills.is_empty(), PowerChoice::Skill),
            (free.attribute.is_some(), PowerChoice::Attribute),
        ]
        .map(|(set, choice)| (set && !takes(choice), choice));
        active_set_problems(&free.skills, "skills", index, problems);
        for id in &free.power {
            let power = self.narrowed_power(id, narrows, problems);
            if free.level.is_some() && power.is_some_and(|p| p.per_level.is_none()) {
                problems.push(format!("`{id}` takes no free level"));
            }
            // Whole picks use up any budget that is a multiple of the cost.
            if let (Some(points), Some(power)) = (free.points, power)
                && power
                    .cost
                    .or(power.per_level)
                    .is_none_or(|cost| points <= 0.0 || points % cost != 0.0)
            {
                problems.push(format!("`{id}` does not divide {points} Power Points"));
            }
        }
        if free.level.is_some() && free.points.is_some() {
            problems.push("a free power takes `level` or `points`".to_owned());
        }
    }

    /// A `grant` names one option for each karma part of the quality, or none, and the
    /// detail of a quality that takes one.
    fn grant_problems(&self, effects: &[Effect], problems: &mut Vec<String>) {
        for effect in effects {
            let Effect::Grant {
                quality,
                detail,
                parts,
            } = effect
            else {
                continue;
            };
            let Some(q) = self.qualities.iter().find(|q| q.id == *quality) else {
                continue;
            };
            if !parts.is_empty() && !q.parts_valid(parts) {
                problems.push(format!(
                    "`grant` of `{quality}` must name one option for each karma part"
                ));
            }
            if !detail.as_ref().map_or(!q.detail, |d| q.details.contains(d)) {
                problems.push(format!(
                    "`grant` of `{quality}` must name one of its `details`"
                ));
            }
        }
    }
}

fn require(index: &Index, category: Category, id: &str, problems: &mut Vec<String>) {
    if !index.contains_key(&(category, id)) {
        problems.push(format!("`{id}` not found in {category}"));
    }
}

/// Unknown ids in a way to attack.
fn weapon_problems(weapon: &Weapon, index: &Index, problems: &mut Vec<String>) {
    require(index, Category::Skills, &weapon.skill, problems);
    if let Some(Fires::Items(ids)) = &weapon.fires {
        for id in ids {
            require(index, Category::Gear, id, problems);
        }
    }
    specializations_exist(index, &weapon.skill, &weapon.specializations, problems);
}

/// Nothing for an unknown skill, which is a problem of its own.
fn specializations_exist(index: &Index, skill: &str, ids: &[String], problems: &mut Vec<String>) {
    let known = index.get(&(Category::Skills, skill));
    for id in ids {
        if known.is_some_and(|parts| !parts.contains(&id.as_str())) {
            problems.push(format!("skill `{skill}` has no specialization `{id}`"));
        }
    }
}

/// Karma part, or `detail`, -> its options.
type PartOptions<'a> = BTreeMap<&'a str, Vec<&'a str>>;

fn detail_options(details: &[String]) -> (&'static str, Vec<&str>) {
    ("detail", details.iter().map(String::as_str).collect())
}

/// `ratings` is the entry's highest rating, 0 when it has none.
fn effect_problems(
    effects: &[Effect],
    in_choose: bool,
    ratings: usize,
    parts: Option<&PartOptions>,
    power: bool,
    index: &Index,
    problems: &mut Vec<String>,
) {
    for effect in effects {
        if let Effect::TrustFund(funds) = effect {
            for (option, fund) in funds {
                require(index, Category::Lifestyles, &fund.lifestyle, problems);
                let mut options = parts.iter().flat_map(|parts| parts.values());
                if !options.any(|options| options.contains(&option.as_str())) {
                    problems.push(format!("no karma part has the option `{option}`"));
                }
            }
        }
        let (by, pool, when) = match effect {
            Effect::Modify { by, .. } => (Some(by), None, None),
            Effect::Dice { pool, by, when }
            | Effect::Glitch { pool, by, when }
            | Effect::Limit { pool, by, when } => (Some(by), pool.as_ref(), when.as_ref()),
            Effect::Threshold { pool, by, when } | Effect::Damage { pool, by, when } => {
                (Some(by), Some(pool), when.as_ref())
            }
            Effect::Opposed { pool, by } => (Some(by), Some(pool), None),
            Effect::Grant { .. }
            | Effect::Choose { .. }
            | Effect::CyberwareEssence(_)
            | Effect::NoBioware
            | Effect::NoOffHand
            | Effect::NoSpecialization
            | Effect::Unaware(_)
            | Effect::ForbidSkills(_)
            | Effect::ForbidGroups(_)
            | Effect::Cost { .. }
            | Effect::RankDiscount { .. }
            | Effect::HalfPrice(_)
            | Effect::TrustFund(_)
            | Effect::Training { .. } => (None, None, None),
        };
        match by {
            Some(Amount::PerRating(by)) if by.len() != ratings => problems.push(match ratings {
                0 => "a value per rating needs `ratings`".to_owned(),
                n => format!("{} values for {n} ratings", by.len()),
            }),
            Some(Amount::PerPart(by)) => amount_part_problems(by, parts, problems),
            Some(Amount::PerLevel { .. }) if !power => {
                problems.push("a value per level is for adept powers".to_owned())
            }
            Some(Amount::Flat(_) | Amount::PerRating(_) | Amount::PerLevel { .. }) | None => {}
        }
        match pool {
            Some(PoolTarget::Skill(SkillRef::Id(id))) => {
                require(index, Category::Skills, id, problems)
            }
            Some(PoolTarget::MatrixAction(SkillRef::Id(id))) => {
                require(index, Category::MatrixActions, id, problems)
            }
            Some(PoolTarget::Spirit {
                skill,
                spirit,
                except,
            }) => {
                require(index, Category::Skills, skill, problems);
                if spirit.is_some() == !except.is_empty() {
                    problems
                        .push("a spirit pool needs exactly one of `type` or `except`".to_owned());
                }
                if let Some(SkillRef::Id(id)) = spirit {
                    require(index, Category::Spirits, id, problems);
                }
                for id in except {
                    require(index, Category::Spirits, id, problems);
                }
            }
            Some(PoolTarget::ChosenSpells(id)) => require(index, Category::Skills, id, problems),
            Some(
                PoolTarget::Skill(SkillRef::Chosen)
                | PoolTarget::MatrixAction(SkillRef::Chosen)
                | PoolTarget::All
                | PoolTarget::Actions
                | PoolTarget::Attribute(_)
                | PoolTarget::Attributes(_)
                | PoolTarget::AnyAttribute(_)
                | PoolTarget::Dependency
                | PoolTarget::Category(_)
                | PoolTarget::Knowledge
                | PoolTarget::Language
                | PoolTarget::Test(_)
                | PoolTarget::SpellCategory(_),
            )
            | None => {}
        }
        if let Some(id) = when {
            require(index, Category::Conditions, id, problems);
        }
        match effect {
            Effect::Grant { quality, .. } => require(index, Category::Qualities, quality, problems),
            Effect::Modify {
                stat: Stat::SkillMax(SkillRef::Id(id)),
                ..
            } => require(index, Category::Skills, id, problems),
            Effect::Modify {
                stat: Stat::SpiritServices(SkillRef::Id(id)),
                ..
            } if id != ANY_SPIRIT => require(index, Category::Spirits, id, problems),
            // A power pick names its attribute itself.
            Effect::Modify {
                stat:
                    Stat::AttributeMax(AttributeRef::Chosen) | Stat::Augmented(AttributeRef::Chosen),
                ..
            } if !in_choose && !power => problems.push("`chosen` outside `choose`".to_owned()),
            Effect::Choose { attribute, then } => {
                if attribute.is_empty() {
                    problems.push("`choose` lists no attributes".to_owned());
                }
                effect_problems(then, true, ratings, parts, power, index, problems);
            }
            Effect::Dice {
                pool: None,
                when: None,
                ..
            } => problems.push("`dice` needs a `pool` or a `when`".to_owned()),
            Effect::Glitch {
                pool: None,
                when: None,
                ..
            } => problems.push("`glitch` needs a `pool` or a `when`".to_owned()),
            Effect::Limit {
                pool: None,
                when: None,
                ..
            } => problems.push("`limit` needs a `pool` or a `when`".to_owned()),
            Effect::Training {
                of: Trained::Group(id),
                ..
            } => require(index, Category::SkillGroups, id, problems),
            Effect::Modify { .. }
            | Effect::Dice { .. }
            | Effect::Threshold { .. }
            | Effect::Glitch { .. }
            | Effect::Limit { .. }
            | Effect::Damage { .. }
            | Effect::Opposed { .. }
            | Effect::CyberwareEssence(_)
            | Effect::NoBioware
            | Effect::NoOffHand
            | Effect::NoSpecialization
            | Effect::Unaware(_)
            | Effect::ForbidSkills(_)
            | Effect::ForbidGroups(_)
            | Effect::Cost { .. }
            | Effect::RankDiscount { .. }
            | Effect::TrustFund(_)
            | Effect::HalfPrice(_)
            | Effect::Training { .. } => {}
        }
        skill_set_problems(effect.skill_set(), index, problems);
    }
}

/// A home helps in situations and with training only, and names no choices.
fn home_effect_problems(effects: &[Effect], index: &Index, problems: &mut Vec<String>) {
    effect_problems(effects, false, 0, None, false, index, problems);
    let fits = |e: &Effect| {
        matches!(
            e,
            Effect::Dice { when: Some(_), .. }
                | Effect::Glitch { when: Some(_), .. }
                | Effect::Limit { when: Some(_), .. }
                | Effect::Training { .. }
        )
    };
    if !effects.iter().all(fits) {
        problems.push(
            "a home takes only `training`, and `dice`, `glitch` and `limit` with a `when`"
                .to_owned(),
        );
    }
}

/// What an initiate learns names no choices and grants nothing.
fn grade_effect_problems(effects: &[Effect], index: &Index, problems: &mut Vec<String>) {
    effect_problems(effects, false, 0, None, true, index, problems);
    pick_only_choice_problems(effects, "metamagic", problems);
    let gives = |e: &Effect| matches!(e, Effect::Grant { .. } | Effect::Choose { .. });
    let chooses = chooses_skill(effects) || chooses_attribute(effects) || chooses_limit(effects);
    if chooses || effects.iter().any(gives) {
        problems.push("a metamagic cannot `grant`, `choose` or use what is `chosen`".to_owned());
    }
}

/// Only a quality pick names a group, Matrix action or spirit.
fn pick_only_choice_problems(effects: &[Effect], who: &str, problems: &mut Vec<String>) {
    if chooses_group(effects) || chooses_matrix_action(effects) || chooses_spirit(effects) {
        problems.push(format!(
            "a {who} cannot use the `chosen` group, Matrix action or spirit"
        ));
    }
}

fn skill_set_problems(set: Option<&SkillSet>, index: &Index, problems: &mut Vec<String>) {
    match set {
        Some(SkillSet::Group(SkillRef::Id(id))) => {
            require(index, Category::SkillGroups, id, problems)
        }
        Some(SkillSet::Skill(id)) => require(index, Category::Skills, id, problems),
        Some(
            SkillSet::Group(SkillRef::Chosen)
            | SkillSet::Category(_)
            | SkillSet::Knowledge(_)
            | SkillSet::Reading
            | SkillSet::All,
        )
        | None => {}
    }
}

fn amount_part_problems(
    by: &BTreeMap<String, BTreeMap<String, i32>>,
    parts: Option<&PartOptions>,
    problems: &mut Vec<String>,
) {
    if by.len() != 1 {
        problems.push("a value per option names exactly one karma part".to_owned());
    }
    for (part, values) in by {
        let Some(options) = parts.and_then(|parts| parts.get(part.as_str())) else {
            problems.push(format!("`{part}` is not a karma part"));
            continue;
        };
        for option in values.keys() {
            if !options.contains(&option.as_str()) {
                problems.push(format!("karma part `{part}` has no option `{option}`"));
            }
        }
    }
}

/// Sets that narrow a choice of active skills can't refer to the pick.
fn active_set_problems(sets: &[SkillSet], key: &str, index: &Index, problems: &mut Vec<String>) {
    for set in sets {
        if matches!(
            set,
            SkillSet::Group(SkillRef::Chosen) | SkillSet::Knowledge(_) | SkillSet::Reading
        ) {
            problems.push(format!("`{key}` takes skills, groups or categories"));
        }
        skill_set_problems(Some(set), index, problems);
    }
}

fn requirement_problems(requirement: &Requirement, index: &Index, problems: &mut Vec<String>) {
    match requirement {
        Requirement::All(all) | Requirement::Any(all) => {
            for r in all {
                requirement_problems(r, index, problems);
            }
        }
        Requirement::Not(r) => requirement_problems(r, index, problems),
        Requirement::Quality(id) | Requirement::QualityOption { id, .. } => {
            require(index, Category::Qualities, id, problems)
        }
        Requirement::Metatype(id) => require(index, Category::Metatypes, id, problems),
        Requirement::MagicType(id) => require(index, Category::MagicTypes, id, problems),
        Requirement::Tradition(id) => require(index, Category::Traditions, id, problems),
        Requirement::Aspect(id) => require(index, Category::SkillGroups, id, problems),
        Requirement::AdeptPower(id) => require(index, Category::AdeptPowers, id, problems),
        Requirement::Metamagic(id) => require(index, Category::Metamagics, id, problems),
        Requirement::Ritual(id) => require(index, Category::Rituals, id, problems),
        Requirement::Spirit(id) => require(index, Category::Spirits, id, problems),
        Requirement::Gear(id) => require(index, Category::Gear, id, problems),
        Requirement::DrakePower(id) => require(index, Category::DrakePowers, id, problems),
        Requirement::Skill(id) => require(index, Category::Skills, id, problems),
        Requirement::SkillRating {
            id,
            min,
            specializations,
        } => {
            require(index, Category::Skills, id, problems);
            if min.is_empty() {
                problems.push(format!("skill `{id}` needs a `min`"));
            }
            specializations_exist(index, id, specializations, problems);
        }
        Requirement::KnowledgeRating { id, min } => {
            require(index, Category::KnowledgeSkills, id, problems);
            if min.is_empty() {
                problems.push(format!("knowledge skill `{id}` needs a `min`"));
            }
        }
        Requirement::SpellsAmong { ids, .. } => {
            for id in ids {
                require(index, Category::Spells, id, problems);
            }
        }
        Requirement::Magic
        | Requirement::Initiate
        | Requirement::Attribute { .. }
        | Requirement::AcademicSkills { .. }
        | Requirement::SpellsOf { .. }
        | Requirement::GearOf(_)
        | Requirement::RatingMax(_)
        | Requirement::NotorietyMax(_)
        | Requirement::FakeSin(_)
        | Requirement::LegalAugmentations
        | Requirement::Contact(_)
        | Requirement::Essence(_)
        | Requirement::Unavailable => {}
    }
}

pub(super) trait HasId {
    fn id(&self) -> &str;
}

macro_rules! has_id {
    ($($t:ty),*) => {
        $(impl HasId for $t {
            fn id(&self) -> &str {
                &self.id
            }
        })*
    };
}

has_id!(
    Book,
    Metatype,
    MagicType,
    SkillGroup,
    Skill,
    KnowledgeSkill,
    Quality,
    ContactRole,
    Organization,
    Condition,
    MatrixAction,
    ResonanceAction,
    Spell,
    Ritual,
    Metamagic,
    Technique,
    MagicalSociety,
    Currency,
    SpellRule,
    RuleCard,
    ComplexForm,
    Sprite,
    SpritePower,
    AdeptPower,
    Element,
    DrakeType,
    DrakePower,
    CritterPower,
    Spirit,
    Tradition,
    MentorSpirit,
    GearFeature,
    Gear,
    Addictive,
    Lifestyle,
    LifestyleOption,
    Entertainment,
    Ruleset
);

/// Parses `file`, which must hold only `[[key]]` tables with unique ids.
fn list<T: DeserializeOwned + HasId>(
    files: &mut BTreeMap<String, String>,
    file: &str,
    key: &str,
    errors: &mut Vec<LoadError>,
) -> Vec<T> {
    let Some(content) = files.remove(file) else {
        errors.push(LoadError::new(file, None, "missing file"));
        return Vec::new();
    };
    let mut tables: BTreeMap<String, Vec<T>> = match toml::from_str(&content) {
        Ok(tables) => tables,
        Err(e) => {
            errors.push(LoadError::new(file, None, e.to_string()));
            return Vec::new();
        }
    };
    let entries = tables.remove(key).unwrap_or_default();
    for other in tables.keys() {
        let message = format!("unexpected `[[{other}]]`, expected `[[{key}]]`");
        errors.push(LoadError::new(file, None, message));
    }
    // Gear and its features have several kinds, checked with the rest of them.
    let kind = (!matches!(key, "gear" | "gear-feature")).then(|| format!("{key}/"));
    let mut seen = BTreeSet::new();
    for entry in &entries {
        let id = entry.id();
        if !seen.insert(id) {
            errors.push(LoadError::new(file, Some(id), "duplicate id"));
        }
        if let Some(kind) = &kind
            && !id.starts_with(kind)
        {
            let message = format!("its id needs to start with `{kind}`");
            errors.push(LoadError::new(file, Some(id), message));
        }
    }
    entries
}

/// Takes every `<dir>/<name>.toml` out of `files`, parsed, with its id.
fn rule_files<T: DeserializeOwned>(
    files: &mut BTreeMap<String, String>,
    dir: &str,
    errors: &mut Vec<LoadError>,
) -> impl Iterator<Item = (String, T)> {
    let prefix = format!("{dir}/");
    let mut entries = Vec::new();
    for (file, content) in files.extract_if(.., |f, _| f.starts_with(&prefix)) {
        let Some(id) = rule_id(dir, &file) else {
            errors.push(LoadError::new(&file, None, "unknown file"));
            continue;
        };
        match toml::from_str(&content) {
            Ok(entry) => entries.push((id, entry)),
            Err(e) => errors.push(LoadError::new(&file, None, e.to_string())),
        }
    }
    entries.into_iter()
}

/// Parses `file`, which holds a single table.
fn table<T: DeserializeOwned + Default>(
    files: &mut BTreeMap<String, String>,
    file: &str,
    errors: &mut Vec<LoadError>,
) -> T {
    let Some(content) = files.remove(file) else {
        errors.push(LoadError::new(file, None, "missing file"));
        return T::default();
    };
    toml::from_str(&content).unwrap_or_else(|e| {
        errors.push(LoadError::new(file, None, e.to_string()));
        T::default()
    })
}

pub(super) fn read_tree(
    dir: &Path,
    prefix: &str,
    files: &mut BTreeMap<String, String>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        // A layout to print, no rules.
        if name == "play-sheet" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            read_tree(&entry.path(), &format!("{name}/"), files)?;
        } else {
            files.insert(name, fs::read_to_string(entry.path())?);
        }
    }
    Ok(())
}
