use super::*;
use crate::names::{asked_detail, display_name};

#[test]
fn adept_power_needs_one_cost() {
    for (cost, message) in [
        ("", "needs exactly one of `cost`, `per-level`, `levels`"),
        (
            "cost = 2\nper-level = 1\n",
            "needs exactly one of `cost`, `per-level`, `levels`",
        ),
        (
            "cost = 0.3\n",
            "costs are positive multiples of 0.25 Power Points",
        ),
        (
            "levels = [1, 0]\n",
            "costs are positive multiples of 0.25 Power Points",
        ),
        (
            "cost = 1\nmax-level = 2\n",
            "`max-level` is at least 1 and goes with `per-level`",
        ),
        (
            "per-level = 1\nmax-level = 0\n",
            "`max-level` is at least 1 and goes with `per-level`",
        ),
        (
            "cost = 1\nrequires = { adept-power = \"nope\" }\n",
            "`nope` not found in adept-powers",
        ),
    ] {
        assert_power_error(cost, message);
    }
}

#[test]
fn adept_power_elements() {
    let message = "`toxic-elements` goes with an `element` choice";
    assert_power_error("cost = 1\ntoxic-elements = true", message);
}

/// One `[[element]]` and its text are all a house-ruled element needs.
#[test]
fn added_element() {
    let mut files = data();
    append(
        &mut files,
        "elements.toml",
        "[[element]]\nid = \"element/sound\"\n",
    );
    append(
        &mut files,
        "lang/en/elements.toml",
        "[\"element/sound\"]\nname = \"Sound\"\nsource = { book = \"book/sr5\" }\n",
    );
    let rules = Rules::from_files(files).unwrap();
    let element = find(&rules.elements, "element/sound");
    assert!(find(&rules.adept_powers, "adept-power/elemental-strike").allows_element(element));
    assert!(!find(&rules.adept_powers, "adept-power/toxic-strike").allows_element(element));
}

#[test]
fn adept_power_skills() {
    let cases = [
        (
            "choice = \"skill\"",
            "`skills` goes with a `skill` choice, and only there",
        ),
        (
            "skills = [{ category = \"combat\" }]",
            "`skills` goes with a `skill` choice, and only there",
        ),
        (
            "choice = \"skill\"\nskills = [{ skill = \"no-skill\" }]",
            "`no-skill` not found in skills",
        ),
        (
            "choice = \"skill\"\nskills = [{ group = \"chosen\" }]",
            "a power cannot use the `chosen` group",
        ),
        (
            "choice = \"skill\"\nskills = [{ category = \"combat\" }]\nexcept = [\"no-skill\"]",
            "`no-skill` not found in skills",
        ),
    ];
    for (fields, message) in cases {
        assert_power_error(&format!("cost = 1\n{fields}"), message);
    }
}

#[test]
fn matrix_action_with_unknown_skill() {
    let mut files = data();
    append(
        &mut files,
        "matrix-actions.toml",
        "[[matrix-action]]\nid = \"matrix-action/nah\"\n\
         test = { skill = \"nope\", attribute = \"logic\", limit = \"attack\" }\n",
    );
    append(
        &mut files,
        "lang/en/matrix-actions.toml",
        "[\"matrix-action/nah\"]\nname = \"Nah\"\nsource = { book = \"book/sr5\" }\n",
    );
    assert_error(
        files,
        "matrix-actions.toml",
        Some("matrix-action/nah"),
        "`nope` not found in skills",
    );
}

#[test]
fn unknown_skill_group() {
    let mut files = data();
    let text = files["skills.toml"].replace("\"skill-group/engineering\"", "\"nope\"");
    files.insert("skills.toml".into(), text);
    assert_error(
        files,
        "skills.toml",
        Some("skill/aeronautics-mechanic"),
        "`nope` not found in skill-groups",
    );
}

#[test]
fn skill_requires_unknown_ids() {
    for (from, to, id, category) in [
        (
            "type = \"magic-type/technomancer\"",
            "type = \"nope\"",
            "skill/compiling",
            "magic-types",
        ),
        (
            "aspect = \"skill-group/sorcery\"",
            "aspect = \"nope\"",
            "skill/counterspelling",
            "skill-groups",
        ),
        (
            "adept-power = \"adept-power/astral-perception\"",
            "adept-power = \"nope\"",
            "skill/assensing",
            "adept-powers",
        ),
    ] {
        let mut files = data();
        let text = files["skills.toml"].replacen(from, to, 1);
        files.insert("skills.toml".into(), text);
        let message = format!("`nope` not found in {category}");
        assert_error(files, "skills.toml", Some(id), &message);
    }
}

