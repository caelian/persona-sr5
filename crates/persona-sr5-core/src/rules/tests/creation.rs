use super::*;

#[test]
fn point_buy_for_unknown_metatype() {
    let mut files = data();
    let text = files[POINT_BUY].replace(
        "\"metatype/troll\" = 90\n",
        "\"metatype/troll\" = 90\nnope = 10\n",
    );
    files.insert(POINT_BUY.into(), text);
    assert_error(
        files,
        POINT_BUY,
        Some("nope"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn point_buy_for_unknown_magic_type() {
    let mut files = data();
    append(&mut files, POINT_BUY, "nope = 10\n");
    assert_error(
        files,
        POINT_BUY,
        Some("nope"),
        "`nope` not found in magic-types",
    );
}

#[test]
fn magic_type_without_point_buy_karma() {
    let mut files = data();
    let text = files[POINT_BUY].replace("\"magic-type/adept\" = 20\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(
        files,
        POINT_BUY,
        Some("magic-type/adept"),
        "no `magic-type-karma`",
    );
}

#[test]
fn magic_type_with_other_attribute() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"resonance\"", "\"logic\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("magic-type/technomancer"),
        "not magic or resonance",
    );
}

#[test]
fn magic_type_with_unknown_aspect() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"skill-group/enchanting\"", "\"nope\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("magic-type/aspected-magician"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn metatype_without_point_buy_karma() {
    let mut files = data();
    let text = files[POINT_BUY].replace("\"metatype/troll\" = 90\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(
        files,
        POINT_BUY,
        Some("metatype/troll"),
        "no `metatype-karma`",
    );
}

#[test]
fn priority_missing_letter() {
    let mut files = data();
    let text = files[PRIORITY].split("[E]").next().unwrap().to_owned();
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, None, "no `E`");
}

#[test]
fn priority_missing_resources() {
    let mut files = data();
    let text = files[PRIORITY].replace("street = 6000, ", "");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, None, "no Street resources at `E`");
}

#[test]
fn priority_for_unknown_metatype() {
    let mut files = data();
    let text = files[PRIORITY].replace(
        "{ \"metatype/human\" = 1 }",
        "{ \"metatype/human\" = 1, nope = 0 }",
    );
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("nope"),
        "`nope` not found in metatypes",
    );
}

#[test]
fn metatype_at_no_priority() {
    let mut files = data();
    let text = files[PRIORITY].replace(", \"metatype/troll\" = 5 }", " }");
    let text = text.replace(", \"metatype/troll\" = 0 }", " }");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("metatype/troll"), "at no priority");
}

#[test]
fn priority_for_unknown_magic_type() {
    let mut files = data();
    append(&mut files, PRIORITY, "\n[E.magic.nope]\nrating = 1\n");
    assert_error(
        files,
        PRIORITY,
        Some("nope"),
        "`nope` not found in magic-types",
    );
}

#[test]
fn priority_free_skills_from_unknown_group() {
    let mut files = data();
    let text = files[PRIORITY].replacen("\"skill-group/tasking\"", "\"nope\"", 1);
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("magic-type/technomancer"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn priority_free_skills_with_both_filters() {
    let mut files = data();
    let text = files[PRIORITY].replacen(
        "category = \"magical\"",
        "category = \"magical\", groups = [\"skill-group/sorcery\"]",
        1,
    );
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("magic-type/magician"),
        "both `category` and `groups`",
    );
}

#[test]
fn magic_type_at_no_priority() {
    let mut files = data();
    let text = files[PRIORITY].replace(".magic.\"magic-type/adept\"]", ".magic.unused]");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("magic-type/adept"), "at no priority");
}
