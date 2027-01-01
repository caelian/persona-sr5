use super::*;
use crate::edit::{gear, *};
use crate::names::{entry_label, entry_text};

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
    add_reward(&mut c, reward("Run".into(), 500, 1000));
    c
}

fn reward(note: String, karma: i32, nuyen: i32) -> Entry {
    Entry {
        note,
        karma,
        nuyen,
        ..Entry::default()
    }
}

/// Starts the career whatever there is left to fix.
fn begin(c: &mut Character) {
    c.career = Some(Career::new(c.clone()));
}

const FIREARMS: &str = "skill-group/firearms";
static PISTOLS: SkillId = SkillId::new("skill/pistols");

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
    let skill = rules.skills.iter().find(|s| *s.id == *id).unwrap();
    let floor = skill_floor(rules, c, skill);
    edit_skill(rules, c, &id.into(), None, floor, |p| p.rating = rating);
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
            let rating = c.skill_rating(&rules, &id.into(), None) + 1;
            rate(&rules, c, id, rating);
        })
    };
    assert_eq!(raise(&mut c, &PISTOLS), -8);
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
    assert_eq!(c.skill_rating(&rules, &PISTOLS, None), 5);
    assert_eq!(group_range(&rules, &c, FIREARMS), (5, 4..=12));
    assert_eq!(edited(&rules, &mut c, group(4)), 25);
    assert_eq!(c.career, apart.career);
    assert_eq!(c.skill_groups, apart.skill_groups);
    let skill = rules.skills.iter().find(|s| s.id == PISTOLS).unwrap();
    assert_eq!(skill_range(&rules, &c, skill, None), 3..=12);
    // A specialization breaks it up for good, at any rating.
    let special = |c: &mut Character| {
        edit_skill(&rules, c, &PISTOLS, None, 3, |p| {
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
        add_named_knowledge(&rules, c, Picked::custom("Bars"), KnowledgeKind::Street);
        edit_knowledge(&rules, c, 0, |k| k.rating = Some(3));
    };
    assert_eq!(edited(&rules, &mut c, add), -6);
    // Under its new name it is still the one that was paid for.
    let rename = |c: &mut Character| rename_knowledge(c, 0, Picked::custom("Pubs"));
    assert_eq!(edited(&rules, &mut c, rename), 0);
    assert_eq!(knowledge_range(&rules, &c, &c.knowledge[0]), 1..=12);
    let another = |c: &mut Character| {
        add_named_knowledge(&rules, c, Picked::custom("Clubs"), KnowledgeKind::Street)
    };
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
    let add = |c: &mut Character| {
        add_named_knowledge(&rules, c, Picked::listed("knowledge-skill/law"), kind)
    };
    assert_eq!(edited(&rules, &mut c, add), -2);
    // Twice its 8 Karma to be rid of it.
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.clear()), -16);
    assert_eq!(edited(&rules, &mut c, |c| remove_knowledge(c, 0)), 2);
}

#[test]
fn creation_ends_and_can_be_gone_back_to() {
    let (rules, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 6)).into();
    let created = c.clone();
    let errors = |c: &Character| c.problems(&rules).errors.texts().join("\n");
    assert!(errors(&c).contains("only one physical or mental attribute"));
    c.looks = [(Appearance::Hair, "green".to_owned())].into();
    c.description = "Loud".into();
    c.portrait = Some(plain_portrait(0));
    begin(&mut c);
    // Only what creation overspent stays.
    let (spent, budget) = created.karma_budget(&rules);
    assert_eq!(c.karma_budget(&rules), (0, budget - spent));
    assert!(errors(&c).starts_with("Karma: 0 spent"), "{}", errors(&c));
    add_reward(&mut c, reward(String::new(), 1000, 0));
    assert_eq!(errors(&c), "");
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);
    c.name = "B".into();
    c.background = "Long".into();
    end_career(&mut c);
    let renamed = Character {
        name: "B".into(),
        looks: [(Appearance::Hair, "green".to_owned())].into(),
        description: "Loud".into(),
        background: "Long".into(),
        portrait: Some(plain_portrait(0)),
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
    let created = c.clone();
    c.looks = [(Appearance::Hair, "green".to_owned())].into();
    c.background = "Long".into();
    c.portrait = Some(plain_portrait(0));
    assert_eq!(start_career(&rules, &mut c), Ok(()));
    assert_eq!(c.karma_budget(&rules), (0, 0));
    // The picture is the last in the file: all else stays easy to read.
    let text = c.to_toml().unwrap();
    assert!(
        text.trim_end()
            .lines()
            .last()
            .unwrap()
            .starts_with("jpeg = ")
    );
    // The texts and the picture are not kept twice.
    assert_eq!(*c.career.as_ref().unwrap().created, created);
    assert_eq!(c.background, "Long");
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
    add_reward(&mut c, reward("Run".into(), 5, 300));
    assert_eq!(c.karma_budget(&rules), (0, 12));
    assert_eq!(c.nuyen(&rules), 5300);
}

#[test]
fn the_primary_lifestyle_of_creation_gives_starting_nuyen() {
    let (rules, _) = rules_and_human();
    let mut c = new_character(&rules, None).unwrap();
    c.lifestyles = ["lifestyle/low", "lifestyle/high"]
        .map(|id| LifestylePick::new(id.into()))
        .into();
    begin(&mut c);
    let carried = c.nuyen(&rules);
    // Another home in play changes nothing about it.
    set_primary_lifestyle(&mut c, 1);
    set_starting_roll(&mut c, 11);
    assert_eq!(c.nuyen(&rules), carried + 660);
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read, c);
    let impossible = |c: &Character| {
        let errors = c.problems(&rules).errors.texts();
        errors.iter().any(|e| e.starts_with("starting nuyen"))
    };
    assert!(!impossible(&c));
    set_starting_roll(&mut c, 19);
    assert!(impossible(&c));
    set_starting_roll(&mut c, 0);
    assert_eq!(c.nuyen(&rules), carried);
    assert!(!impossible(&c));
}

fn quality(id: &str, rating: Option<u8>) -> QualityPick {
    QualityPick {
        id: id.into(),
        rating,
        ..QualityPick::default()
    }
}

fn log(rules: &Rules, c: &Character) -> Vec<String> {
    let entries = c.career.iter().flat_map(|career| &career.log);
    let bought = entries.filter(|e| e.advance.is_some());
    bought.map(|e| crate::names::entry_text(rules, e)).collect()
}

#[test]
fn qualities_cost_twice_their_karma() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let push = |pick: QualityPick| move |c: &mut Character| c.qualities.push(pick);
    let rate = |rating| move |c: &mut Character| c.qualities[0].rating = Some(rating);
    let focused = || quality("quality/focused-concentration", Some(1));
    // Listed at 4, 8 and 12.
    assert_eq!(edited(&rules, &mut c, push(focused())), -8);
    assert_eq!(edited(&rules, &mut c, rate(3)), -16);
    let texts = [
        "Focused Concentration 1 (-8 Karma)",
        "Focused Concentration 1 → Focused Concentration 3 (-16 Karma)",
    ];
    assert_eq!(log(&rules, &c), texts);
    // Taken back in one, however it came about.
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.clear()), 24);
    assert!(log(&rules, &c).is_empty());

    // A given one costs nothing, and stays in the log once it is lost.
    c.change_in_play(&rules, InPlay::Given, push(focused()));
    c.change_in_play(&rules, InPlay::Given, |c| c.qualities.clear());
    let texts = ["Focused Concentration 1", "Focused Concentration 1 lost"];
    assert_eq!(log(&rules, &c), texts);

    // What the gamemaster makes worse can be taken back or paid for.
    let gremlins = || quality("quality/gremlins", Some(1));
    assert_eq!(edited(&rules, &mut c, push(gremlins())), 0);
    assert_eq!(edited(&rules, &mut c, rate(2)), 0);
    let mut paid = c.clone();
    let bought = |c: &mut Character| c.change_in_play(&rules, InPlay::Bought, rate(1));
    assert_eq!(edited(&rules, &mut paid, bought), -8);
    assert_eq!(edited(&rules, &mut c, rate(1)), 0);
    assert_eq!(log(&rules, &c).len(), 3);

    let read = Character::from_toml(&paid.to_toml().unwrap()).unwrap();
    assert_eq!(read, paid);
}

#[test]
fn mastery_qualities_cost_their_listed_karma() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let illusionist = quality("quality/illusionist", Some(1));
    assert_eq!(
        edited(&rules, &mut c, |c| c.qualities.push(illusionist)),
        -10
    );
    let raise = |c: &mut Character| c.qualities[0].rating = Some(3);
    assert_eq!(edited(&rules, &mut c, raise), -20);
}

#[test]
fn a_quality_of_creation_is_bought_off_and_a_choice_is_free() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let gremlins = quality("quality/gremlins", Some(2));
    c.qualities.push(gremlins.clone());
    c.career.as_mut().unwrap().created.qualities = c.qualities.clone();
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.clear()), -16);
    assert_eq!(log(&rules, &c), ["Rid of Gremlins 2 (-16 Karma)"]);
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.push(gremlins)), 16);

    let codeslinger = |action: &str| QualityPick {
        matrix_action: Some(action.into()),
        ..quality("quality/codeslinger", None)
    };
    let hide = codeslinger("matrix-action/hide");
    assert_eq!(edited(&rules, &mut c, |c| c.qualities.push(hide)), -20);
    let other = codeslinger("matrix-action/edit-file");
    assert_eq!(edited(&rules, &mut c, |c| c.qualities[1] = other), 0);
    assert_eq!(edited(&rules, &mut c, |c| drop(c.qualities.pop())), 20);

    c.qualities.push(quality("quality/bilingual", None));
    let errors = c.problems(&rules).errors.texts();
    let problem = "quality `quality/bilingual`: only at creation";
    assert!(errors.iter().any(|e| e == problem), "{errors:?}");
}

#[test]
fn a_new_mentor_is_paid_twice() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let follow = |mentor: &str| {
        let (rules, mentor) = (&rules, Some(mentor.to_owned()));
        move |c: &mut Character| set_mentor(rules, c, &MENTOR_SPIRIT, mentor)
    };
    assert_eq!(edited(&rules, &mut c, follow("mentor/shark")), -10);
    assert_eq!(edited(&rules, &mut c, follow("mentor/bear")), -20);
    // The one before that again takes the change back.
    assert_eq!(edited(&rules, &mut c, follow("mentor/shark")), 20);
}

#[test]
fn the_gamemaster_gives_mentors_and_ways() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.magic.as_mut().unwrap().kind = ADEPT.into();
    let spent = |c: &Character| c.karma_budget(&rules).0;
    let before = spent(&c);
    for mentor in ["mentor/shark", "mentor/war"] {
        let mentor = Some(mentor.to_owned());
        c.change_in_play(&rules, InPlay::Given, |c| {
            set_mentor(&rules, c, &MENTOR_SPIRIT, mentor)
        });
    }
    let mut way =
        |how, id: &str| c.change_in_play(&rules, how, |c| set_way(&rules, c, Some(&id.into())));
    way(InPlay::Given, "quality/warriors-way");
    way(InPlay::Bought, "quality/athletes-way");
    // Only the last one.
    assert_eq!(spent(&c), before + 20);
}

#[test]
fn war_makes_combat_skills_cheaper_in_play() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let war = Some("mentor/war".to_owned());
    c.change_in_play(&rules, InPlay::Given, |c| {
        set_mentor(&rules, c, &MENTOR_SPIRIT, war)
    });
    for (id, to, karma) in [
        ("skill/blades", 2, 2 + 4),
        ("skill/blades", 4, 5 + 7),
        ("skill/sneaking", 3, 2 + 4 + 6),
    ] {
        assert_eq!(edited(&rules, &mut c, |c| rate(&rules, c, id, to)), -karma);
    }
    // Not groups.
    let group = |c: &mut Character| rate_group(&rules, c, FIREARMS, 4);
    assert_eq!(edited(&rules, &mut c, group), -20);
    // Nor at creation.
    let mut new = c.clone();
    new.career = None;
    let karma = |c: &Character| c.karma(&rules).active_skills;
    let paid = karma(&new);
    new.qualities.clear();
    assert_eq!(karma(&new), paid);
}

