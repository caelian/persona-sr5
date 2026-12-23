use persona_sr5_core::character::{CreationMethod, Profile};
use persona_sr5_core::profiles::Profiles;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceExt};
use serde_json::json;

use super::*;

fn server() -> Server {
    // Never the settings of whoever runs the tests.
    server_with(|| Ok(Profiles::default()))
}

fn server_with(profiles: ProfileSource) -> Server {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    Server::new(Rules::load(data.as_ref()).unwrap(), profiles)
}

/// A server with a new character open.
fn started() -> Server {
    let server = server();
    server.desk().start("A".into(), vec![], false).unwrap();
    server
}

fn edit(server: &Server, edits: Value, dry_run: bool) -> Result<Value, String> {
    let edits: Vec<Edit> = serde_json::from_value(edits).unwrap();
    server.desk().edit(dry_run, &edits)
}

fn text(result: &CallToolResult) -> &str {
    &result.content[0].as_text().unwrap().text
}

async fn call(client: &RunningService<RoleClient, ()>, tool: &str, args: Value) -> CallToolResult {
    let args = args.as_object().unwrap().clone();
    let request = CallToolRequestParams::new(tool.to_owned()).with_arguments(args);
    client.call_tool(request).await.unwrap()
}

#[tokio::test]
async fn a_client_makes_and_saves_a_character() {
    let (near, far) = tokio::io::duplex(1 << 16);
    tokio::spawn(async move { server().serve(far).await.unwrap().waiting().await });
    let client = ().serve(near).await.unwrap();
    let info = client.peer_info().unwrap();
    assert!(info.instructions.is_some());
    assert_eq!(client.list_all_tools().await.unwrap().len(), 9);

    let none = call(&client, "read_character", json!({})).await;
    assert_eq!(none.is_error, Some(true), "{}", text(&none));
    call(&client, "new_character", json!({ "name": "Ann" })).await;
    let edits = json!([{ "edit": "set-metatype", "id": "elf" }]);
    let edited = call(&client, "edit_character", json!({ "edits": edits })).await;
    assert_ne!(edited.is_error, Some(true), "{}", text(&edited));

    // What it reads can be sent back.
    let read = call(&client, "read_character", json!({})).await;
    let read: Value = serde_json::from_str(text(&read)).unwrap();
    assert_eq!(read["character"]["metatype"], "elf");
    let same = json!({ "character": read["character"] });
    let same = call(&client, "replace_character", same).await;
    let same: Value = serde_json::from_str(text(&same)).unwrap();
    assert_eq!(
        (&same["losses"], &same["budgets"]),
        (&json!([]), &read["budgets"])
    );

    let path = std::env::temp_dir().join(format!("persona-mcp-{}.psr5", std::process::id()));
    let saved = call(&client, "save_character", json!({ "path": path })).await;
    let written = std::fs::read_to_string(&path);
    std::fs::remove_file(&path).ok();
    assert_ne!(saved.is_error, Some(true), "{}", text(&saved));
    assert_eq!(Character::parse(&written.unwrap()).unwrap().name, "Ann");
    client.cancel().await.unwrap();
}

#[test]
fn a_file_is_only_replaced_when_it_is_known() {
    let path = std::env::temp_dir().join(format!("persona-desk-{}.psr5", std::process::id()));
    let server = started();
    let mut desk = server.desk();
    let mut results = vec![
        desk.save(None, false).is_err(),
        desk.save(Some(path.with_extension("toml")), true).is_err(),
    ];
    std::fs::write(&path, "another").unwrap();
    results.push(desk.save(Some(path.clone()), false).is_err());
    results.push(desk.save(Some(path.clone()), true).is_ok());
    results.push(desk.save(None, false).is_ok());
    std::fs::write(&path, "changed").unwrap();
    results.push(desk.save(None, false).is_err());
    results.push(desk.open(&path, false, false).is_err());
    results.push(desk.character().is_some());
    std::fs::remove_file(&path).ok();
    assert_eq!(results, [true; 8]);
}

