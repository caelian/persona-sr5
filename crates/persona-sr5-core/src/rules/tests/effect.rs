use super::*;

#[test]
fn adept_power_effects() {
    let skill = "{ dice = { pool = { skill = \"chosen\" }, by = 1 } }";
    let limit = "{ modify = { stat = { limit = \"chosen\" }, by = 1 } }";
    let cases = [
        (
            format!("choice = \"limit\"\neffects = [{skill}]"),
            "the `chosen` skill needs a `skill` choice",
        ),
        (
            format!("effects = [{limit}]"),
            "the `chosen` limit needs a `limit` choice",
        ),
        (
            "effects = [{ modify = { stat = { augmented = \"chosen\" }, by = 1 } }]".into(),
            "the `chosen` attribute needs an `attribute` choice",
        ),
        (
            "effects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]".into(),
            "a power cannot use the `chosen` group, Matrix action or spirit",
        ),
        (
            "effects = [{ modify = { stat = { spirit-services = \"chosen\" }, by = 1 } }]".into(),
            "a power cannot use the `chosen` group, Matrix action or spirit",
        ),
        (
            "effects = [{ grant = { quality = \"quality/ambidextrous\" } }]".into(),
            "a power cannot `grant` or `choose`",
        ),
        (
            "effects = [{ modify = { stat = \"armor\", by = [1, 2] } }]".into(),
            "a value per rating needs `ratings`",
        ),
    ];
    for (fields, message) in cases {
        assert_power_error(&format!("cost = 1\n{fields}"), message);
    }
}

#[test]
fn per_level_only_on_powers() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ modify = { stat = \"armor\", by = { per-level = 1 } } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "a value per level is for adept powers",
    );
}

#[test]
fn grant_unknown_quality() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ grant = { quality = \"nope\" } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`nope` not found in qualities",
    );
}

#[test]
fn requires_unknown_metatype() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "requires = { not = { metatype = \"nope\" } }\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn requires_unknown_quality() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "requires = { any = [{ quality = \"nope\" }] }\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`nope` not found in qualities",
    );
}

#[test]
fn chosen_outside_choose() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    let effects = "effects = [{ modify = { stat = { attribute-max = \"chosen\" }, by = 1 } }]\n";
    append(&mut files, "qualities.toml", effects);
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`chosen` outside `choose`",
    );
}

#[test]
fn per_rating_amounts() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "quality/will-to-live").effects[0],
        Effect::Modify { stat: Stat::Overflow, by: Amount::PerRating(by) } if by == &[1, 2, 3]
    ));
    let none = BTreeMap::new();
    assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(Some(2), &none), 2);
    assert_eq!(Amount::PerRating(vec![1, 2, 3]).at(None, &none), 1);

    let by = "effects = [{ modify = { stat = \"reach\", by = [1, 2] } }]\n";
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", by);
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "a value per rating needs `ratings`",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", "ratings = [1, 2, 3]\n");
    append(&mut files, "qualities.toml", by);
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "2 values for 3 ratings",
    );
}