#[test]
fn a_burnout_keeps_the_metamagics_of_the_way_before() {
    let (rules, _) = rules_and_human();
    let mut c = adept(&rules);
    let unmet = |c: &Character| {
        let errors = c.problems(&rules).errors.texts();
        let unmet = errors.iter().filter(|e| e.starts_with("metamagic `"));
        unmet.count()
    };
    let way = |c: &mut Character, id: &str| {
        c.change_in_play(&rules, InPlay::Bought, |c| {
            set_way(&rules, c, Some(&id.into()))
        });
    };
    let prowess = |c: &mut Character| initiate(c, initiation("supernatural-prowess"));
    way(&mut c, "quality/athletes-way");
    edited(&rules, &mut c, prowess);
    assert_eq!(unmet(&c), 0);
    // Another true Way does not keep it.
    let mut warrior = c.clone();
    way(&mut warrior, "quality/warriors-way");
    assert_eq!(unmet(&warrior), 1);
    let before = c.clone();
    way(&mut c, "quality/burnouts-way");
    assert_eq!(unmet(&c), 0);
    // Also once Magic has risen again and the Burnout's Way is lost.
    c.change_in_play(&rules, InPlay::Given, |c| set_way(&rules, c, None));
    assert_eq!(unmet(&c), 0);
    // But it opens none.
    let mut late = before;
    edited(&rules, &mut late, take_back_initiation);
    way(&mut late, "quality/burnouts-way");
    let metamagic = |id: &str| rules.metamagics.iter().find(|m| m.id == id).unwrap();
    let prowess_id = "metamagic/supernatural-prowess";
    assert!(!late.may_learn_metamagic(&rules, metamagic(prowess_id)));
    edited(&rules, &mut late, prowess);
    assert_eq!(unmet(&late), 1);
}

static BURNOUT: QualityId = QualityId::new("quality/burnouts-way");

fn adept(rules: &Rules) -> Character {
    let mut c = started(rules);
    c.rules.books = vec!["book/sg".into()];
    c.magic.as_mut().unwrap().kind = ADEPT.into();
    c
}

/// Essence 1 as a standard implant.
fn skin() -> GearPick {
    toml::from_str("id = 'bio/orthoskin'\nrating = 4").unwrap()
}

/// What the report has about the Burnout's Way.
fn about_burnout(rules: &Rules, c: &Character) -> Vec<String> {
    let texts = c.creation_report(rules).errors.texts().into_iter();
    texts.filter(|e| e.contains(&*BURNOUT)).collect()
}

#[test]
fn ways_cost_what_is_listed_and_the_burnouts_way_magic() {
    let (rules, _) = rules_and_human();
    let mut c = adept(&rules);
    let way = |id: &QualityId| {
        let id = id.clone();
        move |c: &mut Character| set_way(&rules_and_human().0, c, Some(&id))
    };
    assert_eq!(
        edited(&rules, &mut c, way(&QualityId::new("quality/athletes-way"))),
        -20
    );
    edited(&rules, &mut c, |c| c.gear.push(skin()));
    // One point of Magic is not enough, and what comes later doesn't count.
    let mut early = c.clone();
    let spent = |c: &Character| c.karma_budget(&rules).0;
    let before = spent(&early);
    early.change_in_play(&rules, InPlay::Bought, way(&BURNOUT));
    assert_eq!(spent(&early), before);
    edited(&rules, &mut early, |c| c.gear.push(skin()));
    let missing = format!("quality `{BURNOUT}`: implants must have cost 2 Magic before, not 1");
    assert_eq!(about_burnout(&rules, &early), [missing]);
    edited(&rules, &mut c, |c| c.gear.push(skin()));
    c.change_in_play(&rules, InPlay::Bought, way(&BURNOUT));
    assert!(about_burnout(&rules, &c).is_empty());
}

#[test]
fn only_implants_from_after_burning_out_count_as_alphaware() {
    let (rules, _) = rules_and_human();
    let mut c = adept(&rules);
    let essence = |c: &Character| c.essence(&rules).to_string();
    let buy = |c: &mut Character| edited(&rules, c, |c| c.gear.push(skin()));
    buy(&mut c);
    buy(&mut c);
    let before = c.clone();
    edited(&rules, &mut c, |c| set_way(&rules, c, Some(&BURNOUT)));
    assert_eq!(essence(&c), "4");
    assert_eq!(c.essence_cost_new(&rules, &skin()).to_string(), "0.8");
    buy(&mut c);
    assert_eq!(essence(&c), "3.2");
    // What the file has is what was.
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(essence(&read), "3.2");
    // Taken back, the Way never was.
    let mut never = c.clone();
    edited(&rules, &mut never, |c| set_way(&rules, c, None));
    assert_eq!(essence(&never), "3");
    assert_eq!(never.qualities, before.qualities);

    // Two raises end it, though an implant took a point in between.
    let raise = |c: &mut Character| {
        let to = c.natural(&rules, Attribute::Magic) + 1;
        edited(&rules, c, |c| c.set_natural(&rules, Attribute::Magic, to))
    };
    raise(&mut c);
    buy(&mut c);
    assert_eq!(essence(&c), "2.4");
    assert!(about_burnout(&rules, &c).is_empty());
    let once = c.clone();
    raise(&mut c);
    let over = format!("quality `{BURNOUT}`: lost, as Magic has risen by 2 since");
    assert_eq!(about_burnout(&rules, &c), [over]);
    assert_eq!(essence(&c), "2.4");
    assert_eq!(c.essence_cost_new(&rules, &skin()).to_string(), "1");
    // Lowering Magic again brings it back.
    let rating = once.natural(&rules, Attribute::Magic);
    let mut back = c.clone();
    edited(&rules, &mut back, |c| {
        c.set_natural(&rules, Attribute::Magic, rating)
    });
    assert!(about_burnout(&rules, &back).is_empty());
    c.change_in_play(&rules, InPlay::Given, |c| set_way(&rules, c, None));
    buy(&mut c);
    assert_eq!(essence(&c), "1.4");
}

#[test]
fn who_starts_burned_out_keeps_the_essence_of_creation() {
    let (rules, _) = rules_and_human();
    let mut c = Character::from_toml(include_str!("finished.psr5")).unwrap();
    c.rules.books.push("book/sg".into());
    // Makes room for the rest.
    c.skills.truncate(4);
    set_magic_type(&rules, &mut c, Some(ADEPT.into()));
    c.set_natural(&rules, Attribute::Magic, 4);
    c.gear_karma = 50;
    set_way(&rules, &mut c, Some(&BURNOUT));
    let implant = |id: &str, rating| -> GearPick {
        toml::from_str(&format!("id = '{id}'\nrating = {rating}")).unwrap()
    };
    c.gear = vec![implant("cyber/control-rig", 1)];
    let missing = format!("quality `{BURNOUT}`: implants must have cost 2 Magic before, not 1");
    assert_eq!(about_burnout(&rules, &c), [missing]);
    c.gear.push(implant("cyber/cybereyes", 4));
    let essence = |c: &Character| c.essence(&rules).to_string();
    assert_eq!(essence(&c), "4.8");
    assert_eq!(start_career(&rules, &mut c), Ok(()));
    assert_eq!(essence(&c), "4.8");
    c.change_in_play(&rules, InPlay::Given, |c| set_way(&rules, c, None));
    assert_eq!(essence(&c), "4.8");
    assert_eq!(c.implants_essence(&rules).to_string(), "1.2");
    c.change_in_play(&rules, InPlay::Edited, |c| c.gear.push(skin()));
    assert_eq!(essence(&c), "3.8");
}

#[test]
fn a_drake_pays_the_difference_and_its_debt() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.rules.books = vec!["book/hs".into(), "book/rf".into()];
    c.qualities.push(quality(&LATENT_DRACOMORPHOSIS, None));
    let drake =
        |c: &mut Character| set_dracomorphosis(&rules, c, Some(&QualityId::new("quality/drake")));
    assert_eq!(edited(&rules, &mut c, drake), -140);
    c.qualities[0].owed = 20;
    let pay = |c: &mut Character| c.qualities[0].owed = 5;
    assert_eq!(edited(&rules, &mut c, pay), -15);
    let power = |c: &mut Character| {
        c.qualities[0]
            .drake_powers
            .insert("drake-power/horns".into(), 1);
    };
    assert_eq!(edited(&rules, &mut c, power), -5);
}

#[test]
fn contacts_are_paid_when_new_and_free_after() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let contact = |name: &str| Contact {
        name: name.into(),
        connection: 3,
        loyalty: 2,
        role: None,
        ..Contact::default()
    };
    let add = |name: &str| {
        let contact = contact(name);
        move |c: &mut Character| c.contacts.push(contact)
    };
    assert_eq!(edited(&rules, &mut c, add("Fixr")), -5);
    // Notes are not logged, and nothing gets lost over them.
    let noted = |c: &mut Character| c.contacts[0].notes = "Owes me".into();
    assert_eq!(edited(&rules, &mut c, noted), 0);
    assert_eq!(log(&rules, &c).len(), 1);
    assert_eq!(edited(&rules, &mut c, |c| c.contacts[0].loyalty = 3), 0);
    // Every entry of it takes the new name.
    let rename = |c: &mut Character| c.contacts[0].name = "Fixer".into();
    assert_eq!(edited(&rules, &mut c, rename), 0);
    let texts = [
        "Contact Fixer: Connection 3, Loyalty 2 (-5 Karma)",
        "Contact Fixer: Connection 3, Loyalty 2 → 3",
    ];
    assert_eq!(log(&rules, &c), texts);
    // The same for the role.
    let mut quill = c.clone();
    let role = |c: &mut Character| {
        c.contacts[0].name = "Quill".into();
        c.contacts[0].role = Some(Picked::listed("contact-role/fixer"));
    };
    assert_eq!(edited(&rules, &mut quill, role), 0);
    assert_eq!(
        log(&rules, &quill),
        texts.map(|t| t.replace("Fixer", "Quill (Fixer)"))
    );

    c.change_in_play(&rules, InPlay::Given, add("Doc"));
    let mut lost = c.clone();
    lost.change_in_play(&rules, InPlay::Given, |c| drop(c.contacts.remove(0)));
    assert_eq!(log(&rules, &lost).last().unwrap(), "Contact Fixer lost");
    assert_eq!(lost.karma_budget(&rules), c.karma_budget(&rules));
    let mut joined = c.clone();
    let gang = Contact {
        connection: 1,
        loyalty: 1,
        organization: Some(Picked::listed("organization/street-gang")),
        ..Contact::default()
    };
    let join = |c: &mut Character| c.contacts.push(gang.clone());
    assert_eq!(edited(&rules, &mut joined, join), -5);
    assert_eq!(edited(&rules, &mut c, |c| drop(c.contacts.remove(0))), 5);
    assert_eq!(log(&rules, &c), ["Contact Doc: Connection 3, Loyalty 2"]);

    // Beyond what creation allows, but not beyond the scale.
    let too_much = |c: &Character| {
        let errors = c.problems(&rules).errors.texts();
        errors.iter().any(|e| e.starts_with("contact"))
    };
    c.contacts[0].connection = 12;
    assert!(!too_much(&c));
    c.contacts[0].loyalty = 7;
    assert!(too_much(&c));
}

