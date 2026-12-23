use super::*;

#[test]
fn point_buy_for_unknown_metatype() {
    let mut files = data();
    let text = files[POINT_BUY].replace("troll = 90\n", "troll = 90\nnope = 10\n");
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
    let text = files[POINT_BUY].replace("adept = 20\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(files, POINT_BUY, Some("adept"), "no `magic-type-karma`");
}

#[test]
fn magic_type_with_other_attribute() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"resonance\"", "\"logic\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("technomancer"),
        "not magic or resonance",
    );
}

#[test]
fn magic_type_with_unknown_aspect() {
    let mut files = data();
    let text = files["magic-types.toml"].replace("\"enchanting\"", "\"nope\"");
    files.insert("magic-types.toml".into(), text);
    assert_error(
        files,
        "magic-types.toml",
        Some("aspected-magician"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn metatype_without_point_buy_karma() {
    let mut files = data();
    let text = files[POINT_BUY].replace("troll = 90\n", "");
    files.insert(POINT_BUY.into(), text);
    assert_error(files, POINT_BUY, Some("troll"), "no `metatype-karma`");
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
    let text = files[PRIORITY].replace("{ human = 1 }", "{ human = 1, nope = 0 }");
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
    let text = files[PRIORITY].replace(", troll = 5 }", " }");
    let text = text.replace(", troll = 0 }", " }");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("troll"), "at no priority");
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
    let text = files[PRIORITY].replacen("\"tasking\"", "\"nope\"", 1);
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("technomancer"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn priority_free_skills_with_both_filters() {
    let mut files = data();
    let text = files[PRIORITY].replacen(
        "category = \"magical\"",
        "category = \"magical\", groups = [\"sorcery\"]",
        1,
    );
    files.insert(PRIORITY.into(), text);
    assert_error(
        files,
        PRIORITY,
        Some("magician"),
        "both `category` and `groups`",
    );
}

#[test]
fn magic_type_at_no_priority() {
    let mut files = data();
    let text = files[PRIORITY].replace(".magic.adept]", ".magic.unused]");
    files.insert(PRIORITY.into(), text);
    assert_error(files, PRIORITY, Some("adept"), "at no priority");
}
