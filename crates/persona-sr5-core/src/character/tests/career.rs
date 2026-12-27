use super::*;
use crate::edit::*;

/// Point-buy human with a group, a skill beside it and a spell to learn.
fn started(rules: &Rules) -> Character {
    let (_, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    c.magic = Some(Magic {
        kind: "magic-type/magician".into(),
        ..Magic::default()
    });
    c.attributes.insert(Attribute::Magic, 4);
    rate_group(rules, &mut c, FIREARMS, 3);
    begin(&mut c);
    add_reward(&mut c, "Run".into(), 500, 1000);
    c
}

/// Starts the career whatever there is left to fix.
fn begin(c: &mut Character) {
    c.career = Some(Career {
        created: Box::new(c.clone()),
        log: Vec::new(),
    });
}

const FIREARMS: &str = "skill-group/firearms";
const PISTOLS: &str = "skill/pistols";

/// Makes the edit as the app and agents do, and answers with the Karma left before and after.
fn edited(rules: &Rules, c: &mut Character, edit: impl FnOnce(&mut Character)) -> i64 {
    let left = |c: &Character| {
        let (spent, budget) = c.karma_budget(rules);
        budget - spent
    };
    let before = c.clone();
    edit(c);
    c.settle(&before, rules);
    left(c) - left(&before)
}

fn rate(rules: &Rules, c: &mut Character, id: &str, rating: u8) {
    let skill = rules.skills.iter().find(|s| s.id == id).unwrap();
    let floor = skill_floor(rules, c, skill);
    edit_skill(rules, c, id, None, floor, |p| p.rating = rating);
}

#[test]
fn ranks_are_logged_step_by_step_and_given_back() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let body = Attribute::Body;
    let set = |rating| {
        let rules = &rules;
        move |c: &mut Character| rate_attribute(rules, c, body, 1, rating)
    };
    // 4 x 5 + 5 x 5.
    assert_eq!(edited(&rules, &mut c, set(5)), -45);
    assert_eq!(c.career.as_ref().unwrap().log.len(), 3);
    assert_eq!(attribute_range(&rules, &c, body, 1), 3..=6);
    assert_eq!(edited(&rules, &mut c, set(4)), 25);
    assert_eq!(edited(&rules, &mut c, set(3)), 20);
    assert_eq!(c.career.as_ref().unwrap().log.len(), 1);
    // What creation gave can't be sold.
    assert_eq!(edited(&rules, &mut c, set(2)), 0);
    let problem = "Body: below 3 from creation";
    let errors = c.problems(&rules).errors.texts();
    assert!(errors.iter().any(|e| e == problem), "{errors:?}");
    // Nor is it paid for once more.
    assert_eq!(edited(&rules, &mut c, set(4)), -20);
}

#[test]
fn a_group_rises_only_while_it_is_even() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    assert_eq!(group_range(&rules, &c, FIREARMS), (3, 3..=12));
    let raise = |c: &mut Character, id: &str| {
        edited(&rules, c, |c| {
            let rating = c.skill_rating(&rules, id, None) + 1;
            rate(&rules, c, id, rating);
        })
    };
    assert_eq!(raise(&mut c, PISTOLS), -8);
    assert_eq!(group_range(&rules, &c, FIREARMS), (3, 3..=3));
    let others: Vec<_> = rules
        .members(FIREARMS)
        .filter(|s| s.id != PISTOLS)
        .collect();
    for skill in &others {
        assert_eq!(raise(&mut c, &skill.id), -8);
    }
    assert_eq!(group_range(&rules, &c, FIREARMS), (4, 4..=12));
    let apart = c.clone();
    // The new rating as a group, not once more what the members have paid.
    let group = |rating| {
        let rules = &rules;
        move |c: &mut Character| rate_group(rules, c, FIREARMS, rating)
    };
    assert_eq!(edited(&rules, &mut c, group(5)), -25);
    assert_eq!(c.skill_rating(&rules, PISTOLS, None), 5);
    assert_eq!(group_range(&rules, &c, FIREARMS), (5, 4..=12));
    assert_eq!(edited(&rules, &mut c, group(4)), 25);
    assert_eq!(c.career, apart.career);
    assert_eq!(c.skill_groups, apart.skill_groups);
    let skill = rules.skills.iter().find(|s| s.id == PISTOLS).unwrap();
    assert_eq!(skill_range(&rules, &c, skill, None), 3..=12);
    // A specialization breaks it up for good, at any rating.
    let special = |c: &mut Character| {
        edit_skill(&rules, c, PISTOLS, None, 3, |p| {
            p.custom_specializations = vec!["Hold-outs".into()]
        })
    };
    assert_eq!(edited(&rules, &mut c, special), -7);
    assert_eq!(group_range(&rules, &c, FIREARMS).1, 3..=3);
}

