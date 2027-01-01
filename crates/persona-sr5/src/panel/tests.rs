use super::*;
use persona_sr5_core::character::{EntertainmentPick, LifestylePick};

const ALL: [Tab; 13] = [
    Tab::Overview,
    Tab::Creation,
    Tab::Attributes,
    Tab::Skills,
    Tab::Qualities,
    Tab::Contacts,
    Tab::Gear,
    Tab::Matrix,
    Tab::Lifestyle,
    Tab::Magic,
    Tab::Resonance,
    Tab::Drake,
    Tab::Rules,
];

/// The tabs of the problems the character has after `edit`.
#[track_caller]
fn assert_tab(edit: impl FnOnce(&mut Character), message: &str, tab: Tab) -> Area {
    let (rules, mut c) = rules_and_human();
    edit(&mut c);
    let problems = problems(&rules, &c, &ALL);
    let found = problems.iter().find(|p| p.text.contains(message));
    assert_eq!(found.map(|p| p.tab), Some(tab), "{message}: {problems:#?}");
    found.unwrap().area.clone()
}

fn type_of(c: &mut Character, kind: &str) {
    let (rules, _) = rules_and_human();
    natural(c);
    set_magic_type(&rules, c, Some(kind.into()));
}

/// The human minimums, so that only the creation report has something to say.
fn natural(c: &mut Character) {
    c.attributes = NATURAL.map(|a| (a, 1)).into();
    c.attributes.insert(Attribute::Edge, 2);
}

#[test]
fn problems_open_the_tab_they_are_on() {
    assert_tab(|_| (), "Body: missing", Tab::Attributes);
    let language = assert_tab(natural, "no native language", Tab::Skills);
    assert_eq!(language, Area::Knowledge);
    assert_tab(natural, "Karma:", Tab::Creation);
    let book = |c: &mut Character| c.rules.books.push("x".into());
    assert_tab(book, "unknown book", Tab::Rules);
    let option = |c: &mut Character| {
        c.rules.choices.insert("x".into(), "y".into());
    };
    assert_tab(option, "unknown option", Tab::Rules);
    let above = |c: &mut Character| {
        natural(c);
        c.attributes.insert(Attribute::Logic, 9);
    };
    assert_tab(above, "Logic: above", Tab::Attributes);
    let skill = |c: &mut Character| {
        natural(c);
        c.skills.push(SkillPick {
            id: "guns".into(),
            ..Default::default()
        });
    };
    assert_tab(skill, "unknown skill `guns`", Tab::Skills);
    let quality = |c: &mut Character| {
        natural(c);
        c.qualities.push(QualityPick {
            id: "lucky-socks".into(),
            ..Default::default()
        });
    };
    assert_tab(quality, "unknown quality", Tab::Qualities);
    let mentor = |c: &mut Character| {
        type_of(c, "magic-type/magician");
        c.qualities.push(QualityPick {
            id: MENTOR_SPIRIT.clone(),
            ..Default::default()
        });
    };
    assert_tab(mentor, "needs a mentor", Tab::Magic);
    let ways = |c: &mut Character| {
        type_of(c, ADEPT);
        c.rules.books.push("book/sg".into());
        let (rules, _) = rules_and_human();
        let ways = rules.qualities.iter().filter(|q| q.way.is_some()).take(2);
        c.qualities.extend(ways.map(|q| QualityPick {
            id: q.id.clone(),
            ..Default::default()
        }));
    };
    assert_tab(ways, "only one Way", Tab::Magic);
    assert_tab(
        |c| type_of(c, "magic-type/magician"),
        "needs a tradition",
        Tab::Magic,
    );
    let points = assert_tab(|c| type_of(c, ADEPT), "Power Points:", Tab::Magic);
    assert_eq!(points, Area::Powers);
    let priority = |c: &mut Character| {
        natural(c);
        c.creation = Creation::Priority {
            level: None,
            priorities: Priorities {
                metatype: Priority::D,
                attributes: Priority::A,
                magic: Priority::C,
                skills: Priority::B,
                resources: Priority::E,
            },
        };
    };
    assert_tab(priority, "attribute points: 0 spent", Tab::Attributes);
    assert_tab(priority, "skill group points: 0 spent", Tab::Skills);
    assert_tab(priority, "special attribute points", Tab::Attributes);
    let forms = |c: &mut Character| {
        priority(c);
        type_of(c, "magic-type/technomancer");
    };
    let gear = |c: &mut Character| {
        natural(c);
        c.gear_karma = 10;
    };
    assert_tab(gear, "nuyen unspent", Tab::Gear);
    assert_tab(natural, "lifestyle: none chosen", Tab::Lifestyle);
    let gym = |c: &mut Character| {
        natural(c);
        let mut home = LifestylePick::new("lifestyle/street".into());
        home.entertainments = vec![EntertainmentPick::new("entertainment/gym".into())];
        c.lifestyles = vec![home];
    };
    assert_tab(
        gym,
        "entertainment `entertainment/gym`: not in the allowed",
        Tab::Lifestyle,
    );
    let converted = |c: &mut Character| {
        natural(c);
        c.gear_karma = u8::MAX;
    };
    assert_tab(converted, "Karma converted", Tab::Gear);
    assert_tab(forms, "free complex forms chosen", Tab::Resonance);
    let sprites = |c: &mut Character| {
        type_of(c, "magic-type/technomancer");
        let sprite = SpritePick {
            id: "sprite/data".into(),
            tasks: 1,
        };
        c.magic.as_mut().unwrap().sprites = vec![sprite; 2];
    };
    assert_tab(sprites, "sprites: 2", Tab::Resonance);
}