#[test]
fn chips_improve_a_relationship() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.contacts = [(false, false), (true, false), (false, true)]
        .map(|(family, blackmail)| Contact {
            name: "Fixer".into(),
            connection: 3,
            loyalty: 2,
            family,
            blackmail,
            chips: 5,
            ..Contact::default()
        })
        .into();
    let price = |c: &Character, i: usize, surcharge| {
        let price = loyalty_price(&rules, c, &c.contacts[i], surcharge)?;
        Some((price.chips, price.karma, price.weeks))
    };
    assert_eq!(price(&c, 0, Surcharge::Karma), Some((3, 0, 3)));
    assert_eq!(price(&c, 1, Surcharge::Chips), Some((2, 0, 3)));
    assert_eq!(price(&c, 2, Surcharge::Karma), None);

    let infamy = c.street_cred().total() + 5;
    let infamous = Entry {
        notoriety: infamy.into(),
        ..Entry::default()
    };
    add_reward(&mut c, infamous);
    assert_eq!(price(&c, 0, Surcharge::Karma), Some((3, 2, 3)));
    assert_eq!(price(&c, 0, Surcharge::Chips), Some((7, 0, 3)));
    let unchanged = c.clone();
    assert!(improve_loyalty(&rules, &mut c, 0, Surcharge::Chips).is_err());
    assert!(improve_loyalty(&rules, &mut c, 2, Surcharge::Karma).is_err());
    assert_eq!(c, unchanged);

    let improve = |c: &mut Character| improve_loyalty(&rules, c, 0, Surcharge::Karma).unwrap();
    assert_eq!(edited(&rules, &mut c, improve), -2);
    assert_eq!((c.contacts[0].loyalty, c.contacts[0].chips), (3, 2));
    let logged = "Contact Fixer: Connection 3, Loyalty 2 → 3 (-2 Karma, -3 Chips)";
    assert_eq!(log(&rules, &c).last().unwrap(), logged);

    // Clicks in a row are one entry, and none if they come to nothing.
    let chips = |n: i16| move |c: &mut Character| c.contacts[0].chips += n;
    let entries = log(&rules, &c).len();
    for n in [1, 1, -1, -1] {
        edited(&rules, &mut c, chips(n));
    }
    assert_eq!(log(&rules, &c).len(), entries);
    for n in [-1, -2] {
        assert_eq!(edited(&rules, &mut c, chips(n)), 0);
    }
    edited(&rules, &mut c, |c| c.contacts[0].name = "Quill".into());
    assert_eq!(log(&rules, &c).len(), entries + 1);
    assert_eq!(log(&rules, &c).last().unwrap(), "Contact Quill (-3 Chips)");
    // It had 5 to begin with.
    let adds_up = |c: &Character| {
        let log = &c.career.as_ref().unwrap().log;
        5 + log.iter().map(|e| e.chips).sum::<i32>() == i32::from(c.contacts[0].chips)
    };
    assert!(adds_up(&c));

    let mut most = c.clone();
    for n in [i16::MAX, i16::MIN] {
        edited(&rules, &mut most, |c| c.contacts[0].chips = n);
        assert!(adds_up(&most));
    }

    // A step back returns what was spent, and leaves a balance set along with it.
    let mut set = c.clone();
    let both = |c: &mut Character| (c.contacts[0].loyalty, c.contacts[0].chips) = (2, 9);
    assert_eq!(edited(&rules, &mut set, both), 2);
    assert!(set.contacts[0].chips == 9 && adds_up(&set));
    assert_eq!(edited(&rules, &mut c, |c| c.contacts[0].loyalty = 2), 2);
    assert!(c.contacts[0].chips == 2 && adds_up(&c));
    // A step that was free returns nothing.
    edited(&rules, &mut c, |c| c.contacts[0].loyalty = 3);
    edited(&rules, &mut c, |c| c.contacts[0].loyalty = 2);
    assert!(c.contacts[0].chips == 2 && adds_up(&c));

    // Taken back altogether, a contact leaves nothing in the log.
    let before = log(&rules, &c);
    let doc = Contact {
        name: "Doc".into(),
        connection: 1,
        loyalty: 1,
        ..Contact::default()
    };
    edited(&rules, &mut c, |c| c.contacts.push(doc));
    edited(&rules, &mut c, |c| c.contacts[3].chips = 2);
    assert_eq!(log(&rules, &c).last().unwrap(), "Contact Doc (+2 Chips)");
    edited(&rules, &mut c, |c| drop(c.contacts.pop()));
    assert_eq!(log(&rules, &c), before);

    c.contacts[0].loyalty = rules.creation.loyalty_max;
    assert_eq!(price(&c, 0, Surcharge::Karma), None);
    c.contacts[1].blackmail = true;
    settle_chips(&mut c.contacts[1]);
    assert_eq!(c.contacts[1].chips, 0);
}

#[test]
fn a_mystic_adept_buys_power_points_in_play() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let magic = |c: &mut Character| {
        let magic = c.magic.as_mut().unwrap();
        magic.kind = MYSTIC_ADEPT.into();
        magic.power_points = Some(2);
    };
    magic(&mut c);
    magic(&mut c.career.as_mut().unwrap().created);
    assert_eq!(c.bought_points_range(&rules), 2..=4);
    let set = |points| move |c: &mut Character| c.magic.as_mut().unwrap().power_points = points;
    let raw = [("option/power-points-in-play".into(), RAW.into())].into();
    let raw = rules.with_choices(&raw).unwrap();
    assert_eq!(c.bought_points_range(&raw), 2..=2);
    assert_eq!(edited(&rules, &mut c, set(Some(4))), -10);
    let bought = ["Power Point 3 (-5 Karma)", "Power Point 4 (-5 Karma)"];
    assert_eq!(log(&rules, &c), bought);
    // As written, those are too many.
    let problem = "power points: 4, none for Karma beyond the 2 from creation".to_owned();
    assert!(!c.problems(&rules).errors.texts().contains(&problem));
    assert!(c.problems(&raw).errors.texts().contains(&problem));
    assert_eq!(c.bought_points_range(&raw), 2..=4);
    assert_eq!(edited(&rules, &mut c, set(Some(2))), 10);
    assert_eq!(edited(&rules, &mut c, set(None)), 0);
    let problem = "Power Points: below 2 from creation".to_owned();
    assert!(c.problems(&rules).errors.texts().contains(&problem));
}

#[test]
fn a_focus_is_bonded_for_karma() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let focus = GearPick {
        rating: Some(2),
        ..item(&rules, "focus/power")
    };
    c.gear.push(focus);
    let bond = |on: bool| move |c: &mut Character| c.gear[0].bonded = on;
    let price = i64::from(c.bonding_karma(&rules, &c.gear[0]));
    assert_eq!(price, 12);
    assert_eq!(edited(&rules, &mut c, bond(true)), -price);
    assert_eq!(edited(&rules, &mut c, bond(false)), price);
    assert_eq!(edited(&rules, &mut c, bond(true)), -price);
    let bonded = c.clone();
    // A broken bond returns nothing, and a new one costs again.
    c.change_in_play(&rules, InPlay::Given, bond(false));
    let texts = [
        "Power focus 2 bonded (-12 Karma)",
        "Power focus 2 no longer bonded",
    ];
    assert_eq!(log(&rules, &c), texts);
    c.change_in_play(&rules, InPlay::Bought, bond(true));
    assert_eq!(log(&rules, &c)[2], texts[0]);
    // With the focus the Karma is gone.
    let mut c = bonded.clone();
    assert_eq!(edited(&rules, &mut c, |c| c.gear.clear()), 0);
    let texts = [texts[0], "Power focus 2, lost or used up"];
    assert_eq!(log(&rules, &c), texts);

    // One bonded at creation: giving that up is logged, to be taken back.
    let mut c = bonded;
    c.career
        .as_mut()
        .unwrap()
        .log
        .retain(|e| e.advance.is_none());
    assert_eq!(edited(&rules, &mut c, bond(false)), 0);
    assert_eq!(log(&rules, &c), ["Power focus 2 no longer bonded"]);
    assert_eq!(edited(&rules, &mut c, bond(true)), 0);
    assert!(log(&rules, &c).is_empty());
}

fn item(rules: &Rules, id: &str) -> GearPick {
    gear::new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
}

/// Nuyen left.
fn purse(rules: &Rules, c: &Character) -> i64 {
    i64::from(c.nuyen(rules)) - i64::from(c.nuyen_spent(rules))
}

#[test]
fn gear_is_logged_with_what_was_paid_and_how_it_went() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let predator = item(&rules, "weapon/ares-predator-v");
    let list = i64::from(predator.cost(&rules));
    let had = purse(&rules, &c);
    let trade = |c: &mut Character, how, change: &dyn Fn(&mut Character)| {
        let before = purse(&rules, c);
        c.change_in_play(&rules, how, change);
        purse(&rules, c) - before
    };
    let buy = |c: &mut Character| gear::buy(&rules, c, &vec![], predator.clone());
    let remove = |c: &mut Character| gear::remove(c, &vec![0]);

    // At the list price, taken back whole however it is worn.
    assert_eq!(trade(&mut c, InPlay::Edited, &buy), -list);
    assert_eq!(
        trade(&mut c, InPlay::Edited, &|c| c.gear[0].stowed = true),
        0
    );
    assert_eq!(log(&rules, &c).len(), 1);
    assert_eq!(trade(&mut c, InPlay::Edited, &remove), list);
    assert!(log(&rules, &c).is_empty());

    // At another price, with a part that cost its own; both come back together.
    assert_eq!(trade(&mut c, InPlay::Paid(900), &buy), -900);
    let silencer = item(&rules, "accessory/silencer");
    let part = i64::from(silencer.cost(&rules));
    let fit = |c: &mut Character| gear::buy(&rules, c, &vec![0], silencer.clone());
    assert_eq!(trade(&mut c, InPlay::Edited, &fit), -part);
    let mut mistake = c.clone();
    assert_eq!(trade(&mut mistake, InPlay::Edited, &remove), 900 + part);
    assert_eq!(purse(&rules, &mistake), had);

    // Sold, what was paid stays paid.
    let mut before = c.clone();
    remove(&mut before);
    let gone = before.trade_since(&c, &rules);
    assert_eq!(i64::from(gone.gone), list + part);
    assert!(gone.fenceable && gone.bought == 0);
    assert_eq!(trade(&mut c, InPlay::Sold(200), &remove), 200);
    let [bought, fitted, sold] = &log(&rules, &c)[..] else {
        panic!("{:?}", log(&rules, &c));
    };
    assert!(bought.ends_with("(-900 nuyen)"), "{bought}");
    assert!(fitted.contains("(Ares Predator V)"), "{fitted}");
    assert!(sold.ends_with(", sold (+200 nuyen)"), "{sold}");
}

#[test]
fn spent_gear_returns_nothing_and_counts_against_the_budget() {
    let (rules, _) = rules_and_human();
    let (_, mut c) = rules_and_human();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    c.gear_karma = 5;
    c.gear.push(GearPick {
        quantity: 2,
        ..item(&rules, "medical/trauma-patch")
    });
    begin(&mut c);
    let had = purse(&rules, &c);
    let use_one = |c: &mut Character| c.gear[0].quantity -= 1;
    c.change_in_play(&rules, InPlay::Given, use_one);
    assert_eq!(purse(&rules, &c), had);
    assert_eq!(log(&rules, &c), ["Trauma patch × 2 → 1, lost or used up"]);
    // Another one is not the old one back.
    let one_more = |c: &mut Character| c.gear[0].quantity += 1;
    c.change_in_play(&rules, InPlay::Edited, one_more);
    assert_eq!(purse(&rules, &c), had - 500);
    c.change_in_play(&rules, InPlay::Given, one_more);
    assert_eq!((purse(&rules, &c), log(&rules, &c).len()), (had - 500, 3));

    // A loss of more than there is shows, too.
    add_reward(&mut c, reward("Robbed".into(), 0, -90_000));
    assert_eq!(purse(&rules, &c), had - 90_500);
    let errors = c.problems(&rules).errors.texts();
    assert!(errors.iter().any(|e| e.starts_with("gear: ")), "{errors:?}");
}