#[test]
fn karma_and_ratings() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "karma = 4\nratings = [4, 8]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "sets more than one of `karma`, `ratings`, `karma-parts`",
    );
}

#[test]
fn ratings_and_karma_parts() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "ratings = [4, 8]\nkarma-parts.size = [{ id = \"small\", karma = 2 }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "sets more than one of `karma`, `ratings`, `karma-parts`",
    );
}

#[test]
fn empty_karma_part() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(&mut files, "qualities.toml", "karma-parts.size = []\n");
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "karma part `size` has no options",
    );
}

#[test]
fn duplicate_karma_part_option() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "karma-parts.size = [{ id = \"small\", karma = 2 }, { id = \"small\", karma = 3 }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "karma part `size` lists `small` twice",
    );
}

#[test]
fn unknown_book_of_a_karma_part_option() {
    let mut files = data();
    append(&mut files, "qualities.toml", QUALITY);
    append(
        &mut files,
        "qualities.toml",
        "karma-parts.size = [{ id = \"small\", karma = 2, book = \"book/nope\" }]\n",
    );
    assert_error(
        files,
        "qualities.toml",
        Some("quality/x"),
        "`book/nope` not found in books",
    );
}

#[test]
fn unknown_specialization() {
    let mut files = data();
    let text = files["lang/de/skills.toml"].replace(
        "[\"skill/aeronautics-mechanic\".specializations]\n",
        "[\"skill/aeronautics-mechanic\".specializations]\nnope = \"X\"\n",
    );
    files.insert("lang/de/skills.toml".into(), text);
    assert_error(
        files,
        "lang/de/skills.toml",
        Some("skill/aeronautics-mechanic"),
        "unknown specialization `nope`",
    );
}

#[test]
fn gear_ids_start_with_their_kind() {
    for (file, from, to, message) in [
        (
            "gear.toml",
            "id = \"tool/crowbar\"",
            "id = \"weapon/crowbar\"",
            "its id needs to start with `tool/`",
        ),
        (
            "gear-features.toml",
            "id = \"feature/ear-bud\"",
            "id = \"ear-bud\"",
            "its id needs to start with `feature/` or `wifi/`",
        ),
    ] {
        let mut files = data();
        let text = files[file].replacen(from, to, 1);
        files.insert(file.into(), text);
        let id = to.split('"').nth(1);
        assert_error(files, file, id, message);
    }
}