#[test]
fn unsaved_changes_are_kept() {
    let server = started();
    let mut desk = server.desk();
    assert!(desk.start("B".into(), vec![], false).is_err());
    assert_eq!(desk.character().unwrap().name, "A");
    desk.start("B".into(), vec![], true).unwrap();
    assert_eq!(desk.character().unwrap().name, "B");
}

#[test]
fn edits_are_made_together_or_not_at_all() {
    let server = started();
    let before = server.desk().character().unwrap().clone();
    let adept = json!([
        { "edit": "set-priority", "column": "magic", "letter": "B" },
        { "edit": "set-magic-type", "id": "adept" },
        { "edit": "add-power", "pick": { "id": "killing-hands" } },
        { "edit": "set-mentor", "id": "shark" },
    ]);
    let unchanged = |server: &Server| *server.desk().character().unwrap() == before;
    edit(&server, adept.clone(), true).unwrap();
    assert!(unchanged(&server));
    let mut broken = adept.clone();
    broken
        .as_array_mut()
        .unwrap()
        .push(json!({ "edit": "set-metatype", "id": "elv" }));
    let error = edit(&server, broken, false).unwrap_err();
    assert_eq!(error, "edit 5: no `elv` in metatypes");
    assert!(unchanged(&server));

    edit(&server, adept, false).unwrap();
    let c = server.desk().character().unwrap().clone();
    assert_eq!(c.magic.unwrap().powers.len(), 1);
    let mundane = edit(&server, json!([{ "edit": "set-magic-type" }]), false).unwrap();
    assert!(
        mundane["losses"].to_string().contains("Killing Hands"),
        "{mundane}"
    );
}

#[test]
fn edits_out_of_range_are_refused() {
    let server = started();
    for bad in [
        json!({ "edit": "set-attribute", "attribute": "body", "rating": 255 }),
        json!({ "edit": "set-attribute", "attribute": "body", "rating": 0 }),
        json!({ "edit": "set-attribute", "attribute": "body", "points": 1 }),
        json!({ "edit": "set-attribute", "attribute": "magic", "rating": 1 }),
        json!({ "edit": "set-aspect", "id": "sorcery" }),
        json!({ "edit": "set-tradition", "id": "hermetic" }),
        json!({ "edit": "add-free-skill", "id": "spellcasting" }),
        json!({ "edit": "set-skill", "id": "pistols", "rating": 200 }),
        json!({ "edit": "set-skill", "id": "pistols", "points": 1 }),
        json!({ "edit": "set-skill", "id": "pistols", "detail": "x", "rating": 1 }),
        json!({ "edit": "set-skill-group", "id": "firearms", "rating": 200 }),
        json!({ "edit": "set-knowledge", "name": "Bars" }),
        json!({ "edit": "set-knowledge", "name": "Bars", "kind": "street", "rating": 99 }),
        json!({ "edit": "remove-knowledge", "name": "Bars" }),
        json!({ "edit": "add-quality", "pick": { "id": "mentor-spirit" } }),
        json!({ "edit": "remove-quality", "id": "ambidextrous" }),
        json!({ "edit": "set-way", "id": "ambidextrous" }),
        json!({ "edit": "set-mentor-side", "side": "adept" }),
        json!({ "edit": "set-drake-type", "id": "eastern" }),
        json!({ "edit": "buy-gear", "pick": { "id": "nothing" } }),
        json!({ "edit": "buy-gear", "pick": { "id": "fake-sin", "rating": 1 }, "into": [3] }),
        json!({ "edit": "remove-gear", "place": [] }),
    ] {
        let result = edit(&server, json!([bad]), false);
        assert!(result.is_err(), "{bad}");
    }
}