#[test]
fn a_lifestyle_is_paid_by_the_month() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let had = purse(&rules, &c);
    let home = LifestylePick::new("lifestyle/low".into());
    c.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles.push(home));
    c.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles[0].months = 2);
    assert_eq!(purse(&rules, &c), had - 4000);
    // A month lived is gone, one paid by mistake comes back.
    let mut lived = c.clone();
    lived.change_in_play(&rules, InPlay::Given, |c| c.lifestyles[0].months = 1);
    assert_eq!(purse(&rules, &lived), had - 4000);
    let texts = [
        "Lifestyle Low: 1 month (-2000 nuyen)",
        "Lifestyle Low: 1 month → 2 months (-2000 nuyen)",
        "Lifestyle Low: 2 months → 1 month, lost or used up",
    ];
    assert_eq!(log(&rules, &lived), texts);
    lived.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles[0].months = 2);
    assert_eq!(purse(&rules, &lived), had - 6000);
    // A name changes nothing about it.
    c.change_in_play(&rules, InPlay::Edited, |c| {
        c.lifestyles[0].name = "Attic".into()
    });
    c.change_in_play(&rules, InPlay::Edited, |c| c.lifestyles[0].months = 1);
    assert_eq!(purse(&rules, &c), had - 2000);
}

const EYES: &str = "cyber/cybereyes";
const RIG: &str = "cyber/control-rig";

/// Buys an implant of this rating.
fn implant(rules: &Rules, c: &mut Character, id: &str, rating: u8) {
    let pick = GearPick {
        rating: Some(rating),
        ..item(rules, id)
    };
    c.change_in_play(rules, InPlay::Paid(0), |c| c.gear.push(pick));
}

/// The special attribute's rating and maximum, and the Essence left.
fn special(rules: &Rules, c: &Character) -> (u8, u8, String) {
    let (attribute, _) = c.magic_start(rules).unwrap();
    let max = c.attribute_max(rules, attribute).unwrap();
    let essence = c.essence(rules).to_string();
    (c.natural(rules, attribute), max, essence)
}

fn raise(rules: &Rules, c: &mut Character, rating: u8) -> i64 {
    let (attribute, start) = c.magic_start(rules).unwrap();
    let raise = |c: &mut Character| rate_attribute(rules, c, attribute, start, rating);
    edited(rules, c, raise)
}

#[test]
fn essence_lost_in_play_stays_lost() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    implant(&rules, &mut c, EYES, 4);
    assert_eq!(special(&rules, &c), (3, 5, "5.5".into()));
    // Paid for once more.
    assert_eq!(raise(&rules, &mut c, 4), -20);
    c.change_in_play(&rules, InPlay::Given, |c| c.gear.clear());
    assert_eq!(special(&rules, &c), (4, 5, "5.5".into()));
    assert_eq!(c.essence_hole(&rules).to_string(), "0.5");
    // New ones fill the hole first: 0.5 of the 2 are free, and of the others 0.5 go with the
    // point lost already.
    implant(&rules, &mut c, RIG, 2);
    assert_eq!(special(&rules, &c), (3, 4, "4".into()));
    assert_eq!(c.essence_hole(&rules), Essence::default());
    let career = c.career.as_ref().unwrap();
    let tolls = career.tolls(&rules).map(|t| (t.essence.as_f64(), t.points));
    assert_eq!(
        tolls.collect::<Vec<_>>(),
        [(0.0, 0), (0.5, 1), (0.0, 0), (0.0, 0), (1.5, 1)]
    );
    assert_eq!(
        Character::from_toml(&c.to_toml().unwrap()).unwrap().career,
        c.career
    );
    assert!(!c.to_toml().unwrap().contains("essence = 0.0"));
}

#[test]
fn a_file_drains_only_the_essence_there_is() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    lose_essence(&rules, &mut c, Essence::from(0.5), String::new()).unwrap();
    let text = c.to_toml().unwrap();
    let with = |entry: &str| Character::parse(&text.replace("essence-drained = 0.5", entry));
    assert!(with("essence-drained = 6").is_ok());
    for refused in ["-1", "6.1", "1e300", "-1e300"] {
        let error = with(&format!("essence-drained = {refused}")).unwrap_err();
        assert!(error.ends_with("Essence lost: from 0 to 6"), "{error}");
    }
    // Nonsense of implants is shown as it is, without a crash.
    let c = with("essence = 1e300").unwrap();
    assert!(c.essence(&rules) < Essence::default());
}

#[test]
fn drained_essence_leaves_no_hole() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    implant(&rules, &mut c, EYES, 4);
    c.change_in_play(&rules, InPlay::Given, |c| c.gear.clear());
    let half = Essence::from(0.5);
    // With the half point of the implant it is still the first.
    lose_essence(&rules, &mut c, half, "Vampire".into()).unwrap();
    assert_eq!(special(&rules, &c), (3, 5, "5".into()));
    assert_eq!(c.essence_hole(&rules), half);
    lose_essence(&rules, &mut c, half, String::new()).unwrap();
    assert_eq!(special(&rules, &c), (2, 4, "4.5".into()));
    // Only the hole of the implant is filled.
    implant(&rules, &mut c, EYES, 4);
    assert_eq!(special(&rules, &c), (2, 4, "4.5".into()));
    assert_eq!(c.essence_hole(&rules), Essence::default());
    implant(&rules, &mut c, RIG, 1);
    assert_eq!(special(&rules, &c), (1, 3, "3.5".into()));
    let log = &c.career.as_ref().unwrap().log;
    let drained = log.iter().filter(|e| e.drained > Essence::default());
    let texts: Vec<_> = drained.map(|e| entry_text(&rules, e)).collect();
    assert_eq!(texts, ["Vampire (-0.5 Essence)", "-0.5 Essence"]);
    let read = Character::from_toml(&c.to_toml().unwrap()).unwrap();
    assert_eq!(read.career, c.career);

    // All there is, but no more.
    for refused in [0.0, -1.0, 3.6, f64::NAN] {
        assert!(lose_essence(&rules, &mut c, refused.into(), String::new()).is_err());
    }
    lose_essence(&rules, &mut c, 3.5.into(), String::new()).unwrap();
    assert_eq!(c.essence(&rules), Essence::default());
    assert!(!c.problems(&rules).errors.is_empty());
}

#[test]
fn an_essence_drain_off_the_log_never_was() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    lose_essence(&rules, &mut c, Essence::points(1), String::new()).unwrap();
    let entry = c.career.as_ref().unwrap().log.len() - 1;
    // The step leads from 3 to 4; without the loss to 5.
    assert_eq!(raise(&rules, &mut c, 4), -20);
    assert_eq!(
        edited(&rules, &mut c, |c| remove_reward(&rules, c, entry)),
        -5
    );
    assert_eq!(special(&rules, &c), (5, 6, "6".into()));
}

#[test]
fn an_implant_taken_back_never_cost_essence() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    implant(&rules, &mut c, EYES, 4);
    raise(&rules, &mut c, 4);
    let take_back = |c: &mut Character| c.gear.clear();
    let mut whole = c.clone();
    // The step led from 3 to 4 and cost 20; without the loss it leads to 5 for 25.
    assert_eq!(edited(&rules, &mut whole, take_back), -5);
    assert_eq!(special(&rules, &whole), (5, 6, "6".into()));
    assert_eq!(raise(&rules, &mut whole, 4), 25);
    assert_eq!(special(&rules, &whole).0, 4);

    // Also from below 0.
    let mut c = started(&rules);
    implant(&rules, &mut c, RIG, 3);
    implant(&rules, &mut c, RIG, 2);
    assert_eq!(special(&rules, &c), (0, 1, "1".into()));
    assert!(!c.burned_out(&rules));
    assert_eq!(raise(&rules, &mut c, 1), -5);
    c.change_in_play(&rules, InPlay::Edited, |c| c.gear.truncate(1));
    assert_eq!(special(&rules, &c), (2, 3, "3".into()));
}

#[test]
fn magic_lost_in_play_burns_out() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let spell = Formula {
        id: rules.spells[0].id.clone(),
        ..Formula::default()
    };
    let learned = |c: &mut Character| {
        learn(c, |m| &mut m.spells, spell.clone());
        rate(&rules, c, "skill/spellcasting", 2);
        c.magic.as_mut().unwrap().tradition = Some("tradition/hermetic".into());
        c.qualities.push(QualityPick {
            mentor: Some("mentor/eagle".into()),
            ..quality("quality/mentor-spirit", None)
        });
    };
    edited(&rules, &mut c, learned);
    let errors = c.problems(&rules).errors;
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    for (id, rating) in [(RIG, 3), (RIG, 2), (EYES, 4)] {
        implant(&rules, &mut c, id, rating);
    }
    assert!(c.burned_out(&rules));
    // They keep what they know.
    assert_eq!(c.problems(&rules).errors.texts(), errors.texts());
    let warnings = c.problems(&rules).warnings.texts();
    let burned = "Essence: burned out at 0.5, mundane for good";
    assert_eq!(warnings, ["lifestyle: none chosen", burned]);

    // Resonance works the same (ruling, user): at 0 it can be raised again.
    let mut c = started(&rules);
    c.career = None;
    c.magic.as_mut().unwrap().kind = "magic-type/technomancer".into();
    c.attributes.remove(&Attribute::Magic);
    c.attributes.insert(Attribute::Resonance, 1);
    begin(&mut c);
    implant(&rules, &mut c, EYES, 4);
    assert_eq!(special(&rules, &c), (0, 5, "5.5".into()));
    assert!(!c.burned_out(&rules));
    assert_eq!(raise(&rules, &mut c, 1), -5);
    implant(&rules, &mut c, RIG, 3);
    implant(&rules, &mut c, RIG, 2);
    assert!(c.burned_out(&rules));
}

#[test]
fn power_points_go_with_magic_lost_in_play() {
    let (rules, _) = rules_and_human();
    for kind in ["magic-type/adept", "magic-type/mystic-adept"] {
        let mut c = started(&rules);
        c.career = None;
        let magic = c.magic.as_mut().unwrap();
        magic.kind = kind.into();
        magic.power_points = kind.contains("mystic").then_some(4);
        begin(&mut c);
        implant(&rules, &mut c, EYES, 4);
        assert_eq!(c.power_points(&rules).1, 3.0, "{kind}");
        let errors = c.problems(&rules).errors.texts();
        assert!(!errors.iter().any(|e| e.contains("ower")), "{errors:?}");
    }
}

/// The training of the newest entries, the oldest of them first.
fn trained(c: &Character, entries: usize) -> Vec<String> {
    let log = &c.career.as_ref().unwrap().log;
    let texts = log[log.len() - entries..].iter();
    texts
        .map(|e| e.training_text().unwrap_or_default())
        .collect()
}

#[test]
fn training_takes_the_time_of_each_step() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let attribute = |c: &mut Character, a, rating| {
        edited(&rules, c, |c| {
            c.attributes.insert(a, rating);
        });
    };
    attribute(&mut c, Attribute::Body, 5);
    assert_eq!(trained(&c, 2), ["4 weeks", "5 weeks"]);
    attribute(&mut c, Attribute::Edge, 4);
    assert_eq!(trained(&c, 1), [""]);
    edited(&rules, &mut c, |c| rate(&rules, c, "skill/gymnastics", 9));
    let days = ["1 day", "2 days", "3 days", "4 days"];
    let weeks = ["5 weeks", "6 weeks", "7 weeks", "8 weeks", "18 weeks"];
    assert_eq!(trained(&c, 9), [&days[..], &weeks].concat());
    edited(&rules, &mut c, |c| rate_group(&rules, c, FIREARMS, 4));
    assert_eq!(trained(&c, 1), ["8 weeks"]);
    let learn = |c: &mut Character| {
        let spell = Formula {
            id: "spell/heal".into(),
            ..Formula::default()
        };
        c.magic.as_mut().unwrap().spells.push(spell);
    };
    edited(&rules, &mut c, learn);
    assert_eq!(trained(&c, 1), ["12 days / hits"]);
}

