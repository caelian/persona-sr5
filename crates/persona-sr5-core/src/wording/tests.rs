use super::*;
use crate::character::*;
use crate::edit::*;
use crate::language::Language;

#[test]
fn knows_the_lines_that_only_repeat_a_loss() {
    let (rules, mut c) = rules_and_human();
    c.creation = new_character(&rules, None).unwrap().creation;
    set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));
    let magic = c.magic.as_mut().unwrap();
    magic.tradition = Some("tradition/hermetic".into());
    for list in [&mut magic.spells, &mut magic.preparations] {
        list.push(Formula {
            id: "spell/fireball".into(),
            ..Default::default()
        });
    }
    c.attributes.insert(Attribute::Magic, 6);
    let mut after = c.clone();
    set_magic_type(&rules, &mut after, None);
    set_method(&rules, &mut after, CreationMethod::PointBuy);
    let [lost, lines] = losses_and_changes(&rules, &c, &after);
    assert_eq!(lost.len(), 5, "{lost:?}");
    assert_eq!(
        lines,
        [
            "Creation method Priority → Point-buy",
            "Magic or Resonance Magician → none"
        ]
    );

    // In any language.
    let german = Language::German.during(|| losses_and_changes(&rules, &c, &after));
    assert_eq!(german[1].len(), lines.len(), "{german:?}");
}

#[test]
fn a_loss_covers_only_what_is_gone_itself() {
    let (rules, mut c) = rules_and_human();
    let told = |before: &Character, set: &dyn Fn(&mut Character)| {
        let mut after = before.clone();
        set(&mut after);
        losses_and_changes(&rules, before, &after)
    };
    let glasses = "id = \"vision/glasses\"\nwith = [{ id = \"vision/image-link\" }]";
    let contacts = glasses.replace("glasses", "contacts");
    c.gear = [glasses, &contacts]
        .map(|g| toml::from_str(g).unwrap())
        .into();
    let part = |c: &mut Character| drop(c.gear[0].with.pop());
    let [lost, lines] = told(&c, &part);
    assert_eq!((lost.len(), lines.len()), (0, 1), "{lines:?}");
    // The item goes with its part.
    let [lost, lines] = told(&c, &|c| drop(c.gear.remove(0)));
    assert_eq!(
        (lost, lines),
        (
            vec!["Image link".into()],
            vec!["Removed gear Glasses".into()]
        )
    );

    c.skills = vec![SkillPick {
        id: "skill/con".into(),
        rating: 4,
        points: 4,
        ..Default::default()
    }];
    c.knowledge = vec![KnowledgePick {
        name: Picked::custom("Law"),
        points: 4,
        ..Default::default()
    }];
    let points = |left| {
        move |c: &mut Character| {
            c.skills[0].points = left;
            c.knowledge[0].points = 0;
        }
    };
    let law = "\"Law\": Points 4 → 0".to_owned();
    assert_eq!(
        told(&c, &points(0)),
        [vec!["Skill points".to_owned()], vec![law.clone()]]
    );
    let fewer = vec![law, "Con: Points 4 → 2".to_owned()];
    assert_eq!(
        told(&c, &points(2)),
        [vec!["Skill points".to_owned()], fewer]
    );
}

#[test]
fn what_is_picked_is_told_by_name() {
    let (rules, before) = rules_and_human();
    let mut after = before.clone();
    let own = "name = { custom = \"Bars\" }\nkind = \"street\"\nrating = 1";
    let law = "name = \"knowledge-skill/law\"\nkind = \"academic\"\nrating = 2\nspecializations = [\"criminal\"]";
    after.knowledge = [own, law].map(|k| toml::from_str(k).unwrap()).into();
    let told = changes_in_words(&rules, &before, &after);
    assert!(
        told[0].starts_with("Added knowledge skill \"Bars\" ("),
        "{told:?}"
    );
    assert!(
        told[1].starts_with("Added knowledge skill Law ("),
        "{told:?}"
    );
    assert!(told[1].contains("Criminal"), "{told:?}");
    let before = after.clone();
    after.knowledge[0].name = Picked::custom("Pubs");
    let told = changes_in_words(&rules, &before, &after);
    assert_eq!(told, ["\"Bars\": Name \"Bars\" → \"Pubs\""]);

    let breaker = |spirit: &str| {
        let pick = format!("id = \"quality/chain-breaker\"\nchoices = [\"{spirit}\"]");
        vec![toml::from_str(&pick).unwrap()]
    };
    let [mut before, mut after] = [before.clone(), before];
    before.qualities = breaker("spirit/plant");
    after.qualities = breaker("spirit/task");
    let told = changes_in_words(&rules, &before, &after);
    let lines = ["Removed choice Plant Spirits", "Added choice Task Spirits"];
    assert_eq!(told, lines.map(|line| format!("Chain Breaker: {line}")));
}