#[test]
fn skills_and_gear() {
    let server = started();
    let edits = json!([
        { "edit": "set-skill", "id": "pistols", "rating": 4, "points": 3 },
        { "edit": "set-knowledge", "name": "English", "kind": "language", "native": true },
        { "edit": "set-knowledge", "name": "Bars", "kind": "street", "rating": 2 },
        { "edit": "set-knowledge", "name": "Bars", "new-name": "Clubs" },
        { "edit": "buy-gear", "pick": { "id": "fake-sin", "rating": 2, "detail": "Ann Smith" } },
        { "edit": "buy-gear", "into": [0],
          "pick": { "id": "fake-license", "rating": 2, "detail": "Pistol" } },
        { "edit": "set-gear-rating", "place": [0], "rating": 3 },
    ]);
    edit(&server, edits, false).unwrap();
    let c = server.desk().character().unwrap().clone();
    assert_eq!((c.skills[0].rating, c.skills[0].points), (4, 3));
    let knowledge: Vec<_> = c.knowledge.iter().map(|k| (&*k.name, k.rating)).collect();
    assert_eq!(knowledge, [("English", None), ("Clubs", Some(2))]);
    assert_eq!(
        (c.gear[0].rating, c.gear[0].with[0].rating),
        (Some(3), Some(3))
    );

    let read = server.desk().read().unwrap();
    let pistols = &read["values"]["skills"][0];
    assert_eq!(
        (&pistols["rating"], &pistols["dice"]),
        (&json!(4), &json!(5))
    );
}

/// A document is only checked for its form, so its numbers can be anything.
#[test]
fn absurd_documents_are_answered() {
    let attributes = json!({
        "body": 255, "agility": 255, "reaction": 255, "strength": 255, "willpower": 255,
        "logic": 255, "intuition": 255, "charisma": 255, "edge": 255, "magic": 255,
    });
    let letters = json!({
        "metatype": "A", "attributes": "A", "magic": "A", "skills": "A", "resources": "A",
    });
    let gear = json!({ "id": "fake-sin", "rating": 4, "quantity": 255, "detail": "x",
        "price": u32::MAX, "with": [{ "id": "fake-license", "rating": 255, "quantity": 255 }] });
    let absurd = json!({
        "name": "", "metatype": "human",
        "creation": { "method": "priority", "priorities": letters },
        "magic": { "type": "mystic-adept", "power-points": 255, "swapped-spells": 255,
            "power": [{ "id": "improved-reflexes", "level": 255 }] },
        "attributes": attributes, "attribute-points": attributes,
        "skill-groups": { "firearms": 255 },
        "skill": [{ "id": "pistols", "rating": 255, "points": 255,
            "specialization-points": 255 }],
        "gear-karma": 255,
        "knowledge": [{ "name": "", "kind": "street", "rating": 255, "points": 255 }],
        "contact": [{ "name": "", "connection": 255, "loyalty": 255 }],
        "quality": [{ "id": "toughness", "rating": 255 }],
        "gear": vec![gear; 9],
    });
    let mut unknown = absurd.clone();
    for (field, value) in [
        ("metatype", json!("x")),
        ("skill-groups", json!({ "x": 255 })),
        ("quality", json!([{ "id": "x" }])),
        (
            "magic",
            json!({ "type": "x", "aspect": "x", "tradition": "x", "free-skills": ["x"] }),
        ),
        ("gear", json!([{ "id": "x", "quantity": 0 }])),
        ("skill", json!([{ "id": "x", "rating": 0, "points": 9 }])),
        (
            "rules",
            json!({ "books": ["x"], "choices": { "x": "x" }, "rulesets": ["x"] }),
        ),
    ] {
        unknown[field] = value;
    }
    for document in [absurd, unknown] {
        let server = started();
        let character: Character = serde_json::from_value(document).unwrap();
        let answer = server.desk().change(false, |_, c| {
            *c = character;
            Ok(())
        });
        assert_ne!(answer.unwrap()["problems"]["errors"], json!([]));
        server.desk().read().unwrap();
        // Edits start from what is there.
        let edits = json!([
            { "edit": "set-metatype", "id": "troll" },
            { "edit": "set-magic-type", "id": "adept" },
            { "edit": "set-method", "method": "point-buy" },
            { "edit": "set-method", "method": "sum-to-ten" },
        ]);
        edit(&server, edits, false).unwrap();
    }
}