#[test]
fn hidden_tabs_leave_problems_to_others() {
    let (rules, _) = rules_and_human();
    let quality = |id: &str| Area::Quality(id.into());
    let mentor = quality(&MENTOR_SPIRIT);
    for (area, shown, tab) in [
        (Area::Drake, &[Tab::Creation][..], Tab::Creation),
        (Area::Drake, &[Tab::Qualities], Tab::Qualities),
        (quality("quality/elemental-focus"), &ALL, Tab::Qualities),
        (quality("quality/drake"), &ALL, Tab::Creation),
        // Without a Magic tab only Qualities has the mentor.
        (mentor.clone(), &ALL, Tab::Magic),
        (mentor, &[Tab::Qualities], Tab::Qualities),
        (Area::FreeSkills, &[Tab::Resonance], Tab::Resonance),
        (Area::Creation, &[Tab::Career, Tab::Creation], Tab::Career),
    ] {
        assert_eq!(tab_of(&rules, &area, shown), tab, "{area:?}");
    }
}

#[test]
fn messages_show_names_for_ids() {
    let (rules, _) = rules_and_human();
    for (message, shown) in [
        (
            "magic type `magic-type/mystic-adept`: not available at priority E",
            "magic type Mystic Adept: not available at priority E",
        ),
        ("unknown metatype `dragon`", "unknown metatype \"dragon\""),
        ("knowledge `Law`: above 6", "knowledge \"Law\": above 6"),
        ("book `book/sg`: x", "book Street Grimoire: x"),
        (
            "gear `vision/contacts`: `vision/smartlink` is not at its rating",
            "gear Contacts: Smartlink is not at its rating",
        ),
        (
            "power `adept-power/improved-ability`: level 3, at most 2 for `skill/pistols` rated 4",
            "power Improved Ability (Skill): level 3, at most 2 for Pistols rated 4",
        ),
        (
            "the drake type has `drake-power/dual-natured` already",
            "the drake type has Dual Natured already",
        ),
        ("a lone ` stays", "a lone ` stays"),
    ] {
        assert_eq!(with_names(&rules, message), shown);
    }
}

#[test]
fn a_budget_says_what_is_left_or_over() {
    let shown = |left| left_of(left, "25".into(), |n| n.to_string());
    assert_eq!(shown(5), ("5".into(), "left of 25".into()));
    assert_eq!(shown(-3), ("3".into(), "over 25".into()));
}

#[test]
fn gauge_stays_on_its_scale() {
    for (spent, budget, ticks) in [
        (-5, 25, 0),
        (0, 25, 0),
        (8, 25, 8),
        (40, 25, 25),
        (3, 800, 1),
        (400, 800, 12),
    ] {
        assert_eq!(gauge_ticks(spent, budget), ticks, "{spent} of {budget}");
    }
}