#[test]
fn qualities_and_homes_change_the_training_from_then_on() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let raise = |c: &mut Character, a, rating| {
        edited(&rules, c, |c| {
            c.attributes.insert(a, rating);
        });
        trained(c, 1).remove(0)
    };
    // The example of Core p.106 / GRW p.106: 4.5 weeks instead of 3, and here 6 instead of 4.
    c.qualities.push(quality("quality/dependents", None));
    assert_eq!(raise(&mut c, Attribute::Logic, 4), "6 weeks");
    assert_eq!(raise(&mut c, Attribute::Logic, 5), "53 days");
    let home = r#"
        id = "lifestyle/high"
        [[entertainment]]
        id = "entertainment/gym"
        [[entertainment]]
        id = "entertainment/shooting-range"
    "#;
    c.lifestyles.push(toml::from_str(home).unwrap());
    // 28 days and 30 % more.
    assert_eq!(raise(&mut c, Attribute::Strength, 4), "37 days");
    assert_eq!(raise(&mut c, Attribute::Charisma, 4), "6 weeks");
    edited(&rules, &mut c, |c| rate(&rules, c, &PISTOLS, 4));
    assert_eq!(trained(&c, 1), ["6 days"]);
    c.qualities = vec![quality("quality/apt-pupil", None)];
    assert_eq!(raise(&mut c, Attribute::Magic, 5), "27 days");
    edited(&rules, &mut c, |c| rate(&rules, c, "skill/arcana", 1));
    edited(&rules, &mut c, |c| rate(&rules, c, "skill/arcana", 4));
    assert_eq!(trained(&c, 1), ["3 days"]);
    // What is in the log stays as it was.
    let first = &c.career.as_ref().unwrap().log[1];
    assert_eq!(first.training_text().unwrap(), "6 weeks");
}

#[test]
fn qualities_change_the_price_of_ranks_in_play() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let pick = |kind| KnowledgePick {
        name: Picked::custom("Any"),
        kind,
        ..Default::default()
    };
    let known = |c: &Character, pick: &KnowledgePick| {
        [1, 2, 3, 5, 6].map(|rating| c.knowledge_rank_price(&rules, pick, rating))
    };
    let active = |c: &Character| [1, 5, 6].map(|rating| c.rank_price(&rules, &PISTOLS, rating));
    let academic = pick(KnowledgeKind::Academic);
    c.qualities = vec![quality("quality/college-education", None)];
    assert_eq!(known(&c, &academic), [1, 2, 2, 4, 5]);
    assert_eq!(known(&c, &pick(KnowledgeKind::Street)), [1, 2, 3, 5, 6]);
    // Never less than 1; on top of the other discount.
    c.qualities
        .push(quality("quality/jack-of-all-trades", None));
    assert_eq!(known(&c, &academic), [1, 1, 1, 3, 7]);
    assert_eq!(active(&c), [1, 9, 14]);
    c.qualities = vec![quality("quality/illiterate", None)];
    let reading = KnowledgePick {
        needs_reading: true,
        ..academic.clone()
    };
    assert_eq!(known(&c, &academic), [1, 2, 3, 5, 6]);
    assert_eq!(known(&c, &reading), [2, 4, 6, 10, 12]);
}

#[test]
fn a_skill_that_needs_reading_is_paid_anew() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.qualities.push(quality("quality/illiterate", None));
    let spent = |c: &Character| c.karma_budget(&rules).0;
    let before = spent(&c);
    edited(&rules, &mut c, |c| {
        add_named_knowledge(&rules, c, Picked::custom("Law"), KnowledgeKind::Academic)
    });
    let i = c.knowledge.len() - 1;
    edited(&rules, &mut c, |c| {
        edit_knowledge(&rules, c, i, |k| k.rating = Some(3))
    });
    assert_eq!(spent(&c) - before, 6);
    assert!(can_need_reading(&rules, &c, &c.knowledge[i]));
    let reading = |c: &mut Character, on| {
        edited(&rules, c, |c| {
            edit_knowledge(&rules, c, i, |k| k.needs_reading = on)
        });
        spent(c) - before
    };
    assert_eq!(reading(&mut c, true), 12);
    assert_eq!(reading(&mut c, false), 6);
}

#[test]
fn a_linguist_learns_languages_in_half_the_time() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.qualities.push(quality("quality/linguist", None));
    for (kind, time) in [
        (KnowledgeKind::Language, "2 days"),
        (KnowledgeKind::Street, "4 days"),
    ] {
        let name = Picked::custom(time);
        edited(&rules, &mut c, |c| {
            add_named_knowledge(&rules, c, name, kind);
            let i = c.knowledge.len() - 1;
            edit_knowledge(&rules, c, i, |k| k.rating = Some(4));
        });
        assert_eq!(trained(&c, 1), [time]);
    }
}

#[test]
fn earned_karma_is_not_less_for_losses() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    add_reward(&mut c, reward("Fined".into(), -20, 0));
    edited(&rules, &mut c, |c| {
        c.attributes.insert(Attribute::Body, 4);
    });
    assert_eq!(c.career.unwrap().karma_earned(), 500);
}

#[test]
fn what_came_and_went_often_is_no_puzzle() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.career = None;
    c.gear = vec![item(&rules, "ammo/regular-ammo")];
    begin(&mut c);
    let quantity = |c: &mut Character, how, n| {
        c.change_in_play(&rules, how, |c| c.gear[0].quantity = n);
    };
    // Long enough that trying every chain of entries would never end.
    for _ in 0..50 {
        quantity(&mut c, InPlay::Paid(20), 2);
        quantity(&mut c, InPlay::Given, 1);
    }
    c.change_in_play(&rules, InPlay::Edited, |c| c.gear.clear());
    assert_eq!(c.career.unwrap().log.len(), 101);
}

fn initiation(metamagic: &str) -> Initiation {
    Initiation {
        metamagic: format!("metamagic/{metamagic}"),
        ..Initiation::default()
    }
}

fn metamagics(c: &Character) -> Vec<&str> {
    let ids = c.initiations().iter().map(|i| &*i.metamagic);
    ids.map(|id| id.trim_start_matches("metamagic/")).collect()
}

#[test]
fn a_grade_costs_less_for_each_discount() {
    let (rules, _) = rules_and_human();
    let price = |grade, group, ordeal, schooling| {
        let initiation = Initiation {
            group,
            ordeal,
            schooling,
            ..Initiation::default()
        };
        initiation.karma(&rules, grade)
    };
    assert_eq!(
        [1, 2, 3].map(|g| price(g, false, false, false)),
        [13, 16, 19]
    );
    // 11.7, 10.4, 9.1 and 13.3, each rounded up once.
    assert_eq!(price(1, true, false, false), 12);
    assert_eq!(price(1, true, true, false), 11);
    assert_eq!(price(1, true, true, true), 10);
    assert_eq!(price(3, true, true, true), 14);
    // Exact ones stay as they are.
    let tens = Initiation {
        ordeal: true,
        ..Initiation::default()
    };
    assert_eq!(tens.karma(&rules, 10), 36);
}

#[test]
fn initiation_raises_the_magic_maximum() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let max = |c: &Character| c.attribute_max(&rules, Attribute::Magic);
    let schooled = Initiation {
        schooling: true,
        ..initiation("centering")
    };
    let nuyen = |c: &Character| i64::from(c.nuyen(&rules)) - i64::from(c.nuyen_spent(&rules));
    let had = nuyen(&c);
    assert_eq!(max(&c), Some(6));
    assert_eq!(edited(&rules, &mut c, |c| initiate(c, schooled)), -12);
    assert_eq!(
        edited(&rules, &mut c, |c| initiate(c, initiation("masking"))),
        -16
    );
    assert_eq!((max(&c), nuyen(&c)), (Some(8), had - 10_000));
    let entry = c.career.as_ref().unwrap().log.last().unwrap();
    let test = "Arcana + Intuition [Astral] (2, 1 month)";
    assert_eq!(entry.training_text().as_deref(), Some(test));
    // Cheaper after all, and without the school.
    let alone = |i: &mut Initiation| (i.ordeal, i.schooling) = (true, false);
    assert_eq!(edited(&rules, &mut c, |c| set_initiation(c, 1, alone)), 0);
    assert_eq!(nuyen(&c), had);
    let group = |i: &mut Initiation| i.group = true;
    assert_eq!(edited(&rules, &mut c, |c| set_initiation(c, 2, group)), 1);
    let lone = "initiation with a group: needs the bond to a magical group";
    let errors = |c: &Character| c.creation_report(&rules).errors;
    assert!(errors(&c).iter().any(|p| p.text == lone));
    assert_eq!(edited(&rules, &mut c, take_back_initiation), 15);
    assert_eq!(edited(&rules, &mut c, take_back_initiation), 12);
    assert_eq!((max(&c), c.initiate_grade()), (Some(6), 0));
    assert!(c.career.unwrap().log.iter().all(|e| e.advance.is_none()));
}

#[test]
fn who_initiates_at_creation() {
    let (rules, _) = rules_and_human();
    let choice = [("option/initiation-at-creation".into(), "any-level".into())].into();
    let any = rules.with_choices(&choice).unwrap();
    let mut c = started(&rules);
    c.career = None;
    let e = Priority::E;
    let priorities = Priorities {
        metatype: e,
        attributes: e,
        magic: e,
        skills: e,
        resources: e,
    };
    let creations = [
        None,
        Some(Level::Street),
        Some(Level::Standard),
        Some(Level::Prime),
    ];
    for level in creations {
        c.creation = match level {
            None => Creation::PointBuy { level },
            Some(_) => Creation::SumToTen { level, priorities },
        };
        let mut initiated = c.clone();
        initiate(&mut initiated, initiation("centering"));
        let problem = "initiation: not at creation".to_owned();
        for (rules, may) in [(&rules, level == Some(Level::Prime)), (&any, true)] {
            assert_eq!(c.initiation_problem(rules).is_none(), may, "{level:?}");
            let errors = initiated.problems(rules).errors.texts();
            assert_eq!(!errors.contains(&problem), may, "{level:?}");
        }
    }
}

#[test]
fn grades_from_creation_stay_in_play() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.career = None;
    let spent = |c: &Character| (c.karma_budget(&rules).0, c.nuyen_spent(&rules));
    let (karma, nuyen) = spent(&c);
    let schooled = Initiation {
        schooling: true,
        ..initiation("centering")
    };
    initiate(&mut c, schooled);
    for id in ["masking", "shielding", "fixation"] {
        initiate(&mut c, initiation(id));
    }
    assert_eq!(initiation_range(&rules, &c), 1..=4);
    assert_eq!(c.karma(&rules).initiation, 12 + 16 + 19 + 22);
    assert_eq!(spent(&c), (karma + 69, nuyen + 10_000));

    begin(&mut c);
    assert!(initiation_range(&rules, &c).is_empty());
    // One of them goes with Magic, and the grade bought instead can be taken back.
    implant(&rules, &mut c, EYES, 4);
    assert_eq!(metamagics(&c), ["centering", "masking", "shielding"]);
    assert!(initiation_range(&rules, &c).is_empty());
    raise(&rules, &mut c, 4);
    edited(&rules, &mut c, |c| initiate(c, initiation("quickening")));
    assert_eq!(initiation_range(&rules, &c), 4..=4);
    assert_eq!(edited(&rules, &mut c, take_back_initiation), 22);
    assert_eq!(metamagics(&c), ["centering", "masking", "shielding"]);
}

#[test]
fn what_initiation_may_give() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let offered = |c: &Character| -> Vec<String> {
        let all = rules.metamagics.iter();
        let ids = all.filter(|m| c.may_learn_metamagic(&rules, m));
        ids.map(|m| m.id.replace("metamagic/", "")).collect()
    };
    let has = |c: &Character, id: &str| offered(c).iter().any(|o| o == id);
    let errors = |c: &Character| c.problems(&rules).errors.texts();
    assert!(!has(&c, "power-point") && has(&c, "centering"));
    for id in ["centering", "masking", "shielding", "fixation"] {
        assert_eq!(c.initiation_problem(&rules), None);
        edited(&rules, &mut c, |c| initiate(c, initiation(id)));
    }
    assert!(!has(&c, "centering"));
    assert!(!errors(&c).iter().any(|e| e.contains("nitiat")));
    assert!(c.initiation_problem(&rules).is_some());
    let twice = |c: &mut Character| initiate(c, initiation("centering"));
    let mut again = c.clone();
    edited(&rules, &mut again, twice);
    let problem = "metamagic `metamagic/centering`: listed twice";
    assert_eq!(again.check(&rules).texts(), [problem]);
    edited(&rules, &mut c, |c| initiate(c, initiation("power-point")));
    let errors = errors(&c);
    for problem in [
        "metamagic `metamagic/power-point`: requirements not met",
        "initiate grade: 5, at most Magic 4",
    ] {
        assert!(errors.iter().any(|e| e == problem), "{errors:?}");
    }
    let (_, mut new) = rules_and_human();
    assert!(new.initiation_problem(&rules).is_some());
    new.magic.clone_from(&started(&rules).magic);
    assert!(new.initiation_problem(&rules).is_some());
}

