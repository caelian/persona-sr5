use super::*;
use crate::edit::rules_and_human;
use crate::language::Language;

fn quality(text: &str) -> QualityPick {
    toml::from_str(text).unwrap()
}

#[test]
fn choices_are_named_and_told() {
    let (rules, _) = rules_and_human();
    for (pick, label, texts) in [
        (
            "id = \"quality/exceptional-attribute\"\nattribute = \"agility\"",
            "Exceptional Attribute (Agility)",
            &["Maximum of Agility +1"][..],
        ),
        (
            "id = \"quality/spirit-affinity\"\nspirit = \"spirit/fire\"",
            "Spirit Affinity (Spirits of Fire)",
            &[
                "Binding (Spirits of Fire) +1 die",
                "Services of each spirit (Spirits of Fire) +1",
                "These spirits may be reluctant to attack the character; if forced to, they \
                 rather use nonlethal means",
            ],
        ),
        (
            "id = \"quality/indomitable\"\nrating = 3\nlimits = { mental = 1, social = 2 }",
            "Indomitable 3 (Mental, Social)",
            &["Mental limit +1", "Social limit +2"],
        ),
        (
            "id = \"quality/natural-athlete\"",
            "Natural Athlete",
            &["Running, Gymnastics +2 dice"],
        ),
        (
            "id = \"quality/dedicated-spellslinger\"",
            "Dedicated Spellslinger",
            &[
                "Can't be learned: Summoning, Binding",
                "Learning a new spell costs 1 Karma less",
                "Each time Spellcasting is raised: a new spell for free; a new specialization \
                 brings one too, which has to fit it",
                "Ranks bought in these skills before stay as Knowledge skills",
            ],
        ),
        (
            "id = \"quality/high-pain-tolerance\"\nrating = 2",
            "High Pain Tolerance 2",
            &["Damage ignored for wound modifiers +2 boxes"],
        ),
        (
            "id = \"quality/gremlins\"\nrating = 2",
            "Gremlins 2",
            &[
                "Using a moderately sophisticated device (not implants) -2 to the 1s for a glitch",
                "Notoriety +1",
                "May need a test even for what a device would simply do",
                "Useless for sabotage: what the character tries to break this way works perfectly",
            ],
        ),
        (
            "id = \"quality/prejudiced\"\nparts = { group = \"common\", degree = \"outspoken\" }",
            "Prejudiced",
            &[
                "Dealing with the group you are prejudiced against: Social skills, Composure, \
                 Judge Intentions -4 dice",
                "In negotiations with them the other side gets +4 dice",
            ],
        ),
        // The condition doesn't say for which tests.
        (
            "id = \"quality/allergy\"\nparts = { prevalence = \"common\", severity = \"severe\" }",
            "Allergy",
            &[
                "While exposed to the allergen: All tests -4 dice",
                "Resistance tests against an attack with the allergen -3 dice",
                "1 box of Physical damage for every minute of exposure, not resisted",
            ],
        ),
    ] {
        let pick = quality(pick);
        assert_eq!(quality_label(&rules, &pick), label);
        assert_eq!(quality_texts(&rules, &pick), texts);
    }
}

#[test]
fn only_the_own_severity_is_told() {
    let (rules, _) = rules_and_human();
    let addicted = |severity: &str| {
        let pick = "id = \"quality/addiction\"\ndependency = \"physiological\"\nparts.severity = ";
        quality_texts(&rules, &quality(&format!("{pick}\"{severity}\""))).join("\n")
    };
    let mild = addicted("mild");
    assert!(mild.contains("In withdrawal: Tests with a Physical attribute -2 dice"));
    assert!(mild.contains("once a month") && !mild.contains("every"));
    assert!(!mild.contains("Social"));
    assert!(addicted("burnout").contains("every day"));
    let sinner = quality("id = \"quality/sinner-layered\"\nparts.sin = \"corporate\"");
    let texts = quality_texts(&rules, &sinner);
    assert_eq!(texts[0], "Taxes: 10% of the gross income");
}

