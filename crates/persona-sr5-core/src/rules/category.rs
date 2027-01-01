use std::fmt;

/// Each category by the name of its language file, which is that of its data file or folder too.
macro_rules! categories {
    ($($category:ident = $name:literal,)*) => {
        /// The kinds of entries that have a name in each language.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Category {
            $($category,)*
        }

        impl Category {
            /// The category that files and agents call so.
            pub fn named(name: &str) -> Option<Self> {
                match name {
                    $($name => Some(Self::$category),)*
                    _ => None,
                }
            }

            pub(crate) const fn name(self) -> &'static str {
                match self {
                    $(Self::$category => $name,)*
                }
            }
        }
    };
}

categories! {
    Addictions = "addictions",
    AdeptPowers = "adept-powers",
    ComplexForms = "complex-forms",
    Conditions = "conditions",
    ContactRoles = "contact-roles",
    CritterPowers = "critter-powers",
    Currencies = "currencies",
    DrakePowers = "drake-powers",
    DrakeTypes = "drake-types",
    Echoes = "echoes",
    Elements = "elements",
    Enchantments = "enchantments",
    Enhancements = "enhancements",
    Entertainments = "entertainments",
    Gear = "gear",
    GearFeatures = "gear-features",
    KnowledgeSkills = "knowledge-skills",
    LifestyleOptions = "lifestyle-options",
    Lifestyles = "lifestyles",
    MagicTypes = "magic-types",
    MagicalSocieties = "magical-societies",
    MatrixActions = "matrix-actions",
    MentorSpirits = "mentor-spirits",
    Metamagics = "metamagics",
    Metatypes = "metatypes",
    Options = "options",
    Organizations = "organizations",
    Qualities = "qualities",
    ResonanceActions = "resonance-actions",
    Rituals = "rituals",
    RuleCards = "rule-cards",
    Rulesets = "rulesets",
    SkillGroups = "skill-groups",
    Skills = "skills",
    SpellRules = "spell-rules",
    Spells = "spells",
    Spirits = "spirits",
    SpritePowers = "sprite-powers",
    Sprites = "sprites",
    Traditions = "traditions",
}

impl fmt::Display for Category {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(self.name())
    }
}