#[test]
fn strictures_are_kept_or_broken() {
    let (rules, mut before) = rules_and_human();
    before.magic = Some(Magic::default());
    let mut after = before.clone();
    let group = MagicalGroup {
        name: "Lodge".into(),
        strictures: [(Stricture::Dues, false), (Stricture::Secrecy, true)].into(),
        ..Default::default()
    };
    after.magic.as_mut().unwrap().groups.push(group);
    let [_, lines] = losses_and_changes(&rules, &before, &after);
    assert_eq!(lines, ["Added group \"Lodge\" (dues kept, secrecy broken)"]);
    let before = after.clone();
    let strictures = &mut after.magic.as_mut().unwrap().groups[0].strictures;
    strictures.insert(Stricture::Deed, false);
    let [_, lines] = losses_and_changes(&rules, &before, &after);
    assert_eq!(lines, ["\"Lodge\": Strictures: Deed none → kept"]);
    let before = after.clone();
    let penalties = &mut after.magic.as_mut().unwrap().groups[0].penalties;
    penalties.extend([Penalty::CrippleBody, Penalty::MagicLoss]);
    let [_, lines] = losses_and_changes(&rules, &before, &after);
    let added = ["Cripple body", "Magic loss"];
    assert_eq!(
        lines,
        added.map(|p| format!("\"Lodge\": Added penalty {p}"))
    );
}