/// The metamagics the magic type is offered with these qualities, tradition, and grades before.
fn offers(kind: &str, change: impl FnOnce(&mut Character)) -> Box<dyn Fn(&str) -> bool> {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.magic.as_mut().unwrap().kind = format!("magic-type/{kind}");
    change(&mut c);
    let all = rules.metamagics.iter();
    let ids = all.filter(|m| c.may_learn_metamagic(&rules, m));
    let ids: Vec<_> = ids.map(|m| m.id.clone()).collect();
    Box::new(move |id| ids.contains(&format!("metamagic/{id}")))
}

#[test]
fn metamagics_of_adepts_and_their_ways() {
    let adept = offers("adept", |_| {});
    let athlete = offers("adept", |c| {
        c.qualities.push(quality("quality/athletes-way", None))
    });
    let wizard = offers("adept", |c| {
        c.qualities.push(quality("quality/magicians-way", None))
    });
    let mystic = offers("mystic-adept", |_| {});
    let magician = offers("magician", |_| {});
    for (id, may) in [
        ("masking", [true; 5]),
        ("adept-centering", [true, true, true, true, false]),
        ("centering", [false, false, true, true, true]),
        ("supernatural-prowess", [false, true, true, false, false]),
        ("exorcism", [false, false, true, true, true]),
        ("harmonious-defense", [false; 5]),
    ] {
        let all = [&adept, &athlete, &wizard, &mystic, &magician].map(|has| has(id));
        assert_eq!(all, may, "{id}");
    }
}

#[test]
fn metamagics_after_others() {
    let after = |ids: &'static [&str]| {
        offers("mystic-adept", |c| {
            c.qualities.push(quality("quality/speakers-way", None));
            for id in ids {
                initiate(c, initiation(id));
            }
        })
    };
    let (none, some) = (
        after(&[]),
        after(&["flexible-signature", "presence-con", "adept-centering"]),
    );
    for id in ["flux", "astral-bluff", "infusion"] {
        assert_eq!([none(id), some(id)], [false, true], "{id}");
    }
    // Presence is for one skill.
    let id = "presence-etiquette";
    assert_eq!([none(id), some(id)], [true, false]);

    // Only a grade before counts.
    let (rules, _) = rules_and_human();
    let unmet = |ids: [&str; 2]| {
        let mut c = started(&rules);
        c.rules.books = vec!["book/sg".into()];
        for id in ids {
            edited(&rules, &mut c, |c| initiate(c, initiation(id)));
        }
        let errors = c.problems(&rules).errors.texts();
        let unmet = errors.iter().filter(|e| e.contains("requirements not met"));
        unmet.count()
    };
    assert_eq!(unmet(["shielding", "absorption"]), 0);
    assert_eq!(unmet(["absorption", "shielding"]), 1);
}

#[test]
fn metamagics_of_spirits_and_traditions() {
    let follows = |tradition: &str| {
        let tradition = Some(format!("tradition/{tradition}"));
        offers("magician", |c| {
            c.magic.as_mut().unwrap().tradition = tradition
        })
    };
    // The hermetic spirits are those of fire, air, earth, water and man.
    let hermetic = follows("hermetic");
    let new = |has: &dyn Fn(&str) -> bool| {
        let types = ["fire", "man", "beasts", "task"];
        types.map(|id| has(&format!("spirit-expansion-umt-{id}")))
    };
    assert_eq!(new(&hermetic), [false, false, true, true]);
    assert_eq!(new(&follows("draconic")), [false; 4]);
    assert_eq!(new(&follows("pariah")), [false; 4]);
    assert_eq!(new(&offers("adept", |_| {})), [false; 4]);

    assert!(!hermetic("tarot-summoning-cups"));
    // Divination comes first.
    assert!(!follows("tarot")("tarot-summoning-cups"));
    let tarot = offers("magician", |c| {
        c.magic.as_mut().unwrap().tradition = Some("tradition/tarot".into());
        initiate(c, initiation("divination"));
    });
    assert!(tarot("tarot-summoning-cups") && !tarot("tarot-summoning-major-arcana"));
    let all = offers("magician", |c| {
        c.magic.as_mut().unwrap().tradition = Some("tradition/tarot".into());
        initiate(c, initiation("divination"));
        for suit in ["blades", "coins", "batons", "cups"] {
            initiate(c, initiation(&format!("tarot-summoning-{suit}")));
        }
    });
    assert!(all("tarot-summoning-major-arcana") && !all("tarot-summoning-cups"));

    // An art's first ritual.
    assert!(!hermetic("danger-sense"));
    let augur = offers("magician", |c| initiate(c, initiation("divination")));
    assert!(augur("danger-sense") && !augur("divination"));
}

#[test]
fn metamagics_add_spirits_and_lower_drain() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let ball = rules.spells.iter().find(|s| s.id == "spell/manaball");
    let ball = ball.unwrap();
    assert!(c.further_spirits(&rules).is_empty());
    assert_eq!(c.spellcasting_drain(&rules, ball), ball.drain);
    for id in [
        "spirit-expansion-umt-beasts",
        "structured-spellcasting",
        "spirit-expansion-shedim",
    ] {
        initiate(&mut c, initiation(id));
    }
    let spirits = ["spirit/beasts", "spirit/shedim"];
    assert_eq!(c.further_spirits(&rules), spirits);
    assert_eq!(c.spellcasting_drain(&rules, ball), ball.drain - 1);
}

#[test]
fn metamagics_add_the_grade() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let magic = c.magic.as_mut().unwrap();
    magic.kind = "magic-type/mystic-adept".into();
    magic.tradition = Some("tradition/hermetic".into());
    for id in ["centering", "adept-centering", "shielding"] {
        initiate(&mut c, initiation(id));
    }
    let when = |id: &str, by| (format!("condition/{id}"), by);
    for test in [Test::Drain, Test::AdeptDrain] {
        let drain = c.test_pool(&rules, test);
        assert_eq!(conditional(&drain), [when("centering", 3)]);
    }
    let firing = skill_dice(&c, &rules, "skill/pistols");
    assert_eq!(conditional(&firing), [when("adept-centering", 3)]);
    assert_eq!(situational_of(&c, &rules), [when("spell-defense", 3)]);

    // 1 + grade.
    initiate(&mut c, initiation("stillness-of-the-void"));
    let resisting = when("resisting-detection-spells-in-stillness", 5);
    assert!(situational_of(&c, &rules).contains(&resisting));

    let magic = c.magic.as_mut().unwrap();
    magic.enhancements = vec![
        "enhancement/claws".into(),
        "enhancement/digital-celerity".into(),
    ];
    assert_eq!(c.stat_value(&rules, Stat::UnarmedDamage).total(), 1);
    rate(&rules, &mut c, "skill/palming", 1);
    let palming = c.dice_pool(&rules, &SkillId::new("skill/palming"), None);
    let palming = palming.map_or(Vec::new(), |p| p.bonuses);
    let opposed = palming.iter().find(|b| b.kind == BonusKind::Opposed);
    assert_eq!(opposed.map(|b| b.by), Some(-4));
}

#[test]
fn only_the_higher_danger_sense_counts() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.magic.as_mut().unwrap().kind = "magic-type/mystic-adept".into();
    let surprise = |c: &Character| c.test_pool(&rules, Test::Surprise).modifier();
    let sensing = |c: &mut Character, level| {
        c.magic.as_mut().unwrap().powers = vec![PowerPick {
            id: "adept-power/danger-sense".into(),
            level: Some(level),
            ..PowerPick::default()
        }];
    };
    for id in ["divination", "danger-sense"] {
        initiate(&mut c, initiation(id));
    }
    assert_eq!(surprise(&c), 2);
    sensing(&mut c, 1);
    assert_eq!(surprise(&c), 2);
    sensing(&mut c, 3);
    assert_eq!(surprise(&c), 3);
}

#[test]
fn arts_give_their_first_ritual() {
    let (rules, _) = rules_and_human();
    let ritual = |id: &str| RitualPick {
        id: format!("ritual/{id}"),
        detail: None,
    };
    let mut c = started(&rules);
    c.rules.books = vec!["book/sg".into()];
    let unmet = |c: &Character| {
        let errors = c.problems(&rules).errors.texts();
        errors.iter().filter(|e| e.contains("not met")).count()
    };
    // Those of the art need the initiation, not only its ritual.
    let magic = c.magic.as_mut().unwrap();
    magic.rituals = vec![ritual("aspect-mana-line"), ritual("ley-sight")];
    assert_eq!(unmet(&c), 2);
    c.magic.as_mut().unwrap().rituals.clear();
    begin(&mut c);

    // The first ritual comes with the grade, the others cost Karma alone.
    let geomancy = edited(&rules, &mut c, |c| initiate(c, initiation("geomancy")));
    assert_eq!(geomancy, -13);
    assert_eq!(c.rituals(&rules), [ritual("aspect-mana-line")]);
    let learned = edited(&rules, &mut c, |c| {
        learn(c, |m| &mut m.rituals, ritual("ley-sight"))
    });
    assert_eq!(learned, -5);
    assert_eq!(unmet(&c), 0);
    let mut twice = c.clone();
    learn(&mut twice, |m| &mut m.rituals, ritual("aspect-mana-line"));
    let problem = "ritual `ritual/aspect-mana-line`: listed twice";
    assert_eq!(twice.check(&rules).texts(), [problem]);

    // Either ritual of Invocation opens the art to the other.
    edited(&rules, &mut c, |c| {
        initiate(c, initiation("invocation-ally"))
    });
    let other = ritual("summon-great-form-spirit");
    edited(&rules, &mut c, |c| learn(c, |m| &mut m.rituals, other));
    assert_eq!(unmet(&c), 0);
    let may = |c: &Character, id: &str| {
        let mut all = rules.metamagics.iter();
        let metamagic = all.find(|m| m.id == format!("metamagic/{id}")).unwrap();
        c.may_learn_metamagic(&rules, metamagic)
    };
    assert!(!may(&c, "invocation-great-form"));
    // Necromancy is only for who summons too.
    assert!(may(&c, "necromancy"));
    let magic = c.magic.as_mut().unwrap();
    magic.kind = "magic-type/aspected-magician".into();
    magic.aspect = Some("skill-group/sorcery".into());
    assert!(!may(&c, "necromancy") && may(&c, "divination"));
}