#[test]
fn chosen_skill_only_on_qualities() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(chooses_skill(
        &find(&rules.qualities, "quality/aptitude").effects
    ));
    assert!(chooses_skill(
        &find(&rules.qualities, "quality/loss-of-confidence").effects
    ));
    assert!(!chooses_skill(
        &find(&rules.qualities, "quality/catlike").effects
    ));

    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ dice = { pool = { skill = \"chosen\" }, by = 1 } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("metatype/human"),
        "a metatype cannot use the `chosen` skill",
    );

    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ modify = { stat = { skill-max = \"juggling\" }, by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`juggling` not found in skills",
    );

    assert!(chooses_group(
        &find(&rules.qualities, "quality/incompetent").effects
    ));
    assert!(!chooses_group(
        &find(&rules.qualities, "quality/aptitude").effects
    ));
    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ unaware = { group = \"chosen\" } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("metatype/human"),
        "a metatype cannot use the `chosen` group",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ forbid-skills = { group = \"juggling\" } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`juggling` not found in skill-groups",
    );

    assert!(chooses_matrix_action(
        &find(&rules.qualities, "quality/codeslinger").effects
    ));
    assert!(chooses_spirit(
        &find(&rules.qualities, "quality/spirit-bane").effects
    ));
    let mut files = data();
    let metatypes = files.get_mut("metatypes.toml").unwrap();
    *metatypes = metatypes.replacen(
        "sprint-per-hit = 2\n",
        "sprint-per-hit = 2\neffects = [{ dice = { pool = { matrix-action = \"chosen\" }, by = 1 } }]\n",
        1,
    );
    assert_error(
        files,
        "metatypes.toml",
        Some("metatype/human"),
        "a metatype cannot use the `chosen` Matrix action",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ dice = { pool = { matrix-action = \"juggling\" }, by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`juggling` not found in matrix-actions",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ opposed = { pool = { spirit = { skill = \"skill/banishing\", type = \"watcher\" } }, by = 2 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`watcher` not found in spirits",
    );
    for (spirit, message) in [
        ("except = [\"ghoul\"]", "`ghoul` not found in spirits"),
        (
            "type = \"spirit/man\", except = [\"spirit/air\"]",
            "a spirit pool needs exactly one of `type` or `except`",
        ),
        (
            "except = []",
            "a spirit pool needs exactly one of `type` or `except`",
        ),
    ] {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(
            &mut files,
            "qualities.toml",
            &format!(
                "effects = [{{ dice = {{ pool = {{ spirit = {{ skill = \"skill/summoning\", {spirit} }} }}, by = 2 }} }}]\n"
            ),
        );
        assert_error(files, "qualities.toml", Some("quality/x"), message);
    }
}

#[test]
fn per_part_amounts() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    let Effect::Dice { by, .. } = &find(&rules.qualities, "quality/allergy").effects[0] else {
        panic!("not a dice effect");
    };
    let parts = |severity: &str| BTreeMap::from([("severity".to_owned(), severity.to_owned())]);
    assert_eq!(by.at(None, &parts("moderate")), -4);
    assert_eq!(by.at(None, &parts("severe")), 0);
    assert_eq!(by.at(None, &BTreeMap::new()), 0);

    let quality = concat!(
        "karma-parts.size = [{ id = \"small\", karma = 1 }, { id = \"big\", karma = 2 }]\n",
        "karma-parts.colour = [{ id = \"tradition/red\", karma = 1 }]\n",
    );
    for (by, message) in [
        (
            "{ size = { huge = 1 } }",
            "karma part `size` has no option `huge`",
        ),
        ("{ weight = { big = 1 } }", "`weight` is not a karma part"),
        (
            "{ size = { big = 1 }, colour = { red = 1 } }",
            "a value per option names exactly one karma part",
        ),
    ] {
        let mut files = data();
        append(&mut files, "qualities.toml", QUALITY);
        append(&mut files, "qualities.toml", quality);
        let effect = format!("effects = [{{ modify = {{ stat = \"reach\", by = {by} }} }}]\n");
        append(&mut files, "qualities.toml", &effect);
        assert_error(files, "qualities.toml", Some("quality/x"), message);
    }
}

#[test]
fn threshold_and_glitch_effects() {
    let rules = Rules::from_files(data()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "quality/juryrigger").effects[1],
        Effect::Threshold { pool: PoolTarget::Category(SkillCategory::Technical), by: Amount::Flat(-1), when: Some(w) }
            if w == "condition/juryrigging"
    ));
    assert!(matches!(
        &find(&rules.qualities, "quality/social-stress").effects[0],
        Effect::Glitch { pool: Some(PoolTarget::Skill(SkillRef::Id(s))), by: Amount::Flat(-1), when: None }
            if **s == *"skill/leadership"
    ));

    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    let effect =
        "effects = [{ glitch = { pool = { skill = \"nope\" }, by = 1, when = \"nah\" } }]\n";
    append(&mut files, "qualities.toml", effect);
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("quality/x"),
        "`nope` not found in skills",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`nah` not found in conditions",
    );
}

#[test]
fn dice_effects() {
    let dice = concat!(
        "effects = [\n",
        "    { dice = { pool = { skill = \"skill/sneaking\" }, by = 2, when = \"condition/in-rain\" } },\n",
        "    { dice = { pool = { attribute = \"agility\" }, by = 1 } },\n",
        "    { dice = { pool = { test = \"judge-intentions\" }, by = 1 } },\n",
        "    { dice = { when = \"condition/in-rain\", by = 1 } },\n",
        "]\n",
    );
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", dice);
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("quality/x"),
        "`condition/in-rain` not found in conditions",
    );

    append(
        &mut files,
        "conditions.toml",
        "[[condition]]\nid = \"condition/in-rain\"\n",
    );
    let text =
        "[\"condition/in-rain\"]\nname = \"In rain\"\nsource = { book = \"book/sr5\", page = 1 }\n";
    append(&mut files, "lang/en/conditions.toml", text);
    let x = "[\"quality/x\"]\nname = \"X\"\nsource = { book = \"book/sr5\", page = 1 }\n";
    append(&mut files, "lang/en/qualities.toml", x);
    let rules = Rules::from_files(files.clone()).unwrap_or_else(|e| panic!("{e:#?}"));
    assert!(matches!(
        &find(&rules.qualities, "quality/x").effects[0],
        Effect::Dice { pool: Some(PoolTarget::Skill(SkillRef::Id(s))), by: Amount::Flat(2), when: Some(w) }
            if **s == *"skill/sneaking" && w == "condition/in-rain"
    ));
    assert!(matches!(
        &find(&rules.qualities, "quality/x").effects[1],
        Effect::Dice {
            pool: Some(PoolTarget::Attribute(Attribute::Agility)),
            by: Amount::Flat(1),
            when: None
        }
    ));
    assert!(matches!(
        &find(&rules.qualities, "quality/x").effects[2],
        Effect::Dice {
            pool: Some(PoolTarget::Test(Test::JudgeIntentions)),
            ..
        }
    ));

    append(
        &mut files,
        "qualities.toml",
        "\n[[quality]]\nid = \"y\"\nkind = \"positive\"\neffects = [{ dice = { pool = { skill = \"nope\" }, by = 1 } }]\n",
    );
    assert_error(
        files.clone(),
        "qualities.toml",
        Some("y"),
        "`nope` not found in skills",
    );

    append(
        &mut files,
        "qualities.toml",
        "\n[[quality]]\nid = \"z\"\nkind = \"positive\"\neffects = [{ dice = { by = 1 } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("z"),
        "`dice` needs a `pool` or a `when`",
    );
}

#[test]
fn empty_choose() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "effects = [{ choose = { attribute = [], then = [] } }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`choose` lists no attributes",
    );
}