#[test]
fn only_the_listed_detail_is_told() {
    let (rules, _) = rules_and_human();
    let scorched = |detail: &str| {
        let pick = format!("id = \"quality/scorched\"\ndetail = {detail}");
        quality_texts(&rules, &quality(&pick)).join("\n")
    };
    let blackout = scorched("\"blackout\"");
    assert!(blackout.contains("Remembers nothing") && !blackout.contains("nausea"));
    let own = scorched("{ custom = \"Blackout\" }");
    assert!(own.contains("Body + Willpower (4)") && !own.contains("Remembers nothing"));
}

#[test]
fn ways_weapons_and_drawbacks_are_told() {
    let (rules, _) = rules_and_human();
    let told = |id: &str| quality_texts(&rules, &quality(&format!("id = \"quality/{id}\"")));
    let warrior = told("warriors-way");
    assert_eq!(warrior[0], "Cost of bonding: Weapon focus -2 Karma");
    assert!(warrior[1].starts_with("Halves the cost of one level of a power, one per 2 Magic: "));
    assert!(
        warrior[1]
            .contains("Improved Ability (Combat skills), Improved Potential (Physical limit)")
    );
    let speaker = "Cost of bonding: Qi focus with Improved Ability (Social skills) -2 Karma";
    assert_eq!(told("speakers-way")[0], speaker);
    assert!(
        !told("burnouts-way")
            .iter()
            .any(|t| t.contains("per 2 Magic"))
    );
    let war = "Advantage: Cost of each rank from 3 up in play: Combat skills -1 Karma";
    assert_eq!(mentor_overview(&rules, "mentor/war")[0], war);
    let fangs = "Natural weapon: STR + 1P, Reach -1 (Unarmed Combat)";
    assert_eq!(told("fangs"), [fangs]);
    let horns = "Natural weapon: STR + 2P, AP -1 (Exotic Melee Weapon)";
    assert_eq!(told("goring-horns"), [horns]);
    let costs = "Lifestyle costs as much as the next higher one";
    assert_eq!(told("hard-luck"), [costs]);
    let stigma = "Counts as 1 social stigma; every 3 lower the Social limit by 1";
    assert!(told("satyr-legs").iter().any(|t| t == stigma));
}

#[test]
fn masteries_tell_what_was_chosen() {
    let (rules, _) = rules_and_human();
    let open = quality("id = \"quality/close-combat-mage\"\nrating = 1");
    let open = quality_texts(&rules, &open);
    assert_eq!(open.len(), 4);
    assert!(
        open.iter()
            .any(|t| t.starts_with("Radius: The radius changes"))
    );
    let radius = "id = \"quality/close-combat-mage\"\nrating = 1\nchoices = [\"radius\"]";
    let radius = quality(radius);
    assert_eq!(
        quality_label(&rules, &radius),
        "Close Combat Mage 1 (Radius)"
    );
    let texts = quality_texts(&rules, &radius);
    assert_eq!(texts.len(), 2);
    assert!(texts[0].starts_with("The radius changes"));
    let spirits = "id = \"quality/chain-breaker\"\nchoices = [\"spirit/plant\", \"spirit/task\"]";
    let label = "Chain Breaker (Plant Spirits, Task Spirits)";
    assert_eq!(quality_label(&rules, &quality(spirits)), label);
}

#[test]
fn every_quality_tells_what_it_does() {
    let (rules, _) = rules_and_human();
    for quality in &rules.qualities {
        // One pick for each option, as some are told by option alone.
        let options = quality.karma_parts.iter().flat_map(|(part, options)| {
            let options = options.iter();
            options.map(|o| BTreeMap::from([(part.clone(), o.id.clone())]))
        });
        let options: Vec<_> = options.collect();
        let told = |parts| {
            let pick = QualityPick {
                id: quality.id.clone(),
                rating: (!quality.ratings.is_empty()).then_some(1),
                parts,
                ..Default::default()
            };
            !quality_texts(&rules, &pick).is_empty()
        };
        let any = options.is_empty() && told(Default::default());
        // The mentor tells for itself.
        let mentor = &*quality.id == "quality/mentor-spirit";
        assert!(
            any || mentor || options.into_iter().any(told),
            "{}",
            quality.id
        );
    }
}