#[test]
fn initiates_learn_enchantments_and_enhancements() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.rules.books = vec!["book/sg".into()];
    begin(&mut c);
    let unmet = |c: &Character| {
        let errors = c.problems(&rules).errors.texts();
        errors.iter().filter(|e| e.contains("not met")).count()
    };
    let govi = |c: &mut Character| learn(c, |m| &mut m.enchantments, "enchantment/govi".into());
    let logged = |c: &Character| {
        let entry = c.career.as_ref().unwrap().log.last().unwrap();
        (entry_label(&rules, entry), entry.training)
    };
    assert_eq!(edited(&rules, &mut c, govi), -5);
    assert_eq!(logged(&c), ("Govi".into(), 12));
    assert_eq!(unmet(&c), 1);
    // Either ritual of Invocation opens the art.
    edited(&rules, &mut c, |c| {
        initiate(c, initiation("invocation-ally"))
    });
    assert_eq!(unmet(&c), 0);
    c.magic.as_mut().unwrap().enchantments.push("x".into());
    c.magic
        .as_mut()
        .unwrap()
        .enchantments
        .push("enchantment/govi".into());
    let problems = [
        "unknown enchantment `x`",
        "enchantment `enchantment/govi`: listed twice",
    ];
    assert_eq!(c.check(&rules).texts(), problems);

    // An enhancement needs the power, the Way and a grade, and goes back for what it cost.
    let mut c = started(&rules);
    c.rules.books = vec!["book/sg".into()];
    c.magic.as_mut().unwrap().kind = ADEPT.into();
    begin(&mut c);
    let walking = "enhancement/air-walking".to_owned();
    let walk = |c: &mut Character| learn(c, |m| &mut m.enhancements, walking.clone());
    assert_eq!(edited(&rules, &mut c, walk), -2);
    assert_eq!(logged(&c), ("Air Walking".into(), 1));
    c.magic.as_mut().unwrap().powers.push(PowerPick {
        id: "adept-power/light-body".into(),
        level: Some(1),
        ..PowerPick::default()
    });
    initiate(&mut c, initiation("masking"));
    // The Magician's Way opens only the metamagics of the others.
    set_way(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/magicians-way")),
    );
    assert_eq!(unmet(&c), 1);
    set_way(
        &rules,
        &mut c,
        Some(&QualityId::new("quality/athletes-way")),
    );
    assert_eq!(unmet(&c), 0);
    let mut without = c.clone();
    without.magic.as_mut().unwrap().initiations.clear();
    assert_eq!(unmet(&without), 1);
    let forget = |c: &mut Character| c.magic.as_mut().unwrap().enhancements.clear();
    let mut without = c.clone();
    forget(&mut without);
    assert_eq!(losses(&rules, &c, &without), ["Air Walking"]);
    assert_eq!(edited(&rules, &mut c, forget), 2);
}

#[test]
fn techniques_cost_karma_at_creation() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.career = None;
    let karma = |c: &Character| {
        let karma = c.karma(&rules);
        (karma.spells, karma.enhancements)
    };
    assert_eq!(karma(&c), (0, 0));
    let (free, _) = c.formula_limits(&rules);
    let magic = c.magic.as_mut().unwrap();
    magic.enchantments = vec!["enchantment/govi".into(); free + 1];
    magic.enhancements = vec!["enhancement/claws".into()];
    assert_eq!(karma(&c), (5, 2));
}

#[test]
fn adepts_learn_their_own_rituals() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.magic.as_mut().unwrap().kind = ADEPT.into();
    c.rules.books = vec!["book/sg".into()];
    begin(&mut c);
    let mut learned = |id: &str, detail: Option<&str>| {
        let pick = RitualPick {
            id: format!("ritual/{id}"),
            detail: detail.map(Into::into),
        };
        edited(&rules, &mut c, |c| learn(c, |m| &mut m.rituals, pick));
        let all = c.problems(&rules).errors.texts();
        let about = ["ritual", "spells"];
        all.into_iter()
            .filter(|e| about.iter().any(|a| e.contains(a)))
            .collect::<Vec<_>>()
    };
    let unmet = ["ritual `ritual/empower`: requirements not met"];
    assert_eq!(learned("empower", None), unmet);
    // One per kind of animal.
    assert!(learned("attune-animal", Some("Lynx")).is_empty());
    assert!(learned("attune-animal", Some("Crow")).is_empty());
    let other = "rituals: skill `skill/ritual-spellcasting` not available to `magic-type/adept`";
    assert_eq!(learned("ward", None), [other]);
}

#[test]
fn adepts_take_power_points_for_grades() {
    let (rules, _) = rules_and_human();
    for (kind, bought, points) in [
        ("magic-type/adept", None, 6.0),
        ("magic-type/mystic-adept", Some(2), 4.0),
    ] {
        let mut c = started(&rules);
        c.career = None;
        let magic = c.magic.as_mut().unwrap();
        magic.kind = kind.into();
        magic.power_points = bought;
        begin(&mut c);
        for _ in 0..2 {
            edited(&rules, &mut c, |c| initiate(c, initiation("power-point")));
        }
        assert_eq!(c.power_points(&rules).1, points, "{kind}");
        let errors = c.problems(&rules).errors.texts();
        assert!(
            !errors.iter().any(|e| e.contains("metamagic")),
            "{errors:?}"
        );
    }
}

#[test]
fn a_grade_lost_with_magic_is_gone() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    for id in ["centering", "masking", "shielding", "fixation"] {
        edited(&rules, &mut c, |c| initiate(c, initiation(id)));
    }
    let left = c.karma_budget(&rules);
    implant(&rules, &mut c, EYES, 4);
    // No Karma back, and none with Magic raised again.
    assert_eq!(c.karma_budget(&rules), left);
    assert_eq!(metamagics(&c), ["centering", "masking", "shielding"]);
    raise(&rules, &mut c, 4);
    assert_eq!(metamagics(&c), ["centering", "masking", "shielding"]);
    let lost = c.career.as_ref().unwrap().grades_lost(&rules);
    assert_eq!(lost, [0, 0, 0, 0, 0, 1, 0]);
    assert_eq!(
        edited(&rules, &mut c, |c| initiate(c, initiation("masking"))),
        -22
    );
    let toml = c.to_toml().unwrap();
    assert_eq!(Character::from_toml(&toml).unwrap(), c);
    // Without the loss the last one is a fifth grade, for 25.
    edited(&rules, &mut c, take_back_initiation);
    edited(&rules, &mut c, |c| initiate(c, initiation("quickening")));
    let whole = edited(&rules, &mut c, |c| c.gear.clear());
    assert_eq!(c.initiate_grade(), 5);
    assert_eq!(metamagics(&c)[3..], ["fixation", "quickening"]);
    // Magic 5 for 25 instead of 4 for 20, and 25 instead of 22.
    assert_eq!(whole, -8);
}

fn submersion(echo: &str) -> Initiation {
    Initiation {
        metamagic: format!("echo/{echo}"),
        ..Initiation::default()
    }
}

#[test]
fn technomancers_submerge() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.career = None;
    c.magic.as_mut().unwrap().kind = "magic-type/technomancer".into();
    c.attributes.remove(&Attribute::Magic);
    c.attributes.insert(Attribute::Resonance, 4);
    let creation = "submersion is for play, not for creation";
    assert_eq!(c.initiation_problem(&rules), Some(creation));
    begin(&mut c);
    let submerge = |c: &mut Character, echo| {
        assert!(c.may_learn_metamagic(&rules, submersion(echo).metamagic(&rules).unwrap()));
        edited(&rules, c, |c| initiate(c, submersion(echo)))
    };
    assert_eq!(submerge(&mut c, "overclocking"), -13);
    assert_eq!(submerge(&mut c, "firewall-upgrade"), -16);
    assert_eq!(submerge(&mut c, "firewall-upgrade"), -19);
    assert_eq!(c.attribute_max(&rules, Attribute::Resonance), Some(9));
    let entry = c.career.as_ref().unwrap().log.last().unwrap();
    assert_eq!(entry.training_text(), None);
    let label = crate::names::entry_label(&rules, entry);
    assert_eq!(label, "Submersion grade 3: Firewall Upgrade");

    let report = |c: &Character, change: &dyn Fn(&mut Vec<Initiation>)| {
        let mut c = c.clone();
        change(&mut c.magic.as_mut().unwrap().initiations);
        let errors = c.check(&rules).into_iter();
        let errors = errors.chain(c.creation_report(&rules).errors);
        errors.map(|p| p.text).collect::<Vec<_>>().join("\n")
    };

    // A group takes 10 % off the 13 Karma, a task 20 %, rounded up like initiation; no bond needed.
    for (group, ordeal, karma) in [(true, false, 12), (false, true, 11), (true, true, 10)] {
        let mut cheaper = submersion("overclocking");
        (cheaper.group, cheaper.ordeal) = (group, ordeal);
        assert_eq!(cheaper.karma(&rules, 1), karma);
        let errors = report(&c, &|all| all[0] = cheaper.clone());
        assert!(
            !errors.contains("group") && !errors.contains("echo"),
            "{errors}"
        );
    }

    // Twice at most, once by default, and no metamagics.
    let may = |c: &Character, id: &str| {
        let gift = Initiation {
            metamagic: id.into(),
            ..Initiation::default()
        };
        c.may_learn_metamagic(&rules, gift.metamagic(&rules).unwrap())
    };
    for id in ["firewall-upgrade", "overclocking"] {
        assert!(!may(&c, &format!("echo/{id}")));
    }
    assert!(!may(&c, "metamagic/masking"));
    assert!(!may(&started(&rules), "echo/overclocking"));

    let mut more = c.clone();
    initiate(&mut more, submersion("resonance-edit"));
    let changes = crate::wording::changes_in_words(&rules, &c, &more);
    assert_eq!(changes, ["Added submersion Resonance [Edit]"]);

    assert!(!report(&c, &|_| {}).contains("echo"));
    let more = |echoes: &'static [&str]| {
        move |all: &mut Vec<Initiation>| all.extend(echoes.iter().map(|e| submersion(e)))
    };
    type Change<'a> = &'a dyn Fn(&mut Vec<Initiation>);
    let wrong: [(Change, &str); 5] = [
        (
            &more(&["firewall-upgrade"]),
            "echo `echo/firewall-upgrade`: at most 2 times",
        ),
        (
            &more(&["overclocking"]),
            "echo `echo/overclocking`: listed twice",
        ),
        (
            &more(&["resonance-edit", "resonance-fork"]),
            "submersion grade: 5, at most Resonance 4",
        ),
        (
            &|all| all[0].schooling = true,
            "no schooling for submersion",
        ),
        (
            &|all| all[0] = initiation("masking"),
            "metamagic `metamagic/masking`: requirements not met",
        ),
    ];
    for (change, problem) in wrong {
        let errors = report(&c, change);
        assert!(errors.contains(problem), "{problem}: {errors}");
    }

    // The newest go with Resonance.
    submerge(&mut c, "resonance-edit");
    let highest = "the submersion grade can't be higher than Resonance";
    assert_eq!(c.initiation_problem(&rules), Some(highest));
    implant(&rules, &mut c, EYES, 4);
    assert_eq!(c.initiate_grade(), 3);
    assert_eq!(c.initiations()[2].metamagic, "echo/firewall-upgrade");
}