#[test]
fn a_skill_that_joins_its_group_is_not_removed() {
    let (rules, mut c) = rules_and_human();
    let group = "skill-group/athletics";
    let mut told = |edit: &dyn Fn(&mut Character)| {
        let before = c.clone();
        edit(&mut c);
        assert!(losses(&rules, &before, &c).is_empty());
        let mut lines = changes_in_words(&rules, &before, &c);
        lines.sort();
        lines
    };
    let skill = |id: &'static str, rating| {
        let rules = &rules;
        move |c: &mut Character| edit_skill(rules, c, &id.into(), None, 0, |p| p.rating = rating)
    };
    let raise = |rating| {
        let rules = &rules;
        move |c: &mut Character| rate_group(rules, c, group, rating)
    };
    assert_eq!(told(&raise(3)), ["Skill groups: Athletics 0 → 3"]);
    let lines = told(&skill("skill/swimming", 2));
    assert_eq!(
        lines,
        ["Skill groups: Athletics 3 → 2", "Swimming: Rating 3 → 2"]
    );
    let lines = told(&skill("skill/swimming", 3));
    assert_eq!(
        lines,
        ["Skill groups: Athletics 2 → 3", "Swimming: Rating 2 → 3"]
    );
    assert_eq!(told(&skill("skill/running", 4)), ["Running: Rating 3 → 4"]);
    let lines = told(&raise(4));
    let expected = [
        "Gymnastics: Rating 3 → 4",
        "Skill groups: Athletics 3 → 4",
        "Swimming: Rating 3 → 4",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn tells_every_change_by_name() {
    let (rules, mut c) = rules_and_human();
    let told = |c: &mut Character, edit: &dyn Fn(&mut Character)| {
        let before = c.clone();
        edit(c);
        changes_in_words(&rules, &before, c)
    };
    assert!(told(&mut c, &|_| ()).is_empty());

    // An attribute that isn't stored is at its start.
    let body = |c: &mut Character| c.attributes.extend([(Attribute::Body, 3)]);
    assert_eq!(told(&mut c, &body), ["Body 1 → 3"]);
    let adept = |c: &mut Character| set_magic_type(&rules, c, Some(ADEPT.into()));
    let lines = told(&mut c, &adept);
    assert!(lines.contains(&"Magic or Resonance none → Adept".into()));

    let power = |skill: &str, level| PowerPick {
        id: "adept-power/improved-ability".into(),
        level: Some(level),
        skill: Some(skill.into()),
        ..Default::default()
    };
    let powers = |c: &mut Character, picks: &[PowerPick]| {
        c.magic.as_mut().unwrap().powers = picks.to_vec();
    };
    let [pistols, sneaking] = [power("skill/pistols", 1), power("skill/sneaking", 2)];
    assert_eq!(
        told(&mut c, &|c| powers(c, &[pistols.clone(), sneaking.clone()])),
        [
            "Added power Improved Ability (Pistols) (level 1)",
            "Added power Improved Ability (Sneaking) (level 2)",
        ]
    );
    // Not a change of the first into the second.
    assert_eq!(
        told(&mut c, &|c| powers(c, std::slice::from_ref(&sneaking))),
        ["Removed power Improved Ability (Pistols)"]
    );
    assert_eq!(
        told(&mut c, &|c| powers(c, &[power("skill/sneaking", 3)])),
        ["Improved Ability (Sneaking): Level 2 → 3"]
    );

    let contact = |name: &str| Contact {
        name: name.into(),
        connection: 1,
        loyalty: 2,
        role: None,
        ..Contact::default()
    };
    assert_eq!(
        told(&mut c, &|c| c.contacts = vec![contact("Bo"), contact("Al")]),
        [
            "Added contact \"Bo\" (connection 1, loyalty 2)",
            "Added contact \"Al\" (connection 1, loyalty 2)",
        ]
    );
    assert_eq!(
        told(&mut c, &|c| c.contacts[0].name = "Bob".into()),
        ["\"Bo\": Name \"Bo\" → \"Bob\""]
    );
    assert_eq!(
        told(&mut c, &|c| c.contacts.reverse()),
        ["Contact: new order"]
    );
    let notes = |c: &mut Character| c.contacts[0].notes = "Long".into();
    assert_eq!(told(&mut c, &notes), ["\"Al\": Notes: changed"]);
    assert_eq!(
        told(&mut c, &|c| c.contacts[0].notes.clear()),
        ["\"Al\": Notes: changed"]
    );
    assert_eq!(
        told(&mut c, &|c| {
            set_look(c, Appearance::Hair, "green".into());
            c.background = "Long".into();
            c.portrait = Some(plain_portrait(0));
        }),
        [
            "Background: changed",
            "Looks: Hair none → \"green\"",
            "Portrait: changed",
        ]
    );
    let role = |role: Picked| move |c: &mut Character| c.contacts[0].role = Some(role.clone());
    assert_eq!(
        told(&mut c, &role(Picked::listed("contact-role/fixer"))),
        ["\"Al\": Role none → Fixer"]
    );
    assert_eq!(
        told(&mut c, &role(Picked::custom("Priest"))),
        ["\"Al (Fixer)\": Role Fixer → \"Priest\""]
    );
    assert_eq!(
        told(&mut c, &|c| {
            c.contacts[0].name.clear();
            c.contacts[0].role = Some(Picked::listed("contact-role/fixer"));
            c.contacts[0].loyalty = 3;
            c.contacts.remove(1);
        }),
        [
            "Removed contact \"Al (Priest)\"",
            "Removed contact \"Bob\"",
            "Added contact \"Fixer\" (connection 1, loyalty 3)",
        ]
    );
    assert_eq!(
        told(&mut c, &|c| {
            c.contacts[0].loyalty = 4;
            c.contacts.push(contact("Bo"));
        }),
        [
            "\"Fixer\": Loyalty 3 → 4",
            "Added contact \"Bo\" (connection 1, loyalty 2)",
        ]
    );

    let techno = Some("magic-type/technomancer".into());
    set_magic_type(&rules, &mut c, techno);
    let sprites = |c: &mut Character, tasks| {
        c.magic.as_mut().unwrap().sprites = vec![SpritePick {
            id: "sprite/data".into(),
            tasks,
        }]
    };
    assert_eq!(
        told(&mut c, &|c| sprites(c, 1)),
        ["Added sprite Data Sprite (tasks 1)"]
    );
    assert_eq!(
        told(&mut c, &|c| sprites(c, 3)),
        ["Data Sprite: Tasks 1 → 3"]
    );
    set_magic_type(&rules, &mut c, Some("magic-type/magician".into()));

    // The Essence it costs shows too.
    let eyes = "id = \"cyber/cybereyes\"\nrating = 2\nstowed = true";
    let eyes: GearPick = toml::from_str(eyes).unwrap();
    assert_eq!(
        told(&mut c, &|c| c.gear.push(eyes.clone())),
        ["Magic 1 → 0", "Added gear Cybereyes (rating 2, stowed)"]
    );

    let arm: GearPick = toml::from_str("id = \"cyber/obvious-hand\"\nside = \"left\"").unwrap();
    assert_eq!(
        told(&mut c, &|c| c.gear.push(arm.clone())),
        ["Added gear Hand, obvious (left)"]
    );
    assert_eq!(
        told(&mut c, &|c| c.gear[1].agility = Some(5)),
        ["Hand, obvious (left): Agility 3 → 5"]
    );

    let home: LifestylePick = toml::from_str(
        "id = \"lifestyle/low\"\nname = \"Attic\"\noptions = [\"lifestyle-option/cramped\"]",
    )
    .unwrap();
    assert_eq!(
        told(&mut c, &|c| c.lifestyles.push(home.clone())),
        ["Added lifestyle Low (Attic) (option Cramped)"]
    );
    assert_eq!(
        told(&mut c, &|c| c.lifestyles[0].months = 3),
        ["Low (Attic): Months 1 → 3"]
    );

    assert_eq!(
        told(&mut c, &|c| set_raised(
            &mut c.lifestyles[0],
            crate::rules::LifestyleCategory::Security,
            1
        )),
        ["Low (Attic): Raised: Security 0 → 1"]
    );
    let bar: EntertainmentPick =
        toml::from_str("id = \"entertainment/local-bar-patron\"\ndetail = \"Dante's\"").unwrap();
    assert_eq!(
        told(&mut c, &|c| c.lifestyles[0]
            .entertainments
            .push(bar.clone())),
        ["Low (Attic): Added entertainment Local Bar Patron (Dante's)"]
    );

    assert_eq!(
        told(&mut c, &|c| set_method(&rules, c, CreationMethod::SumToTen))[0],
        "Creation method Point-buy → Sum to Ten"
    );
    assert_eq!(
        told(&mut c, &|c| c.rules.allow_book("book/rf", true)),
        ["Run Faster: allowed"]
    );
}

#[test]
fn tells_changes_in_german() {
    let (rules, mut c) = rules_and_human();
    let mut told = |edit: &dyn Fn(&mut Character)| {
        let before = c.clone();
        edit(&mut c);
        Language::German.during(|| changes_in_words(&rules, &before, &c))
    };
    let body = |c: &mut Character| c.attributes.extend([(Attribute::Body, 3)]);
    assert_eq!(told(&body), ["Konstitution 1 → 3"]);
    let contact = |c: &mut Character| {
        c.contacts.push(Contact {
            name: "Bo".into(),
            connection: 1,
            loyalty: 2,
            role: None,
            ..Contact::default()
        })
    };
    assert_eq!(
        told(&contact),
        ["Hinzugefügt: Connection \"Bo\" (Einfluss 1, Loyalität 2)"]
    );
    let arm = "id = \"cyber/obvious-hand\"\nside = \"left\"\nstowed = true";
    let arm: GearPick = toml::from_str(arm).unwrap();
    let hand = Language::German.during(|| display_name(&rules, Category::Gear, &arm.id));
    assert_eq!(
        told(&|c| c.gear.push(arm.clone())),
        [format!("Hinzugefügt: Ausrüstung {hand} (links) (abgelegt)")]
    );
    assert_eq!(
        told(&|c| c.gear[0].stowed = false),
        [format!("{hand} (links): Abgelegt ja → nein")]
    );
}