#[test]
fn gear_problems() {
    let error = |fields: &str, message: &str| {
        let mut files = data();
        let item = format!("\n[[gear]]\nid = \"tool/x\"\ncategory = \"tools\"\n{fields}\n");
        append(&mut files, "gear.toml", &item);
        let text = "\n[\"tool/x\"]\nname = \"X\"\nsource = { book = \"book/sr5\" }\n";
        append(&mut files, "lang/en/gear.toml", text);
        assert_error(files, "gear.toml", Some("tool/x"), message);
    };
    let by_rating = "cost = { per-rating = 5 }";
    error(by_rating, "`cost` by rating needs `ratings`");
    error("cost = 1\nratings = [3, 2]", "`ratings` go up");
    error("cost = [1, 2]\nratings = [1, 3]", "one value per rating");
    error("cost = 1\nrated-device = true", "`rated-device` needs");
    error(
        "cost = 1\nattribute-array = [4, 3, 2, 1]",
        "`attribute-array`",
    );
    error("cost = 1\nfirewall = 2", "are for devices without");
    error("cost = 1\nhost-rated = true", "`host-rated` needs");
    error("cost = 1\nsensor-max = 2", "`sensor-max` goes with");
    error("cost = 1\nhost-priced = true", "goes with `fits`");
    error("cost = 1\nmounts = [\"top\"]", "`mounts` are for");
    error("cost = 1\nweapon-mount = \"heavy\"", "fitting as one");
    let vehicle = |fields: &str| {
        let values = "handling = [1, 1], speed = [1, 1], acceleration = 1, armor = 1, \
            pilot = 1, sensor = 1";
        format!("cost = 1\nvehicle = {{ {values}, {fields} }}")
    };
    let mounts = "skill = \"skill/pilot-walker\", body = 5, mounts = [\"heavy\"]";
    error(&vehicle(mounts), "than its Body allows");
    let special = "skill = \"skill/pilot-walker\", body = 5, specializations = [\"nope\"]";
    error(&vehicle(special), "no specialization `nope`");
    error("cost = 1\nclasses = [\"tasers\"]", "go with a `load`");
    error("cost = 1\nweapons = [{ skill = \"nope\" }]", "nope");
    let fires = "weapons = [{ skill = \"skill/pistols\", fires = { items = [\"no-ammo\"] } }]";
    error(&format!("cost = 1\n{fires}"), "no-ammo");
    error("cost = 1\npack = 0", "`pack` is at least 1");
    error("cost = 1\nadds-avail = true", "goes with `fits`");
    error("cost = 1\nsuggestions = [\"a\"]", "need a `detail` choice");
    error("cost = 1\nfits = { item = \"nope\" }", "nope");
    error("cost = 1\nincludes = [\"nope\"]", "nope");
    error("cost = 1\nfeatures = [\"nope\"]", "nope");
    error(
        "cost = 1\ncapacity = { per-rating = 1 }",
        "`capacity` by rating",
    );
    error(
        "cost = 1\nworn = true\nfits = { kind = \"vision\" }",
        "`worn` is for",
    );
    error("cost = 9\nmax-cost = 9", "above a flat `cost`");
    error("cost = 1\nneeds = \"device/trodes\"", "go with `fits`");
    error(
        "cost = 1\neffects = [{ modify = { stat = \"armor\", by = 1 } }]",
        "`effects` of gear",
    );
    error("cost = 1\non-demand = true", "are for implants");
    error("cost = 1\nexcludes = [\"nope\"]", "nope");
    error(
        "cost = 1\nconflicts = [\"bio/orthoskin\"]",
        "`bio/orthoskin` does not list it",
    );
    error(
        "cost = 1\nwifi-with = \"cyber/wired-reflexes\"",
        "`cyber/wired-reflexes` does not list it",
    );
    error(
        "cost = 1\neffects = [{ dice = { pool = { skill = \"chosen\" }, by = 1, when = \"condition/healing\" } }]",
        "needs a skill choice",
    );
}

/// Old files have knowledge skills by name, so a name must mean one of them.
#[test]
fn knowledge_names_are_unique() {
    let rules = Rules::from_files(data()).unwrap();
    for (lang, texts) in &rules.texts {
        let mut seen = BTreeSet::new();
        for text in texts[&Category::KnowledgeSkills].values() {
            let name = text.name.to_lowercase();
            assert!(seen.insert(name), "{lang}: {}", text.name);
        }
    }
    let named = |name: &str| rules.knowledge_named(name).map(|k| (&*k.id, k.kind));
    let theory = Some(("knowledge-skill/magical-theory", KnowledgeKind::Academic));
    assert_eq!(named("Magical Theory"), theory);
    assert_eq!(named(" magietheorie "), theory);
    assert_eq!(named("Tribal Dances"), None);
    // Only there: a text of the player's own is never taken for a listed one.
    assert_eq!(
        display_name(&rules, Category::KnowledgeSkills, "Magietheorie"),
        "Magietheorie"
    );
}

/// What asks for a detail does so in every language.
#[test]
fn open_specializations_match() {
    let rules = Rules::from_files(data()).unwrap();
    let mut open = 0;
    let mut answered = BTreeSet::new();
    for skill in &rules.knowledge_skills {
        for id in &skill.specializations {
            let names = ["en", "de"].map(|lang| {
                &rules.texts[lang][&Category::KnowledgeSkills][&skill.id].specializations[id]
            });
            let asks = names.map(|name| asked_detail(name).is_some());
            assert_eq!(
                asks,
                names.map(|name| name.contains(['[', ']'])),
                "{names:?}"
            );
            assert_eq!(asks[0], asks[1], "{names:?}");
            open += usize::from(asks[0]);
            answered.extend(asks[0].then_some(id));
        }
    }
    assert!(open > 0);
    let mut answers = rules
        .knowledge_skills
        .iter()
        .filter_map(|k| k.answers.as_ref());
    assert!(answers.all(|id| answered.contains(id)));
}