#[test]
fn magical_groups_cost_karma_and_dues() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let group = |name: &str| MagicalGroup {
        name: name.into(),
        dues: 100,
        dues_per_year: true,
        currency: None,
        strictures: [
            (Stricture::ExclusiveMembership, false),
            (Stricture::Secrecy, false),
        ]
        .into(),
        penalties: BTreeSet::new(),
    };
    let leave = |c: &mut Character| leave_group(c, 0);
    let texts = |c: &Character| -> Vec<String> {
        let errors = c.creation_report(&rules).errors.into_iter();
        errors.map(|p| p.text).collect()
    };
    let has = |c: &Character, text: &str| texts(c).iter().any(|t| t.contains(text));

    assert!(!c.had_magical_group());
    assert_eq!(edited(&rules, &mut c, |c| join_group(c, group("ASPS"))), -5);
    // A twelfth of the year, rounded up; the rest is told, not logged.
    assert_eq!(c.group_dues(&rules), 9);
    let log = |c: &Character| c.career.as_ref().unwrap().log.len();
    let entries = log(&c);
    let heal = rules.spells.iter().find(|s| s.id == "spell/heal").unwrap();
    let broken = |g: &mut MagicalGroup| {
        g.strictures.insert(Stricture::Secrecy, true);
    };
    assert_eq!(edited(&rules, &mut c, |c| set_group(c, 0, broken)), 0);
    assert_eq!(c.preparation_drain(heal), heal.drain + 1);
    assert_eq!(c.spellcasting_drain(&rules, heal), heal.drain + 1);
    // Its entry goes by the new name, so joining it can still be taken back.
    let rename = |g: &mut MagicalGroup| g.name = "Preservers".into();
    assert_eq!(edited(&rules, &mut c, |c| set_group(c, 0, rename)), 0);
    assert_eq!(log(&c), entries);
    let mut back = c.clone();
    assert_eq!(edited(&rules, &mut back, leave), 5);
    assert!(!back.had_magical_group());

    // A second group breaks the first one's exclusive membership; two such can't be.
    assert_eq!(c.stricture_drain(), 1);
    let mut both = c.clone();
    let open = MagicalGroup {
        strictures: BTreeMap::new(),
        ..group("Open")
    };
    join_group(&mut both, open);
    assert_eq!(both.stricture_drain(), 2);
    let alone = "only one can have exclusive membership";
    assert!(!has(&both, alone));
    set_group(&mut both, 1, |g| *g = group("Closed"));
    assert!(has(&both, alone));

    // Cut by a ritual, or over by itself; the discount stays for who was in one.
    for (how, karma) in [(InPlay::Bought, 1), (InPlay::Given, 0)] {
        let mut left = c.clone();
        let spent = left.karma_budget(&rules).0;
        left.change_in_play(&rules, how, leave);
        assert_eq!(left.karma_budget(&rules).0 - spent, karma);
        assert!(left.had_magical_group() && left.magical_groups().is_empty());
        // Back again is another bond.
        let again = |c: &mut Character| join_group(c, group("Preservers"));
        assert_eq!(edited(&rules, &mut left, again), -5);
    }

    // At creation it costs the same, and the first month's dues.
    let mut new = started(&rules);
    new.career = None;
    let spent = |c: &Character| (c.karma_budget(&rules).0, c.nuyen_spent(&rules));
    let (karma, nuyen) = spent(&new);
    join_group(&mut new, group("ASPS"));
    assert_eq!(spent(&new), (karma + 5, nuyen + 9));
}

#[test]
fn penalties_last_until_a_stricture_is_atoned_for() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    c.magic.as_mut().unwrap().kind = "magic-type/adept".into();
    let group = MagicalGroup {
        name: "Lodge".into(),
        strictures: [(Stricture::Deed, false), (Stricture::Secrecy, false)].into(),
        penalties: [Penalty::CrippleBody, Penalty::MagicLoss].into(),
        ..MagicalGroup::default()
    };
    edited(&rules, &mut c, |c| join_group(c, group));
    let values = |c: &Character| {
        let now = [Attribute::Body, Attribute::Magic].map(|a| c.attribute(&rules, a));
        (now, c.power_points(&rules).1, c.foci(&rules).safe_force)
    };
    let whole = values(&c);
    let ([body, magic], points, _) = whole;
    let before = c.clone();
    for broken in 1..=2 {
        let mark = |g: &mut MagicalGroup| {
            for stricture in g.strictures.values_mut().take(broken.into()) {
                *stricture = true;
            }
        };
        assert_eq!(edited(&rules, &mut c, |c| set_group(c, 0, mark)), 0);
        let lost = [body.saturating_sub(broken), magic - broken];
        let left = (lost, points - f64::from(broken), (magic - broken).into());
        assert_eq!(values(&c), left);
    }
    // What was bought and the log stay.
    assert_eq!(c.attributes, before.attributes);
    assert_eq!(c.career, before.career);

    // A power that rests until then is no error.
    let magic = c.magic.as_mut().unwrap();
    magic.powers = vec![PowerPick {
        id: "adept-power/improved-reflexes".into(),
        level: Some(3),
        ..PowerPick::default()
    }];
    let spent = |problems: Vec<Problem>| problems.iter().any(|p| p.text.contains("spent"));
    let problems = c.creation_report(&rules);
    assert!(spent(problems.warnings) && !spent(problems.errors));

    let atone = |g: &mut MagicalGroup| g.strictures.values_mut().for_each(|broken| *broken = false);
    set_group(&mut c, 0, atone);
    assert_eq!(values(&c), whole);

    // At most one penalty for each stricture.
    set_group(&mut c, 0, |g| {
        g.strictures.pop_last();
    });
    let errors = c.creation_report(&rules).errors.into_iter();
    assert!(errors.map(|p| p.text).any(|t| t.contains("2 penalties")));
}

#[test]
fn unatoned_losses_stay_when_a_group_is_left() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let [body, magic] = [Attribute::Body, Attribute::Magic];
    let raise = |c: &mut Character, attribute, rating| {
        edited(&rules, c, |c| {
            rate_attribute(&rules, c, attribute, 1, rating)
        })
    };
    // Broken twice over, so each penalty takes two points.
    let lodge = || MagicalGroup {
        name: "Lodge".into(),
        strictures: [(Stricture::Deed, true), (Stricture::Secrecy, true)].into(),
        penalties: [Penalty::CrippleBody, Penalty::MagicLoss].into(),
        ..MagicalGroup::default()
    };
    let ratings = |c: &Character| [body, magic].map(|a| c.natural(&rules, a));
    let texts = |c: &Character| -> Vec<String> {
        let errors = c.creation_report(&rules).errors.into_iter();
        errors.map(|p| p.text).collect()
    };
    let leave = |c: &mut Character| leave_group(c, 0);

    assert_eq!(raise(&mut c, body, 5), -(4 + 5) * 5);
    let grade = |c: &mut Character, id| edited(&rules, c, |c| initiate(c, initiation(id)));
    grade(&mut c, "centering");
    edited(&rules, &mut c, |c| join_group(c, lodge()));
    let (errors, checks) = (texts(&c), c.check(&rules));

    // A joining taken back leaves nothing.
    let mut back = c.clone();
    edited(&rules, &mut back, leave);
    assert_eq!(ratings(&back), [5, 4]);

    let most = c.attribute_max(&rules, magic);
    for (how, karma) in [(InPlay::Bought, 1), (InPlay::Given, 0)] {
        let mut left = c.clone();
        let spent = left.karma_budget(&rules).0;
        left.change_in_play(&rules, how, leave);
        assert_eq!(left.karma_budget(&rules).0 - spent, karma);
        assert_eq!(ratings(&left), [3, 2]);
        assert_eq!(left.attribute(&rules, body), 3);
        assert_eq!(left.attribute_max(&rules, magic), most);
        assert_eq!(
            (texts(&left), left.check(&rules)),
            (errors.clone(), checks.clone())
        );
        let text = Character::from_toml(&left.to_toml().unwrap()).unwrap();
        assert_eq!(text, left);

        // Karma raises them again, at the price of the rating.
        assert_eq!(raise(&mut left, magic, 3), -15);
        assert_eq!(raise(&mut left, body, 4), -20);
        assert_eq!(ratings(&left), [4, 3]);
        assert_eq!(raise(&mut left, body, 3), 20);
        assert_eq!(ratings(&left), [3, 3]);
    }

    // A step from before the loss that is taken back leaves the later one as the lower step.
    let mut once = c.clone();
    set_group(&mut once, 0, |g| {
        g.strictures.insert(Stricture::Deed, false);
    });
    once.change_in_play(&rules, InPlay::Given, leave);
    assert_eq!(ratings(&once), [4, 3]);
    assert_eq!(raise(&mut once, body, 3), 25);
    assert_eq!(ratings(&once), [3, 3]);

    // Magic takes the newest grade along when it falls below it.
    let mut weak = c.clone();
    weak.change_in_play(&rules, InPlay::Given, leave);
    grade(&mut weak, "masking");
    for left in [[1, 0], [0, 0]] {
        edited(&rules, &mut weak, |c| join_group(c, lodge()));
        weak.change_in_play(&rules, InPlay::Given, leave);
        assert_eq!((ratings(&weak), weak.initiate_grade()), (left, 0));
    }
    assert_eq!(attribute_range(&rules, &weak, body, 1), 0..=6);

    // A mystic adept's bought Power Points go too, and later ones are whole.
    let (mut rules, _) = rules_and_human();
    rules.creation.power_point_in_play = 5;
    let mut mystic = started(&rules);
    mystic.career = None;
    let own = mystic.magic.as_mut().unwrap();
    (own.kind, own.power_points) = ("magic-type/mystic-adept".into(), Some(1));
    begin(&mut mystic);
    edited(&rules, &mut mystic, |c| join_group(c, lodge()));
    let points = |c: &Character| c.power_points(&rules).1;
    mystic.change_in_play(&rules, InPlay::Given, leave);
    assert_eq!((mystic.natural(&rules, magic), points(&mystic)), (2, 0.0));
    assert_eq!(mystic.bought_points_range(&rules), 1..=3);
    let one_more = |c: &mut Character| c.magic.as_mut().unwrap().power_points = Some(2);
    assert_eq!(edited(&rules, &mut mystic, one_more), -5);
    assert_eq!(points(&mystic), 1.0);
}

#[test]
fn reputation_is_earned_awarded_and_given_up() {
    let (rules, _) = rules_and_human();
    let mut c = started(&rules);
    let scores = |c: &Character| {
        let all = [
            c.street_cred(),
            c.notoriety(&rules),
            c.public_awareness(&rules),
        ];
        all.map(|value| value.total())
    };
    assert_eq!(scores(&c), [50, 0, 0]);
    add_reward(&mut c, reward(String::new(), 9, 0));
    assert_eq!(scores(&c), [50, 0, 0]);
    assert!(!c.can_clear_name(&rules));

    // A good start doesn't make up for what comes later.
    c.qualities = vec![QualityPick {
        id: "quality/lucky".into(),
        ..QualityPick::default()
    }];
    assert_eq!(scores(&c), [50, 0, 0]);
    let scandal = Entry {
        street_cred: 1,
        notoriety: 1,
        public_awareness: 2,
        ..Entry::default()
    };
    add_reward(&mut c, scandal);
    assert_eq!(scores(&c), [51, 1, 2]);
    clear_name(&rules, &mut c);
    assert_eq!(scores(&c), [49, 0, 2]);
    let log = c.career.as_ref().unwrap().log.len();
    clear_name(&rules, &mut c);
    assert_eq!(c.career.as_ref().unwrap().log.len(), log);

    // That of Bad Rep only goes with the quality.
    c.qualities[0].id = "quality/bad-rep".into();
    assert_eq!(scores(&c), [49, 3, 2]);
    assert!(!c.can_clear_name(&rules));
    // Lucky has made up for one of its 3, so the awarded one can go.
    c.qualities.push(QualityPick {
        id: "quality/lucky".into(),
        ..QualityPick::default()
    });
    add_reward(
        &mut c,
        Entry {
            notoriety: 1,
            ..Entry::default()
        },
    );
    assert_eq!(scores(&c), [49, 3, 2]);
    clear_name(&rules, &mut c);
    assert_eq!(scores(&c), [47, 2, 2]);
    assert!(!c.can_clear_name(&rules));
    // Agents and files can name any number.
    for (n, score) in [(i32::MAX, 255), (i32::MIN, 0)] {
        let mut c = c.clone();
        let all = Entry {
            street_cred: n,
            notoriety: n,
            public_awareness: n,
            ..Entry::default()
        };
        add_reward(&mut c, all.clone());
        add_reward(&mut c, all);
        assert_eq!(scores(&c), [score; 3]);
        let base = crate::names::base_text(&c.notoriety(&rules).base);
        assert!(base.contains(" 2147483647"), "{base}");
    }
    end_career(&mut c);
    assert_eq!(scores(&c), [0, 0, 0]);
}

#[test]
fn street_cred_raises_social_limits_where_known() {
    let (rules, _) = rules_and_human();
    let c = started(&rules);
    let limits = |skill: &str| -> Vec<_> {
        let pool = c.dice_pool(&rules, &skill.into(), None).unwrap();
        let limits = pool.bonuses.iter().filter(|b| b.kind == BonusKind::Limit);
        limits.map(|b| (b.when, b.by)).collect()
    };
    assert_eq!(
        limits("skill/etiquette"),
        [(Some("condition/known-by-name"), 50)]
    );
    assert_eq!(limits("skill/pistols"), []);
}