#[test]
fn lookups() {
    let server = started();
    let desk = server.desk();
    let (rules, c) = (desk.rules(), desk.character());
    let find = |category: Option<&str>, text: Option<&str>, only_allowed| {
        let search = Search {
            category: category.map(Into::into),
            text: text.map(Into::into),
            only_allowed,
            offset: 0,
        };
        lookup::search(&rules, c, &search)
    };
    assert!(
        find(None, None, false).unwrap()["categories"]
            .to_string()
            .contains("spells")
    );
    assert!(find(Some("nope"), None, false).is_err());
    // By the German name.
    let elves = find(Some("metatypes"), Some("elf"), false).unwrap();
    assert_eq!(elves["entries"][0]["source"]["book"], "sr5");
    let total =
        |only_allowed| find(Some("qualities"), None, only_allowed).unwrap()["total"].clone();
    assert!(total(true).as_u64() < total(false).as_u64());
    assert!(find(Some("books"), Some("forbidden"), true).unwrap()["total"] != 0);

    let show = |category, id: &str| lookup::show(&rules, category, &[id.into()]);
    let elf = show("metatypes", "elf").unwrap();
    assert_eq!(elf[0]["texts"]["en"]["name"], "Elf");
    assert!(elf[0]["values"]["attributes"].is_object());
    assert!(show("build", "priority").is_ok());
    assert!(show("metatypes", "elv").is_err());
}

/// Two profiles, new characters following the first.
fn profiles() -> Profiles {
    let profile = |name: &str, books: &[&str], choice: &str, method| Profile {
        name: name.into(),
        books: books.iter().map(|b| b.to_string()).collect(),
        method,
        choices: [("uncouth-points".into(), choice.into())].into(),
    };
    Profiles {
        new_characters: Some("Table".into()),
        list: vec![
            profile(
                "Table",
                &["rf", "sg"],
                "karma-only",
                CreationMethod::PointBuy,
            ),
            profile("Other", &[], "raw", CreationMethod::Priority),
        ],
    }
}

#[test]
fn characters_follow_the_profiles_of_the_app() {
    let server = server_with(|| Ok(profiles()));
    let mut desk = server.desk();
    desk.start("A".into(), vec!["fa".into()], false).unwrap();
    let c = desk.character().unwrap().clone();
    assert_eq!(c.creation.method(), CreationMethod::PointBuy);
    assert!(["rf", "sg", "fa"].iter().all(|b| c.rules.allows(b)));

    let set = |name: &str| {
        vec![Edit::SetProfile {
            name: Some(name.into()),
        }]
    };
    assert!(desk.edit(false, &set("Nope")).is_err());
    desk.edit(false, &set("Other")).unwrap();
    assert!(!desk.character().unwrap().rules.allows("sg"));

    // A file saved before the profile got its book `sg`.
    let mut old = c;
    old.rules.books.clear();
    old.rules.profile.as_mut().unwrap().books = vec!["rf".into()];
    let path = std::env::temp_dir().join(format!("persona-prof-{}.psr5", std::process::id()));
    std::fs::write(&path, old.to_toml().unwrap()).unwrap();
    let kept = desk.open(&path, false, true);
    let allows = |desk: &Desk| desk.character().unwrap().rules.allows("sg");
    let kept = (kept.unwrap()["profile-would-change"].clone(), allows(&desk));
    let used = desk.open(&path, true, true).unwrap();
    let used = (used["profile-would-change"].clone(), allows(&desk));
    std::fs::remove_file(&path).ok();
    assert_eq!(kept, (json!(["Street Grimoire: allowed"]), false));
    assert_eq!(used, (Value::Null, true));
}
