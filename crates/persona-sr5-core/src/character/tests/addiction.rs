use super::*;

/// BRICK without its own qualities, with an addiction and more.
fn addict(severity: &str, to: &str, more: &str) -> Character {
    let pick = format!(
        "\n[[quality]]\nid = \"quality/addiction\"\nparts = {{ severity = \"{severity}\" }}\n{to}\n"
    );
    let mut c = Character::from_toml(&format!("{BRICK}{pick}{more}")).unwrap();
    c.qualities
        .retain(|q| q.id == QualityId::new("quality/addiction"));
    c
}

fn to(of: &str) -> String {
    match of.contains('/') {
        true => format!("detail = \"{of}\""),
        false => format!("detail = {{ custom = \"{of}\" }}"),
    }
}

fn withdrawal(n: i32) -> Vec<(String, i32)> {
    vec![("condition/in-withdrawal".to_owned(), n)]
}

#[test]
fn severe_addictions_show_in_social_tests() {
    let rules = rules();
    let social = |severity| {
        let c = addict(severity, &to("drug/jazz"), "");
        let etiquette = skill_dice(&c, &rules, "skill/etiquette").modifier();
        let tests = [Test::Composure, Test::JudgeIntentions, Test::Memory];
        (etiquette, tests.map(|t| c.test_pool(&rules, t).modifier()))
    };
    assert_eq!(social("mild"), (0, [0, 0, 0]));
    assert_eq!(social("severe"), (-2, [-2, -2, 0]));
    assert_eq!(social("burnout"), (-3, [-3, -3, 0]));
}

#[test]
fn withdrawal_hits_the_tests_of_its_kind() {
    let rules = rules();
    // On Etiquette, Sneaking, Memory and Toxin Resistance, which has an attribute of each kind.
    let hit = |of: &str| {
        let c = addict("moderate", &to(of), "");
        assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
        assert_eq!(situational_of(&c, &rules), vec![]);
        [
            skill_dice(&c, &rules, "skill/etiquette"),
            skill_dice(&c, &rules, "skill/sneaking"),
            c.test_pool(&rules, Test::Memory),
            c.test_pool(&rules, Test::ToxinResistance),
        ]
        .map(|pool| conditional(&pool))
    };
    let (yes, no) = (|| withdrawal(-4), Vec::new);
    assert_eq!(hit("drug/cram"), [yes(), no(), yes(), yes()]);
    assert_eq!(hit("drug/kamikaze"), [no(), yes(), no(), yes()]);
    assert_eq!(hit("drug/jazz"), [yes(), yes(), yes(), yes()]);
}

#[test]
fn the_kind_is_chosen_where_the_books_print_none() {
    let rules = rules();
    let kind = "dependency = \"physiological\"";
    let problems = |to: &str| addict("mild", to, "").check(&rules).texts();
    assert_eq!(problems(&to("addiction/alcohol")).len(), 1);
    assert_eq!(problems("").len(), 1);
    // The kind alone doesn't say what it is to.
    let unnamed = addict("mild", kind, "")
        .creation_report(&rules)
        .errors
        .texts();
    let missing = "quality `quality/addiction`: Addicted to missing";
    assert!(unnamed.iter().any(|e| e == missing), "{unnamed:?}");
    for of in ["addiction/alcohol", "cyber/skillwires", "Gambling"] {
        let to = format!("{}\n{kind}", to(of));
        assert_eq!(problems(&to), Vec::<String>::new(), "{of}");
        let c = addict("mild", &to, "");
        assert_eq!(c.habits(&rules)[0].kind, Some(Dependency::Physiological));
    }
    // Jazz has its own.
    assert_eq!(problems(&format!("{}\n{kind}", to("drug/jazz"))).len(), 1);
    // Another one is fine, the same twice isn't, however severe.
    let twice = |of: &str| {
        let mut c = addict("mild", &to("drug/cram"), "");
        let severe = addict("severe", &to(of), "").qualities.remove(0);
        c.qualities.push(severe);
        c.check(&rules).texts().len()
    };
    assert_eq!([twice("drug/jazz"), twice("drug/cram")], [0, 1]);
}

#[test]
fn addicts_test_against_their_withdrawal() {
    let rules = rules();
    let c = addict("burnout", &to("drug/jazz"), "[[gear]]\nid = \"drug/zen\"\n");
    let habits = c.habits(&rules);
    let values = |h: &Habit| (h.of.to_owned(), h.rating, h.threshold, h.weeks());
    let shown: Vec<_> = habits.iter().map(values).collect();
    assert_eq!(
        shown,
        [
            ("drug/jazz".to_owned(), Some(8), Some(3), Some(3)),
            ("drug/zen".to_owned(), Some(3), Some(1), Some(8)),
        ]
    );
    let attribute = |a| i32::from(c.attribute(&rules, a));
    let willpower = attribute(Attribute::Willpower);
    let dice = [Attribute::Logic, Attribute::Body].map(|a| attribute(a) + willpower);
    let total = |pools: Vec<(Dependency, DicePool)>| -> Vec<_> {
        pools.iter().map(|(_, pool)| pool.total()).collect()
    };
    assert_eq!(total(c.addiction_pools(&rules, &habits[0])), dice);
    let withdrawn = dice.map(|n| (n - 6).max(0));
    assert_eq!(total(c.withdrawal_pools(&rules, &habits[0])), withdrawn);
    // Zen is only psychological, and without an addiction to it nothing is taken off.
    assert_eq!(total(c.withdrawal_pools(&rules, &habits[1])), dice[..1]);
}

#[test]
fn resonance_helps_against_hot_sim_only() {
    let rules = rules();
    let mut c = addict("mild", &to("addiction/hot-sim"), "");
    c.magic = Some(Magic {
        kind: "magic-type/technomancer".into(),
        ..Default::default()
    });
    c.attributes.insert(Attribute::Resonance, 4);
    let dice = |of: &str| {
        let pools = c.addiction_pools(&rules, &c.habit(&rules, of));
        pools[0].1.total()
    };
    assert_eq!(dice("addiction/hot-sim"), dice("addiction/simsense") + 4);
}