#[test]
fn a_mentor_tells_the_side_of_the_character() {
    let (rules, mut character) = rules_and_human();
    let pick = quality("id = \"quality/mentor-spirit\"\nmentor = \"mentor/raven\"");
    assert_eq!(quality_label(&rules, &pick), "Mentor Spirit (Raven)");
    let cat =
        "id = \"quality/mentor-spirit\"\nmentor = \"mentor/cat\"\nskill = \"skill/gymnastics\"";
    let cat = quality(cat);
    assert_eq!(quality_label(&rules, &cat), "Mentor Spirit (Cat)");
    assert_eq!(
        character.mentor_texts(&rules, &cat)[0],
        "Advantage: Gymnastics +2 dice"
    );
    let mut told = |kind: &str| {
        let magic = format!("type = \"magic-type/{kind}\"");
        character.magic = Some(toml::from_str(&magic).unwrap());
        character.mentor_texts(&rules, &pick)
    };
    let test = "Disadvantage, Charisma + Willpower (3) test: Not exploiting someone's \
        misfortune or pulling a clever trick or prank; on a failure go through with it, \
        even at your friends' cost";
    let magician = "As magician: Manipulation spells +2 dice";
    assert_eq!(told("magician"), ["Advantage: Con +2 dice", magician, test]);
    let adept = "As adept: Traceless Walk or Voice Control (free)";
    assert_eq!(told("adept"), ["Advantage: Con +2 dice", adept, test]);
}

#[test]
fn a_mentor_tells_what_is_to_choose() {
    let (rules, _) = rules_and_human();
    let told = |id: &str| mentor_overview(&rules, id);
    let social = "Advantage: The chosen skill (Social skills) +2 dice";
    assert_eq!(told("mentor/dragonslayer")[0], social);
    assert_eq!(told("mentor/dog")[2], "As adept: 2 × Improved Sense (free)");
    let marmot = "As adept: Attribute Boost (Reaction) or Motion Sense (free for 0.5 PP)";
    assert_eq!(told("mentor/marmot")[2], marmot);
    let giraffe = "Advantage, one of: Assensing +2 dice or Judge Intentions +2 dice";
    assert_eq!(told("mentor/giraffe")[0], giraffe);
}

#[test]
fn every_mentor_tells_its_disadvantage() {
    let (rules, _) = rules_and_human();
    for mentor in &rules.mentor_spirits {
        let texts = mentor_overview(&rules, &mentor.id);
        let noted = !notes(&rules, Category::MentorSpirits, &mentor.id).is_empty();
        let told = texts.iter().any(|t| t.starts_with("Disadvantage"));
        assert!(told || noted, "{}", mentor.id);
        for id in mentor.test.iter().flat_map(|t| &t.when) {
            let name = display_name(&rules, Category::Conditions, id);
            // Those of the berserk and signal tests count by hits.
            let fails = ["on a failure", "per hit"];
            assert!(fails.iter().any(|f| name.contains(f)), "{id}: {name}");
        }
    }
}

#[test]
fn no_text_shows_code() {
    let (rules, _) = rules_and_human();
    for language in Language::ALL {
        language.during(|| {
            let qualities = rules.qualities.iter().map(|q| {
                let mut pick = quality(&format!("id = \"{}\"", q.id));
                pick.rating = (!q.ratings.is_empty()).then_some(1);
                (&*q.id, quality_texts(&rules, &pick))
            });
            let mentors = rules.mentor_spirits.iter();
            let mentors = mentors.map(|m| (&*m.id, mentor_overview(&rules, &m.id)));
            for (id, texts) in qualities.chain(mentors) {
                for text in &texts {
                    let code = ["\"", "{", "}", "Chosen", "Id(", "::", "condition/"];
                    assert!(!code.iter().any(|c| text.contains(c)), "{id}: {text}");
                }
            }
        });
    }
}