#[test]
fn magic_and_knowledge_are_paid_and_given_back() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let spell = Formula {
        id: rules.spells[0].id.clone(),
        ..Formula::default()
    };
    let learned = |c: &mut Character| {
        learn(c, |m| &mut m.spells, spell.clone());
        learn(c, |m| &mut m.preparations, spell.clone());
    };
    assert_eq!(edited(&rules, &mut c, learned), -10);
    let forget = |c: &mut Character| c.magic.as_mut().unwrap().spells.clear();
    assert_eq!(edited(&rules, &mut c, forget), 5);
    let created = &mut c.career.as_mut().unwrap().created;
    created.magic.as_mut().unwrap().spells = vec![spell.clone()];
    let again = |c: &mut Character| learn(c, |m| &mut m.spells, spell.clone());
    assert_eq!(edited(&rules, &mut c, again), 0);

    let add = |c: &mut Character| {
        add_named_knowledge(&rules, c, "Bars".into(), KnowledgeKind::Street);
        edit_knowledge(&rules, c, 0, |k| k.rating = Some(3));
    };
    assert_eq!(edited(&rules, &mut c, add), -6);
    // Under its new name it is still the one that was paid for.
    let rename = |c: &mut Character| rename_knowledge(c, 0, "Pubs".into());
    assert_eq!(edited(&rules, &mut c, rename), 0);
    assert_eq!(knowledge_range(&rules, &c, &c.knowledge[0]), 1..=12);
    let another =
        |c: &mut Character| add_named_knowledge(&rules, c, "Clubs".into(), KnowledgeKind::Street);
    assert_eq!(edited(&rules, &mut c, another), -1);
    // The next one moving up into its place is no new name for it.
    assert_eq!(edited(&rules, &mut c, |c| remove_knowledge(c, 0)), 6);
    assert_eq!(edited(&rules, &mut c, |c| remove_knowledge(c, 0)), 1);
}

#[test]
fn a_paid_price_stays_when_its_reason_is_gone() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.qualities.push(QualityPick {
        id: "quality/uneducated".into(),
        ..Default::default()
    });
    let kind = KnowledgeKind::Academic;
    let add = |c: &mut Character| add_named_knowledge(&rules, c, "Law".into(), kind);
    assert_eq!(edited(&rules, &mut c, add), -2);
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.clear()), 0);
    assert_eq!(edited(&rules, &mut c, |c| remove_knowledge(c, 0)), 2);
}

#[test]
fn creation_ends_and_can_be_gone_back_to() {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 6)).into();
    let created = c.clone();
    let errors = |c: &Character| c.problems(&rules).errors.texts().join("\n");
    assert!(errors(&c).contains("only one physical or mental attribute"));
    begin(&mut c);
    // Only what creation overspent stays.
    let (spent, budget) = created.karma_budget(&rules);
    assert_eq!(c.karma_budget(&rules), (0, budget - spent));
    assert!(errors(&c).starts_with("Karma: 0 spent"), "{}", errors(&c));
    add_reward(&mut c, String::new(), 1000, 0);
    assert_eq!(errors(&c), "");
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);
    c.name = "B".into();
    end_career(&mut c);
    let renamed = Character {
        name: "B".into(),
        ..created
    };
    assert_eq!(c, renamed);
}

#[test]
fn a_career_starts_without_errors() {
    let (rules, _) = rules_and_human();
    let mut c = Character::from_toml(include_str!("finished.psr5")).unwrap();
    c.skills[0].rating = 7;
    assert!(start_career(&rules, &mut c).is_err());
    assert_eq!(c.career, None);
    // Only a warning: the Karma left is lost.
    c.skills[0].rating = 5;
    assert_eq!(c.problems(&rules).warnings.len(), 1);
    assert_eq!(start_career(&rules, &mut c), Ok(()));
    assert_eq!(c.karma_budget(&rules), (0, 0));
}

#[test]
fn only_so_much_carries_over() {
    let (rules, mut c) = rules_and_human();
    // Nothing of the Karma of point-buy.
    begin(&mut c);
    assert_eq!(c.karma_budget(&rules), (0, 0));
    let mut c = new_character(&rules, None).unwrap();
    let nuyen = c.nuyen(&rules);
    assert!(nuyen > 5000);
    begin(&mut c);
    add_reward(&mut c, "Run".into(), 5, 300);
    assert_eq!(c.karma_budget(&rules), (0, 12));
    assert_eq!(c.nuyen(&rules), 5300);
}
