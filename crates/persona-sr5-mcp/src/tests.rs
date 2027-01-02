use std::io::{Read as _, Write as _};
use std::net::TcpStream;
use std::sync::MutexGuard;
use std::time::Duration;

use persona_sr5_core::character::{
    CreationMethod, KnowledgeKind, Level, LifestylePick, Picked, Profile, SkillPick,
};
use persona_sr5_core::profiles::Profiles;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::RunningService;
use rmcp::{RoleClient, ServiceExt};
use serde_json::json;

use super::*;

mod random_edits;

impl Server {
    fn desk(&self) -> MutexGuard<'_, Desk> {
        match &self.place {
            Place::Here(desk) => desk.lock().unwrap(),
            Place::App(_) => unreachable!("has no desk of its own"),
        }
    }
}

fn server() -> Server {
    // Never the settings of whoever runs the tests.
    server_with(|| Ok(Profiles::default()))
}

fn server_with(profiles: ProfileSource) -> Server {
    Server::new(rules_as_written().into(), profiles)
}

fn rules_as_written() -> Rules {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    Rules::load(data.as_ref()).unwrap()
}

/// A server with a new character open.
fn started() -> Server {
    let server = server();
    server.desk().start("A".into(), vec![]).unwrap();
    server
}

fn edit(server: &Server, edits: Value, dry_run: bool) -> Result<Value, String> {
    let edits: Vec<Edit> = serde_json::from_value(edits).unwrap();
    let mut desk = server.desk();
    let revision = revision(&desk, None);
    desk.edit(None, &revision, dry_run, &edits)
}

fn revision(desk: &Desk, handle: Option<u32>) -> String {
    let read = desk.read(handle).unwrap();
    read["revision"].as_str().unwrap().to_owned()
}

/// The only character open.
fn only(desk: &Desk) -> Character {
    desk.rules(None).unwrap().1.unwrap().clone()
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
    assert_eq!(client.list_all_tools().await.unwrap().len(), 10);

    let none = call(&client, "read_character", json!({})).await;
    assert_eq!(none.is_error, Some(true), "{}", text(&none));
    call(&client, "new_character", json!({ "name": "Ann" })).await;
    let edits = json!([{ "edit": "set-metatype", "id": "metatype/elf" }]);
    let read = call(&client, "read_character", json!({})).await;
    let read: Value = serde_json::from_str(text(&read)).unwrap();
    let edits = json!({ "edits": edits, "revision": read["revision"] });
    let edited = call(&client, "edit_character", edits).await;
    assert_ne!(edited.is_error, Some(true), "{}", text(&edited));
    let edited: Value = serde_json::from_str(text(&edited)).unwrap();
    let changes = edited["changes"].as_array().unwrap();
    assert!(changes.contains(&json!("Metatype Human → Elf")), "{edited}");

    // What it reads can be sent back.
    let read = call(&client, "read_character", json!({})).await;
    let read: Value = serde_json::from_str(text(&read)).unwrap();
    assert_eq!(read["character"]["metatype"], "metatype/elf");
    let same = json!({ "character": read["character"], "revision": read["revision"] });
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
        desk.save(None, None, false).is_err(),
        desk.save(None, Some(path.with_extension("toml")), true)
            .is_err(),
    ];
    std::fs::write(&path, "another").unwrap();
    results.push(desk.save(None, Some(path.clone()), false).is_err());
    results.push(desk.save(None, Some(path.clone()), true).is_ok());
    results.push(desk.save(None, None, false).is_ok());
    std::fs::write(&path, "changed").unwrap();
    results.push(desk.save(None, None, false).is_err());
    results.push(desk.open(&path, false, false).is_err());
    results.push(only(&desk).name == "A");
    std::fs::remove_file(&path).ok();
    assert_eq!(results, [true; 8]);
}

#[test]
fn lifestyles_come_with_their_cost() {
    let server = started();
    let mut desk = server.desk();
    let read = desk.read(None).unwrap();
    let mut c = only(&desk);
    c.lifestyles = vec![LifestylePick {
        months: 3,
        ..LifestylePick::new("lifestyle/low".into())
    }];
    let revision = read["revision"].as_str().unwrap();
    desk.replace(None, revision, false, c).unwrap();
    let costs = json!([{ "lifestyle": "Low", "nuyen-a-month": 2000, "nuyen-in-all": 6000 }]);
    let read = desk.read(None).unwrap();
    assert_eq!(read["values"]["lifestyles"], costs);

    // With Run Faster its levels and points come along.
    let mut c = only(&desk);
    c.rules.allow_book("book/rf", true);
    let revision = read["revision"].as_str().unwrap();
    desk.replace(None, revision, false, c).unwrap();
    let read = desk.read(None).unwrap();
    let home = &read["values"]["lifestyles"][0];
    assert_eq!(
        home["levels"]["security"],
        json!({ "level": 2, "maximum": 3 })
    );
    assert_eq!(home["points-available"], 3);
    assert_eq!(home["response-time"], "1D6 × 12 minutes");
}

#[test]
fn several_characters_are_kept_apart() {
    let server = started();
    let mut desk = server.desk();
    assert_eq!(desk.start("B".into(), vec![]).unwrap()["handle"], 2);
    let error = desk.read(None).unwrap_err();
    assert!(error.ends_with(r#"open are 1 = "A", 2 = "B""#), "{error}");
    assert!(desk.rules(None).is_err() && desk.read(Some(3)).is_err());

    // Each plays by its own rules.
    desk.change(Some(2), false, |_, c| {
        let choices = &mut c.rules.choices;
        choices.insert("option/uncouth-points".into(), "karma-only".into());
        Ok(())
    })
    .unwrap();
    let uncouth = |handle| {
        let (rules, _) = desk.rules(Some(handle)).unwrap();
        lookup::show(rules, "qualities", &["quality/uncouth".into()]).unwrap()
    };
    let as_written = lookup::show(
        &rules_as_written(),
        "qualities",
        &["quality/uncouth".into()],
    )
    .unwrap();
    assert_eq!(uncouth(1), as_written);
    assert_ne!(uncouth(2), as_written);

    // Unsaved changes are only dropped when told to.
    assert!(desk.close(Some(2), false).is_err());
    desk.close(Some(2), true).unwrap();
    assert_eq!(only(&desk).name, "A");
    // A stale handle never means another character.
    assert!(desk.read(Some(2)).is_err());
    assert_eq!(desk.start("C".into(), vec![]).unwrap()["handle"], 3);
}

#[test]
fn an_open_file_is_read_again_under_its_handle() {
    let path = std::env::temp_dir().join(format!("persona-again-{}.psr5", std::process::id()));
    let server = started();
    let mut desk = server.desk();
    desk.save(None, Some(path.clone()), true).unwrap();
    let rename = |_: &Rules, c: &mut Character| {
        c.name = "changed".into();
        Ok(())
    };
    desk.change(None, false, rename).unwrap();
    let refused = desk.open(&path, false, false).is_err();
    // The same file, written differently.
    let (dir, name) = (path.parent().unwrap(), path.file_name().unwrap());
    let other = if cfg!(windows) {
        dir.join(name.to_ascii_uppercase()).with_extension("psr5")
    } else {
        dir.join("..").join(dir.file_name().unwrap()).join(name)
    };
    let again = desk.open(&other, false, true);
    let saved = desk.save(None, Some(path.clone()), false);
    std::fs::remove_file(&path).ok();
    let again = again.unwrap();
    assert!(refused);
    saved.unwrap();
    assert_eq!(
        (&again["handle"], &again["unsaved"]),
        (&json!(1), &json!(false))
    );
    assert_eq!(only(&desk).name, "A");
}

#[test]
fn edits_are_made_together_or_not_at_all() {
    let server = started();
    let before = only(&server.desk());
    let adept = json!([
        { "edit": "set-priority", "column": "magic", "letter": "B" },
        { "edit": "set-magic-type", "id": "magic-type/adept" },
        { "edit": "add-power", "pick": { "id": "adept-power/killing-hands" } },
        { "edit": "set-mentor", "id": "mentor/shark" },
    ]);
    let unchanged = |server: &Server| only(&server.desk()) == before;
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
    let c = only(&server.desk());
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
        json!({ "edit": "set-aspect", "id": "skill-group/sorcery" }),
        json!({ "edit": "set-tradition", "id": "tradition/hermetic" }),
        json!({ "edit": "add-free-skill", "id": "skill/spellcasting" }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "rating": 200 }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "points": 1 }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "detail": "x", "rating": 1 }),
        json!({ "edit": "set-skill-group", "id": "skill-group/firearms", "rating": 200 }),
        json!({ "edit": "set-knowledge", "name": { "custom": "Bars" } }),
        json!({ "edit": "set-knowledge", "name": { "custom": "Bars" }, "kind": "street", "rating": 99 }),
        json!({ "edit": "remove-knowledge", "name": { "custom": "Bars" } }),
        json!({ "edit": "set-knowledge", "name": "Biology", "kind": "academic" }),
        json!([
            { "edit": "set-knowledge", "name": { "custom": "Bars" }, "kind": "street" },
            { "edit": "set-knowledge", "name": { "custom": "Bars" }, "new-name": "Biology" },
        ]),
        json!([
            { "edit": "set-knowledge", "name": "knowledge-skill/biology", "specializations": ["parazoology"] },
            { "edit": "set-knowledge", "name": "knowledge-skill/biology", "new-name": { "custom": "Bars" } },
        ]),
        json!({ "edit": "set-knowledge", "name": "knowledge-skill/biology", "specializations": ["Parazoology"] }),
        json!({ "edit": "set-knowledge", "name": { "custom": "Bars" }, "kind": "street", "specializations": ["parazoology"] }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "rating": 1, "specializations": ["Holdouts"] }),
        json!({ "edit": "add-quality", "pick": { "id": "quality/mentor-spirit" } }),
        json!({ "edit": "remove-quality", "id": "quality/ambidextrous" }),
        json!({ "edit": "set-way", "id": "quality/ambidextrous" }),
        json!({ "edit": "set-mentor-side", "side": "adept" }),
        json!({ "edit": "set-drake-type", "id": "drake-type/eastern" }),
        json!({ "edit": "buy-gear", "pick": { "id": "nothing" } }),
        json!({ "edit": "buy-gear", "pick": { "id": "identity/fake-sin", "rating": 1 }, "into": [3] }),
        json!({ "edit": "remove-gear", "place": [] }),
        json!({ "edit": "buy-gear", "pick": { "id": "cyber/obvious-hand" } }),
        json!([
            { "edit": "buy-gear", "pick": { "id": "cyber/datajack" } },
            { "edit": "customize-limb", "place": [0], "agility": 4 },
        ]),
        json!([
            { "edit": "buy-gear", "pick": { "id": "cyber/obvious-hand", "side": "left" } },
            { "edit": "customize-limb", "place": [0], "agility": 20 },
        ]),
        json!([
            { "edit": "buy-gear", "pick": { "id": "cyber/datajack" } },
            { "edit": "switch-wifi", "place": [0], "on": false },
        ]),
        json!([
            { "edit": "buy-gear", "pick": { "id": "weapon/katana" } },
            { "edit": "set-weapon-hand", "place": [0], "hand": "left" },
        ]),
        json!({ "edit": "set-main-hand", "side": "second-left" }),
        json!([
            { "edit": "buy-gear", "pick": { "id": "weapon/ares-predator-v" } },
            { "edit": "set-weapon-hand", "place": [0], "hand": "second-left" },
        ]),
        json!({ "edit": "buy-gear", "pick": { "id": "cyber/obvious-hand", "side": "second-left" } }),
        json!([
            { "edit": "buy-gear", "pick": { "id": "cyber/obvious-hand", "side": "left" } },
            { "edit": "customize-limb", "place": [0], "side": "second-left" },
        ]),
        json!([
            { "edit": "buy-gear", "pick": { "id": "weapon/ares-predator-v" } },
            { "edit": "buy-gear", "pick": { "id": "ammo/apds", "class": "light-pistols" } },
            { "edit": "load-weapon", "place": [0], "ammo": 1 },
        ]),
        json!({ "edit": "buy-gear", "pick": { "id": "focus/spellcasting", "rating": 1 } }),
        json!({ "edit": "buy-gear", "pick": { "id": "focus/qi" } }),
        json!([
            { "edit": "buy-gear", "pick": { "id": "focus/qi", "power": { "id": "adept-power/killing-hands" } } },
            { "edit": "set-gear-rating", "place": [0], "rating": 3 },
        ]),
        json!([
            { "edit": "buy-gear", "pick": { "id": "device/trodes" } },
            { "edit": "bond-focus", "place": [0], "on": true },
        ]),
    ] {
        let bad = if bad.is_array() { bad } else { json!([bad]) };
        let result = edit(&server, bad.clone(), false);
        assert!(result.is_err(), "{bad}");
    }
}

#[test]
fn agents_choose_the_skill_of_an_exotic_weapon() {
    let server = started();
    let edits = json!([
        { "edit": "set-skill", "id": "skill/exotic-melee-weapon", "detail": "weapon/monofilament-whip", "rating": 1 },
        { "edit": "buy-gear", "pick": { "id": "weapon/monofilament-whip" } },
    ]);
    edit(&server, edits, false).unwrap();
    let name = |detail: Value| json!([{ "edit": "name-gear", "place": [0], "detail": detail }]);
    let lasso = json!({ "custom": "Lasso" });
    assert!(edit(&server, name(lasso), false).is_err());
    edit(&server, name(json!("weapon/monofilament-whip")), false).unwrap();
    let named = only(&server.desk()).gear[0].detail.clone();
    assert_eq!(named, Some(Picked::listed("weapon/monofilament-whip")));
}

#[test]
fn agents_modify_weapons_and_name_what_comes_with_a_quality() {
    let server = started();
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/katana" } },
        { "edit": "add-quality", "pick": { "id": "quality/special-modifications", "rating": 1 } },
        { "edit": "add-quality", "pick": { "id": "quality/dead-sin" } },
        { "edit": "modify-weapon", "place": [0], "modifications": ["reach", "accuracy"] },
        { "edit": "name-gear", "place": [1, 0], "detail": "firearms" },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    assert_eq!(c.gear[0].modifications.len(), 2);
    assert_eq!(c.gear[1].with[0].detail, Some(Picked::listed("firearms")));
    for bad in [
        json!({ "edit": "modify-weapon", "place": [0], "modifications": ["damage", "reach"] }),
        json!({ "edit": "modify-weapon", "place": [0], "modifications": ["ammunition"] }),
        json!({ "edit": "name-gear", "place": [0], "detail": { "custom": "Excalibur" } }),
        json!({ "edit": "remove-gear", "place": [1] }),
    ] {
        assert!(edit(&server, json!([bad]), false).is_err(), "{bad}");
    }
    let undo = json!([{ "edit": "modify-weapon", "place": [0], "modifications": [] }]);
    edit(&server, undo, false).unwrap();
}

#[test]
fn skillsofts_run_on_a_skilljack() {
    let server = started();
    let soft = |id: &str, rating: u8, key: &str, name: Value| json!({ "edit": "buy-gear", "pick": { "id": id, "rating": rating, key: name } });
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "cyber/skilljack", "rating": 2 } },
        { "edit": "buy-gear", "pick": { "id": "cyber/skillwires", "rating": 2 } },
        soft("software/activesoft", 2, "skill", json!("skill/pistols")),
        soft("software/knowsoft", 2, "detail", json!("knowledge-skill/law")),
        soft("software/knowsoft", 2, "detail", json!({ "custom": "Clubs" })),
        { "edit": "switch-wifi", "place": [0], "on": false },
        { "edit": "switch-gear", "place": [4], "on": false },
    ]);
    edit(&server, edits, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let softs = json!({ "ratings-running": 4, "ratings-max": 4,
        "knowledge": [{ "soft": "Knowsoft", "detail": "Law", "rating": 2,
            "dice": { "total": 3, "base": "Skillsoft 2 (no Edge) + Logic 1" } }] });
    assert_eq!(read["values"]["skillsofts"], softs);
    let pistols = &read["values"]["skills"][0];
    assert_eq!(
        (&pistols["rating"], &pistols["software/activesoft"]),
        (&json!(0), &json!(2))
    );
    // Learned 1 with the specialization is one die better than the soft.
    let learn = json!([{ "edit": "set-skill", "id": "skill/pistols", "rating": 1,
        "specializations": ["semi-automatics"] }]);
    edit(&server, learn, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let pistols = &read["values"]["skills"][0];
    let special = json!({ "when": "Semi-Automatics, learned instead (Edge)", "by": 1,
        "to": "dice", "from": "Pistols" });
    assert_eq!(pistols["dice"]["not-in-total"][0], special);
    // No room without WiFi.
    let start = json!([{ "edit": "switch-gear", "place": [4], "on": true }]);
    assert!(edit(&server, start, false).is_err());
}

#[test]
fn weapons_are_held_in_a_hand() {
    let server = started();
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/sword" } },
        { "edit": "set-weapon-hand", "place": [0], "hand": "left" },
    ]);
    edit(&server, edits, false).unwrap();
    let dice = || {
        let read = server.desk().read(None).unwrap();
        ["weapons", "unarmed"].map(|key| read["values"][key][0]["dice"]["total"].as_i64().unwrap())
    };
    // Agility 1 untrained, never below 0.
    assert_eq!(dice(), [0, 0]);
    let learn = json!([
        { "edit": "set-skill", "id": "skill/blades", "rating": 3 },
        { "edit": "set-skill", "id": "skill/unarmed-combat", "rating": 3 },
    ]);
    edit(&server, learn, false).unwrap();
    assert_eq!(dice(), [2, 4]);
    // The usual hand is no choice, so the sword follows the main hand from then on.
    let main = json!([{ "edit": "set-main-hand", "side": "left" },
        { "edit": "set-weapon-hand", "place": [0], "hand": "left" }]);
    edit(&server, main, false).unwrap();
    assert_eq!(dice(), [4, 4]);
    assert_eq!(only(&server.desk()).gear[0].hand, None);
}

#[test]
fn weapons_are_loaded() {
    let server = started();
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/ares-alpha" } },
        { "edit": "buy-gear", "pick": { "id": "ammo/apds", "class": "assault-rifles" } },
        { "edit": "buy-gear", "pick": { "id": "ammo/gel-rounds", "class": "assault-rifles" } },
        { "edit": "buy-gear", "pick": { "id": "explosive/high-explosive-grenade" } },
        { "edit": "load-weapon", "place": [0], "ammo": 1 },
        { "edit": "load-weapon", "place": [0], "ammo": 3 },
        { "edit": "load-weapon", "place": [0], "ammo": 2 },
    ]);
    edit(&server, edits, false).unwrap();
    let shots = || {
        let read = server.desk().read(None).unwrap();
        let weapons = read["values"]["weapons"].as_array().unwrap().clone();
        let values = weapons.iter().take(2);
        let values = values.map(|w| json!([w["damage"], w["ap"], w["ranges"][0], w["loaded"]]));
        values.collect::<Vec<_>>()
    };
    let loaded = [
        json!(["11S", -1, 25, "Gel rounds (Assault rifles)"]),
        json!(["16P", -2, 50, "High-explosive grenade"]),
    ];
    assert_eq!(shots(), loaded);
    let unload = json!([{ "edit": "load-weapon", "place": [0] }]);
    edit(&server, unload, false).unwrap();
    let empty = [json!(["11P", -2, 25, null]), json!([null, 0, 50, null])];
    assert_eq!(shots(), empty);
}

#[test]
fn toxins_go_into_what_holds_a_dose() {
    let server = started();
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/parashield-dart-pistol" } },
        { "edit": "buy-gear", "pick": { "id": "ammo/injection-darts" } },
        { "edit": "buy-gear", "pick": { "id": "toxin/narcoject" }, "into": [1] },
        { "edit": "load-weapon", "place": [0], "ammo": 1 },
    ]);
    edit(&server, edits, false).unwrap();
    let values = server.desk().read(None).unwrap()["values"].take();
    let weapon = &values["weapons"][0];
    let shown = json!([weapon["damage"], weapon["toxin"]["power"]]);
    assert_eq!(shown, json!(["15S", 15]));
    assert_eq!(values["toxins"][0]["toxin"], "toxin/narcoject");
    let another = json!([{ "edit": "buy-gear", "pick": { "id": "toxin/narcoject" }, "into": [1] }]);
    let refused = edit(&server, another, false).unwrap_err();
    assert!(refused.contains("Holds a dose already"), "{refused}");
}

#[test]
fn drugs_are_taken_and_overlap() {
    let server = started();
    let edits = json!([
        { "edit": "buy-gear", "pick": { "id": "drug/cram" } },
        { "edit": "buy-gear", "pick": { "id": "drug/novacoke" } },
        { "edit": "buy-gear", "pick": { "id": "device/meta-link" } },
        { "edit": "take-drug", "place": [0], "taken": "in-effect" },
    ]);
    edit(&server, edits, false).unwrap();
    let values = server.desk().read(None).unwrap()["values"].take();
    let initiative = json!({ "total": "3 + 2D6", "base": "Reaction 2 + Intuition 1",
        "in-total": [{ "by": 1, "from": "Cram" }] });
    assert_eq!(values["derived"]["initiative"], initiative);
    let [cram, novacoke] = [0, 1].map(|i| &values["drugs"][i]);
    assert_eq!(cram["taken"], "in-effect");
    assert_eq!(
        novacoke["overdose"],
        json!({ "while-on": ["drug/cram"], "damage": "11S" })
    );
    let other = json!([{ "edit": "take-drug", "place": [2], "taken": "in-effect" }]);
    let refused = edit(&server, other, false).unwrap_err();
    assert!(refused.contains("the item is no drug"), "{refused}");
}

#[test]
fn addictions_come_with_their_tests() {
    let server = started();
    let addiction = |detail: &str| {
        json!([{ "edit": "add-quality", "pick": {
            "id": "quality/addiction", "parts": { "severity": "mild" }, "detail": detail } }])
    };
    edit(&server, addiction("drug/cram"), false).unwrap();
    let twice = edit(&server, addiction("drug/cram"), false).unwrap_err();
    assert!(twice.contains("listed already"), "{twice}");
    let values = server.desk().read(None).unwrap()["values"].take();
    let cram = &values["addictions"][0];
    let shown = ["to", "kind", "rating", "test-after-weeks-in-a-row"].map(|key| cram[key].clone());
    assert_eq!(json!(shown), json!(["drug/cram", "psychological", 4, 7]));
    let dice = |tests: &str| cram[tests][0]["dice"]["total"].as_i64().unwrap();
    let withdrawn = (dice("addiction-tests") - 2).max(0);
    assert_eq!(dice("withdrawal-tests"), withdrawn);
}

#[test]
fn vehicles_come_with_their_values() {
    let server = started();
    let mount = json!([
        { "edit": "buy-gear", "pick": { "id": "drone/mct-nissan-roto-drone" } },
        { "edit": "buy-gear", "pick": { "id": "vehicle-mod/heavy-weapon-mount" }, "into": [0] },
        { "edit": "buy-gear", "pick": { "id": "sensor/array", "rating": 4 }, "into": [0] },
    ]);
    edit(&server, mount, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let drone = &read["values"]["vehicles"][0];
    let values = ["drone", "dice", "monitor", "damage-resistance", "sensor"];
    let values = values.map(|key| drone[key].clone());
    assert_eq!(json!(values), json!([true, null, 8, 8, 4]));
    let another = json!([{ "edit": "buy-gear", "pick": { "id": "vehicle-mod/standard-weapon-mount" }, "into": [0] }]);
    let refused = edit(&server, another, false).unwrap_err();
    assert!(
        refused.contains("Needs 1 weapon mount, 0 left"),
        "{refused}"
    );
    let armed = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/ingram-valiant" }, "into": [0, 0] },
        { "edit": "buy-gear", "pick": { "id": "drone/steel-lynx" } },
    ]);
    edit(&server, armed, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let weapon = &read["values"]["weapons"][0];
    let values = [
        "vehicle",
        "skill",
        "recoil-compensation",
        "limit-with-sensor-targeting",
    ];
    let values = values.map(|key| weapon[key].clone());
    assert_eq!(
        json!(values),
        json!(["MCT-Nissan Roto-Drone", "skill/gunnery", 6, 4])
    );
    assert_eq!(weapon["vehicle-item"], 0);
    let lynx = &read["values"]["vehicles"][1];
    assert_eq!(lynx["item"], 1);
    let tests = &read["values"]["tests"];
    let defense = tests
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["test"] == "Defense")
        .unwrap();
    assert_eq!(lynx["driver-defense"]["total"], defense["dice"]["total"]);
    assert_eq!(lynx["evasive-driving"], 1);
    let sold = json!([{ "edit": "remove-gear", "place": [1, 0] }]);
    let refused = edit(&server, sold, false).unwrap_err();
    assert!(refused.contains("sold with"), "{refused}");
}

#[test]
fn drones_run_autosofts() {
    let server = started();
    let clearsight = "software/clearsight-autosoft";
    let evasion = "software/evasion-autosoft";
    let setup = json!([
        { "edit": "buy-gear", "pick": { "id": "device/radio-shack-remote-controller" } },
        { "edit": "buy-gear", "pick": { "id": "drone/ares-duelist" } },
    ]);
    edit(&server, setup, false).unwrap();
    let refused = |edits| edit(&server, edits, false).unwrap_err();
    let into_console = |model: Value| json!([{ "edit": "buy-gear", "pick": { "id": evasion, "rating": 2, "model": model }, "into": [0] }]);
    assert!(refused(into_console(json!(null))).contains("needs a `model`"));
    assert!(refused(into_console(json!("weapon/ak-97"))).contains("not made for"));
    edit(&server, into_console(json!("drone/ares-duelist")), false).unwrap();
    let read = || server.desk().read(None).unwrap()["values"].take();
    let evade = |values: &Value| {
        let test = &values["vehicles"][0]["by-itself"]["tests"][2];
        json!([test["test"], test["dice"], test["autosoft"]])
    };
    // Its own Targeting keeps the console's out.
    let values = read();
    assert_eq!(evade(&values), json!(["Evasion", 3, false]));
    assert_eq!(values["weapons"][0]["by-itself"]["dice"]["total"], 6);
    assert_eq!(values["rigger-console"]["slaves"], 1);
    assert_eq!(values["rigger-console"]["noise-reduction-left"], 1);
    let off = json!([{ "edit": "switch-gear", "place": [1, 0], "on": false }]);
    edit(&server, off, false).unwrap();
    assert_eq!(evade(&read()), json!(["Evasion", 5, true]));
    let freed = json!([{ "edit": "slave-gear", "item": 1, "on": false }]);
    edit(&server, freed, false).unwrap();
    assert_eq!(evade(&read()), json!(["Evasion", 3, false]));

    // For the drone it goes into without a word; the third finds no slot.
    let own = |id| json!({ "edit": "buy-gear", "pick": { "id": id, "rating": 1 }, "into": [1] });
    edit(&server, json!([own(clearsight), own(evasion)]), false).unwrap();
    assert_eq!(evade(&read()), json!(["Evasion", 4, true]));
    let on = json!([{ "edit": "switch-gear", "place": [1, 0], "on": true }]);
    assert!(refused(on).contains("no program slot left"));
    let rate = json!([{ "edit": "set-gear-rating", "place": [1, 0], "rating": 6 }]);
    assert!(refused(rate).contains("sold with"));
    let console = json!([{ "edit": "slave-gear", "item": 0, "on": true }]);
    assert!(refused(console).contains("no other device"));

    let used = || read()["rigger-console"]["console"].take();
    let first = used();
    let better = json!([{ "edit": "buy-gear", "pick": { "id": "device/proteus-poseidon" } }]);
    edit(&server, better, false).unwrap();
    assert_ne!(used(), first);
    let choose = |console| json!([{ "edit": "use-console", "console": console }]);
    edit(&server, choose(0), false).unwrap();
    assert_eq!(used(), first);
    assert!(refused(choose(1)).contains("no rigger console"));
}

#[test]
fn skills_and_gear() {
    let server = started();
    let edits = json!([
        { "edit": "set-skill", "id": "skill/pistols", "rating": 4, "points": 3 },
        { "edit": "set-knowledge", "name": "knowledge-skill/english", "kind": "language", "native": true },
        { "edit": "set-knowledge", "name": { "custom": "Bars" }, "kind": "street", "rating": 2 },
        { "edit": "set-knowledge", "name": { "custom": "Bars" }, "new-name": { "custom": "Clubs" } },
        { "edit": "set-knowledge", "name": "knowledge-skill/biology",
          "specializations": ["parazoology"], "custom-specializations": ["Whales"] },
        { "edit": "buy-gear", "pick": { "id": "identity/fake-sin", "rating": 2, "detail": { "custom": "Ann Smith" } } },
        { "edit": "buy-gear", "into": [0],
          "pick": { "id": "identity/fake-license", "rating": 2, "detail": { "custom": "Pistol" } } },
        { "edit": "set-gear-rating", "place": [0], "rating": 3 },
        { "edit": "burn-sin", "place": [0], "on": true },
        { "edit": "buy-gear", "pick": { "id": "cyber/obvious-full-arm", "side": "left" } },
        { "edit": "buy-gear", "into": [1], "pick": { "id": "cyber/limb-agility", "rating": 2 } },
        { "edit": "customize-limb", "place": [1], "agility": 5, "side": "right" },
        { "edit": "buy-gear", "pick": { "id": "armor/helmet" } },
        { "edit": "buy-gear", "into": [2], "pick": { "id": "audio/spatial-recognizer" } },
        { "edit": "switch-wifi", "place": [2, 0], "on": false },
        { "edit": "buy-gear", "pick": { "id": "focus/summoning", "rating": 1, "spirit": "spirit/fire" } },
        { "edit": "bond-focus", "place": [3], "on": true },
        { "edit": "buy-gear", "pick": { "id": "focus/qi", "power": { "id": "adept-power/killing-hands" } } },
        { "edit": "set-focus-power", "place": [4], "power": { "id": "adept-power/danger-sense", "level": 3 } },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    assert_eq!((c.skills[0].rating, c.skills[0].points), (4, 3));
    // The Force follows from the power.
    assert_eq!(c.gear[4].rating, Some(3));
    assert!(c.gear[0].burned);
    refused(
        &server,
        json!([{ "edit": "burn-sin", "place": [1], "on": true }]),
    );
    let knowledge: Vec<_> = c
        .knowledge
        .iter()
        .map(|k| (k.name.stored(), k.rating))
        .collect();
    assert_eq!(
        knowledge,
        [
            ("knowledge-skill/english", None),
            ("Clubs", Some(2)),
            ("knowledge-skill/biology", Some(1))
        ]
    );
    // A listed one brings its kind.
    let biology = &c.knowledge[2];
    assert_eq!(biology.kind, KnowledgeKind::Academic);
    assert_eq!(biology.specializations, ["parazoology"]);
    assert_eq!(biology.custom_specializations, ["Whales"]);
    let open = json!([{ "edit": "set-knowledge", "name": "knowledge-skill/urban-brawl", "specializations": ["team"] }]);
    assert!(edit(&server, open, false).is_err());
    let c = only(&server.desk());
    assert_eq!(c.knowledge.len(), 3);
    assert_eq!(
        (c.gear[0].rating, c.gear[0].with[0].rating),
        (Some(3), Some(3))
    );
    assert!(c.gear[2].with[0].offline && !c.gear[2].offline);
    assert!(c.gear[3].bonded);

    let read = server.desk().read(None).unwrap();
    let limbs = &read["values"]["cyberlimbs"];
    let test = |limb: &str, [strength, more, agility, faster]: [i32; 4]| {
        json!({
            "limb": limb,
            "strength": strength,
            "strength-dice-change": more,
            "agility": agility,
            "agility-dice-change": faster,
        })
    };
    // The body has 1 in both.
    assert_eq!(limbs[0], test("Full arm, obvious (right)", [3, 2, 7, 6]));
    assert_eq!(limbs[1], test("Both arms", [2, 1, 4, 3]));
    let foci = &read["values"]["foci"];
    // This one isn't Awakened, so none may be bonded.
    let bonded = [&foci["bonded"], &foci["bonded-max"]];
    assert_eq!(bonded, [&json!(1), &json!(0)]);
    let [qi, fire] = [&foci["foci"][0], &foci["foci"][1]];
    assert_eq!(
        fire,
        &json!({
            "place": [3], "focus": "Summoning focus (Spirits of Fire)", "force": 1, "quantity": 1,
            "bonded": true, "active": true, "does": "+1 die to summon Spirits of Fire",
        })
    );
    assert_eq!([&qi["place"], &qi["active"]], [&json!([4]), &json!(false)]);
    let pistols = &read["values"]["skills"][0];
    assert_eq!(
        (&pistols["rating"], &pistols["dice"]["total"]),
        (&json!(4), &json!(5))
    );
    let knowledge = json!([
        { "skill": "English", "kind": "language", "native": true, "rating": null,
          "dice": null },
        { "skill": "Clubs", "kind": "street", "native": false, "rating": 2,
          "dice": { "total": 3, "base": "Rating 2 + Intuition 1" } },
        { "skill": "Biology", "kind": "academic", "native": false, "rating": 1,
          "dice": { "total": 2, "base": "Rating 1 + Logic 1", "not-in-total": [
            { "when": "Parazoology", "by": 2, "to": "dice", "from": "Biology" },
            { "when": "Whales", "by": 2, "to": "dice", "from": "Biology" }] } },
    ]);
    assert_eq!(read["values"]["knowledge"], knowledge);
}

#[test]
fn the_persona_runs_on_a_device() {
    let server = started();
    let gear = json!([
        { "edit": "buy-gear", "pick": { "id": "device/hermes-ikon" } },
        { "edit": "buy-gear", "pick": { "id": "device/hermes-chariot" } },
        { "edit": "buy-gear", "pick": { "id": "device/trodes" } },
    ]);
    edit(&server, gear, false).unwrap();
    let matrix = || server.desk().read(None).unwrap()["values"]["matrix"].take();
    let count = only(&server.desk()).gear.len();
    let [link, deck, trodes] = [count - 3, count - 2, count - 1];
    let arrange = |place: usize, step: usize| json!([{ "edit": "arrange-deck", "place": [place], "attribute": "firewall", "step": step }]);
    edit(&server, arrange(deck, 0), false).unwrap();
    let attributes = json!({
        "attack": { "total": 2, "base": "Attack 2" },
        "sleaze": { "total": 4, "base": "Sleaze 4" },
        "data-processing": { "total": 4, "base": "Data Processing 4" },
        "firewall": { "total": 5, "base": "Firewall 5" },
    });
    assert_eq!(matrix()["attributes"], attributes);
    let initiative = |total| json!({ "total": total, "base": "Data Processing 4 + Intuition 1" });
    let vr = json!({
        "modes": [
            { "mode": "cold-sim", "initiative": initiative("5 + 3D6"), "matrix-action-dice": 0 },
            { "mode": "hot-sim", "initiative": initiative("5 + 4D6"), "matrix-action-dice": 2 },
        ],
        "lacks-neural-interface": false,
        "lacks-sim-module": false,
    });
    assert_eq!(matrix()["virtual-reality"], vr);
    assert_eq!(matrix()["place"], json!([deck]));
    assert_eq!(matrix()["matrix-monitor"], 9);
    assert!(edit(&server, arrange(link, 0), false).is_err());
    assert!(edit(&server, arrange(deck, 4), false).is_err());

    let overclock = json!([{ "edit": "overclock-deck", "place": [deck], "attribute": "sleaze" }]);
    assert!(edit(&server, overclock.clone(), false).is_err());
    let quality = json!([
        { "edit": "allow-book", "id": "book/rf", "on": true },
        { "edit": "add-quality", "pick": { "id": "quality/overclocker" } },
    ]);
    edit(&server, quality, false).unwrap();
    edit(&server, overclock, false).unwrap();
    assert_eq!(matrix()["attributes"]["sleaze"]["total"], 5);
    let none = json!([{ "edit": "overclock-deck", "place": [deck], "attribute": null }]);
    edit(&server, none, false).unwrap();
    assert_eq!(matrix()["attributes"]["sleaze"]["total"], 4);

    let program =
        |id| json!([{ "edit": "buy-gear", "pick": { "id": id, "rating": null }, "into": [deck] }]);
    edit(&server, program("software/encryption"), false).unwrap();
    let encrypted = json!({ "total": 6, "base": "Firewall 5",
        "in-total": [{ "by": 1, "from": "Encryption (Hermes Chariot)" }] });
    assert_eq!(matrix()["attributes"]["firewall"], encrypted);
    assert_eq!(matrix()["programs-running"], 1);
    assert_eq!(matrix()["programs-max"], 2);
    let again = edit(&server, program("software/encryption"), false).unwrap_err();
    assert!(again.contains("Only one goes in"), "{again}");

    let run = |place: usize| json!([{ "edit": "run-persona", "place": [place] }]);
    edit(&server, run(link), false).unwrap();
    assert_eq!(matrix()["attributes"]["attack"], Value::Null);
    let vr = json!({ "modes": [], "lacks-neural-interface": false, "lacks-sim-module": true });
    assert_eq!(matrix()["virtual-reality"], vr);
    assert!(edit(&server, run(trodes), false).is_err());
    edit(&server, json!([{ "edit": "run-persona" }]), false).unwrap();
    assert_eq!(matrix()["place"], json!([deck]));
}

#[test]
fn a_control_rig_tells_what_jumping_in_gives() {
    let server = started();
    let values = || server.desk().read(None).unwrap()["values"].take();
    assert_eq!(values()["jumped-in"], Value::Null);
    let gear = json!([
        { "edit": "buy-gear", "pick": { "id": "cyber/control-rig", "rating": 1 } },
        { "edit": "buy-gear", "pick": { "id": "device/hermes-ikon" } },
        { "edit": "buy-gear", "pick": { "id": "drone/mct-fly-spy" } },
        { "edit": "buy-gear", "pick": { "id": "vehicle/ford-americar" } },
    ]);
    edit(&server, gear, false).unwrap();
    let values = values();
    let way = |mode, initiative, base, dice| {
        json!({ "mode": mode, "initiative": { "total": initiative, "base": base },
            "vehicle-action-dice": dice })
    };
    let expected = json!({
        "by-cable": way("hot-sim", "2 + 4D6", "Reaction 1 + Intuition 1", 2),
        // The rig's own sim module has no hot-sim.
        "over-the-matrix": [way("cold-sim", "6 + 3D6", "Data Processing 5 + Intuition 1", 0)],
    });
    assert_eq!(values["jumped-in"], expected);
    let vehicles = values["vehicles"].as_array().unwrap();
    let rigged: Vec<_> = vehicles.iter().map(|v| &v["rigger-interface"]).collect();
    assert_eq!(rigged, [&json!(false), &json!(true)]);
}

#[test]
fn tests_come_with_what_is_in_their_totals_and_what_is_not() {
    let server = started();
    let quality = |id: &str| json!({ "edit": "add-quality", "pick": { "id": id } });
    let edits = [
        "quality/analytical-mind",
        "quality/guts",
        "quality/toughness",
    ]
    .map(quality);
    let edits = json!(edits);
    edit(&server, edits, false).unwrap();
    let values = server.desk().read(None).unwrap()["values"].take();
    let test = |name: &str| {
        let tests = values["tests"].as_array().unwrap();
        tests.iter().find(|t| t["test"] == name).cloned()
    };
    let resisted = json!({ "total": 2, "base": "Body 1 + Armor 0",
        "in-total": [{ "by": 1, "from": "Toughness" }] });
    assert_eq!(test("Damage Resistance").unwrap()["dice"], resisted);
    let clues = &test("Memory").unwrap()["dice"]["not-in-total"][0];
    let shown = ["by", "to", "from"].map(|key| clues[key].clone());
    assert_eq!(json!(shown), json!([2, "dice", "Analytical Mind"]));
    assert!(clues["when"].is_string());
    let fear = &values["situational"][0];
    assert_eq!((&fear["by"], &fear["from"]), (&json!(2), &json!("Guts")));
    assert_eq!(test("Composure").unwrap()["dice"].get("not-in-total"), None);
    assert_eq!(test("Surprise").unwrap()["threshold"], 3);
    assert_eq!(test("Drain"), None);
}

#[test]
fn limits_and_monitors_come_with_what_they_are_made_of() {
    let server = started();
    let edits = json!([{ "edit": "buy-gear", "pick": { "id": "armor/armor-jacket" } }]);
    edit(&server, edits, false).unwrap();
    let derived = server.desk().read(None).unwrap()["values"]["derived"].take();
    let limit =
        json!({ "total": 2, "base": "(2 × Strength 1 + Body 1 + Reaction 1) / 3, rounded up" });
    assert_eq!(derived["physical-limit"], limit);
    let monitor = json!({ "total": 9, "base": "8 + Body 1 / 2, rounded up" });
    assert_eq!(derived["physical-monitor"], monitor);
    assert_eq!(
        derived["armor"],
        json!({ "total": 12, "base": "Worn armor 12" })
    );
    assert_eq!(derived["reach"], json!({ "total": 0 }));
    assert_eq!(derived["astral-initiative"], Value::Null);
    assert_eq!(derived["walk"], 2);
    let mut values = derived.as_object().unwrap().iter();
    let unknown = values.find(|(_, v)| v.get("total").is_some_and(Value::is_null));
    assert_eq!(unknown, None);
}

/// Else an agent would add it twice.
#[test]
fn a_pool_leaves_out_what_the_damage_has() {
    let server = started();
    let edits = json!([
        { "edit": "set-priority", "column": "magic", "letter": "B" },
        { "edit": "set-magic-type", "id": "magic-type/adept" },
        { "edit": "set-skill", "id": "skill/unarmed-combat", "rating": 1 },
        { "edit": "add-power", "pick": { "id": "adept-power/critical-strike", "skill": "skill/unarmed-combat" } },
    ]);
    edit(&server, edits, false).unwrap();
    let values = server.desk().read(None).unwrap()["values"].take();
    let unarmed = &values["unarmed"][0];
    assert_eq!(unarmed["damage"], 2);
    assert_eq!(unarmed["dice"].get("not-in-total"), None);
    let skills = values["skills"].as_array().unwrap();
    let skill = skills.iter().find(|s| s["skill"] == "Unarmed Combat");
    assert_eq!(skill.unwrap()["dice"]["not-in-total"][0]["to"], "damage");
}

#[test]
fn technomancers_have_resonance_values() {
    let server = started();
    let resonance = || server.desk().read(None).unwrap()["values"]["resonance"].take();
    assert_eq!(resonance(), Value::Null);
    let techno = json!([
        { "edit": "set-priority", "column": "magic", "letter": "B" },
        { "edit": "set-magic-type", "id": "magic-type/technomancer" },
        { "edit": "set-attribute", "attribute": "resonance", "rating": 4 },
        { "edit": "set-skill", "id": "skill/software", "rating": 3 },
    ]);
    edit(&server, techno, false).unwrap();
    let values = resonance();
    let read = server.desk().read(None).unwrap();
    let tests = read["values"]["tests"].as_array().unwrap();
    let fading = tests.iter().find(|t| t["test"] == "Fading").unwrap();
    let willpower = only(&server.desk()).attributes[&persona_sr5_core::rules::Attribute::Willpower];
    assert_eq!(fading["dice"]["total"], 4 + willpower);
    let actions = values["actions"].as_array().unwrap();
    let action = |id: &str| actions.iter().find(|a| a["action"] == id).unwrap();
    let thread = action("resonance-action/thread-complex-form");
    assert_eq!(
        [&thread["dice"]["total"], &thread["limit"]],
        [&json!(7), &Value::Null]
    );
    assert!(action("resonance-action/kill-complex-form")["limit"]["total"].is_u64());
}

#[test]
fn a_test_tells_its_limit() {
    let server = started();
    let edits = json!([
        { "edit": "set-priority", "column": "magic", "letter": "B" },
        { "edit": "set-magic-type", "id": "magic-type/adept" },
        { "edit": "add-power", "pick": { "id": "adept-power/wall-running" } },
    ]);
    edit(&server, edits, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let tests = read["values"]["tests"].as_array().unwrap();
    let limit = |name: &str| &tests.iter().find(|t| t["test"] == name).unwrap()["limit"];
    let magic = only(&server.desk()).attributes[&persona_sr5_core::rules::Attribute::Magic];
    assert_eq!(limit("Wall Running"), magic);
    assert!(limit("Memory").is_null());
}

#[test]
fn gear_is_slaved_to_the_commlink() {
    let server = started();
    let gear = json!([
        { "edit": "buy-gear", "pick": { "id": "weapon/ares-predator-v" } },
        { "edit": "buy-gear", "pick": { "id": "weapon/club" } },
    ]);
    edit(&server, gear, false).unwrap();
    let count = only(&server.desk()).gear.len();
    let [gun, club] = [count - 2, count - 1];
    let slave = |item: usize| json!([{ "edit": "slave-gear", "item": item, "on": true }]);
    let refused = |item| edit(&server, slave(item), false).unwrap_err();
    assert!(refused(gun).contains("no other device"));
    assert!(refused(club).contains("no device"));
    let link = json!([{ "edit": "buy-gear", "pick": { "id": "device/hermes-ikon" } }]);
    edit(&server, link, false).unwrap();
    edit(&server, slave(gun), false).unwrap();
    let network = server.desk().read(None).unwrap()["values"]["network"].take();
    assert_eq!(
        [&network["slaves"], &network["slaves-max"]],
        [&json!(1), &json!(15)]
    );
    let devices = network["devices"].as_array().unwrap();
    let device = devices.iter().find(|d| d["item"] == gun).unwrap();
    assert_eq!(device["slave-of"], network["master"]);
    assert_eq!(device["defense"]["firewall"], 2);
    assert_eq!(device["defense"]["firewall-to-defend"], 5);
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
    let gear = json!({ "id": "identity/fake-sin", "rating": 4, "quantity": 255, "detail": { "custom": "x" },
        "price": u32::MAX, "with": [{ "id": "identity/fake-license", "rating": 255, "quantity": 255 }] });
    let absurd = json!({
        "name": "", "metatype": "metatype/human",
        "creation": { "method": "priority", "priorities": letters },
        "magic": { "type": "magic-type/mystic-adept", "power-points": 255, "swapped-spells": 255,
            "power": [{ "id": "adept-power/improved-reflexes", "level": 255 }] },
        "attributes": attributes, "attribute-points": attributes,
        "skill-groups": { "skill-group/firearms": 255 },
        "skill": [{ "id": "skill/pistols", "rating": 255, "points": 255,
            "specialization-points": 255 }],
        "gear-karma": 255,
        "knowledge": [{ "name": { "custom": "" }, "kind": "street", "rating": 255, "points": 255 }],
        "contact": [{ "name": "", "connection": 255, "loyalty": 255 }],
        "quality": [{ "id": "quality/toughness", "rating": 255 }],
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
        let answer = server.desk().change(None, false, |_, c| {
            *c = character;
            Ok(())
        });
        assert_ne!(answer.unwrap()["problems"]["errors"], json!([]));
        server.desk().read(None).unwrap();
        // Edits start from what is there.
        let edits = json!([
            { "edit": "set-metatype", "id": "metatype/troll" },
            { "edit": "set-magic-type", "id": "magic-type/adept" },
            { "edit": "set-method", "method": "point-buy" },
            { "edit": "set-method", "method": "sum-to-ten" },
        ]);
        edit(&server, edits, false).unwrap();
    }
}

/// Each edit is refused, and says why.
fn refused(server: &Server, edits: Value) {
    for one in edits.as_array().unwrap() {
        let answer = edit(server, json!([one]), true);
        assert!(answer.is_err(), "{one} was made");
    }
}

#[test]
fn a_portrait_is_set_from_a_file_and_only_told_of() {
    let server = started();
    let logo = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../persona-sr5/assets/logo.png"
    );
    let set = |file: Value| json!([{ "edit": "set-portrait", "file": file }]);
    let answer = edit(&server, set(json!(logo)), false).unwrap();
    assert_eq!(answer["changes"], json!(["Portrait: changed"]));
    let read = server.desk().read(None).unwrap();
    assert_eq!(read["has-portrait"], json!(true));
    assert_eq!(read["character"].get("portrait"), None);
    // The document without it doesn't take it away.
    let mut document = read["character"].clone();
    document["name"] = json!("Ann");
    let document = serde_json::from_value(document).unwrap();
    let revision = read["revision"].as_str().unwrap();
    server
        .desk()
        .replace(None, revision, false, document)
        .unwrap();
    let c = only(&server.desk());
    assert_eq!((&*c.name, c.portrait.is_some()), ("Ann", true));
    let missing = edit(&server, set(json!("none.png")), false);
    assert!(missing.unwrap_err().contains("none.png"));
    edit(&server, set(Value::Null), false).unwrap();
    assert_eq!(only(&server.desk()).portrait, None);
}

#[test]
fn edits_of_the_basics() {
    let server = started();
    let edits = json!([
        { "edit": "set-name", "name": "Ann" },
        { "edit": "set-look", "look": "hair", "text": "green" },
        { "edit": "set-look", "look": "eyes", "text": "brown" },
        { "edit": "set-look", "look": "eyes", "text": "" },
        { "edit": "set-description", "text": "Loud." },
        { "edit": "set-background", "text": "Born.\nRaised." },
        { "edit": "set-level", "level": "street" },
        { "edit": "allow-book", "id": "book/rf", "on": true },
        { "edit": "set-rule-option", "id": "option/uncouth-points", "choice": "karma-only" },
        { "edit": "set-gear-karma", "karma": 2 },
        { "edit": "add-contact", "name": "Fixer", "connection": 3, "loyalty": 2 },
        { "edit": "add-contact", "name": "Bartender", "connection": 1, "loyalty": 1, "notes": "Hums" },
        { "edit": "add-contact", "role": "contact-role/fixer", "connection": 1, "loyalty": 1 },
        { "edit": "add-contact", "role": { "custom": "Priest" }, "name": "Al",
          "connection": 1, "loyalty": 1 },
        { "edit": "set-contact", "contact": 1, "loyalty": 4 },
        { "edit": "set-contact", "contact": 2, "name": "Quill", "notes": "Owes me" },
        { "edit": "set-contact", "contact": 3, "role": { "custom": "" } },
        { "edit": "remove-contact", "contact": 0 },
        { "edit": "set-skill", "id": "skill/pistols", "rating": 2,
          "specializations": ["revolvers"], "specialization-points": 0 },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    assert_eq!((c.name.as_str(), c.gear_karma), ("Ann", 2));
    assert_eq!(json!(c.looks), json!({ "hair": "green" }));
    assert_eq!(
        (&*c.description, &*c.background),
        ("Loud.", "Born.\nRaised.")
    );
    assert_eq!(c.creation.level(), Some(Level::Street));
    assert!(c.rules.allows("book/rf"));
    assert_eq!(c.rules.choices["option/uncouth-points"], "karma-only");
    let contacts = json!([
        { "name": "Bartender", "connection": 1, "loyalty": 4, "notes": "Hums" },
        { "role": "contact-role/fixer", "name": "Quill", "connection": 1, "loyalty": 1,
          "notes": "Owes me" },
        { "name": "Al", "connection": 1, "loyalty": 1 },
    ]);
    assert_eq!(json!(c.contacts), contacts);
    assert_eq!(c.skills[0].specialization_points, 0);
    refused(
        &server,
        json!([
            { "edit": "allow-book", "id": "book/sr5", "on": false },
            { "edit": "allow-book", "id": "book/nope", "on": true },
            { "edit": "set-rule-option", "id": "option/uncouth-points", "choice": "nope" },
            { "edit": "set-gear-karma", "karma": 200 },
            { "edit": "set-contact", "contact": 0, "connection": 4 },
            { "edit": "set-contact", "contact": 0, "role": "contact-role/nope" },
            { "edit": "add-contact", "role": "Fixer", "connection": 1, "loyalty": 1 },
            { "edit": "remove-contact", "contact": 3 },
            { "edit": "set-skill", "id": "skill/pistols", "specialization-points": 2 },
        ]),
    );

    let edits = json!([{ "edit": "set-method", "method": "point-buy" }]);
    edit(&server, edits, false).unwrap();
    let edits = json!([{ "edit": "set-level", "level": "prime" }]);
    refused(&server, edits);
}

#[test]
fn organizations_and_ties_of_contacts() {
    let server = started();
    let edits = json!([
        { "edit": "allow-book", "id": "book/rf", "on": true },
        { "edit": "add-contact", "name": "Mum", "connection": 2, "loyalty": 4 },
        { "edit": "set-contact", "contact": 0, "family": true, "service": "support" },
        { "edit": "add-organization", "organization": "organization/street-gang", "name": "Halloweeners" },
        { "edit": "set-contact", "contact": 1, "service": "legwork" },
        { "edit": "add-organization", "organization": { "custom": "Draco Foundation" }, "karma": 9 },
        { "edit": "set-contact", "contact": 2, "connection": 2 },
    ]);
    edit(&server, edits, false).unwrap();
    let contacts = json!([
        { "name": "Mum", "connection": 2, "loyalty": 4, "service": "support", "family": true },
        { "name": "Halloweeners", "connection": 1, "loyalty": 1, "service": "legwork",
          "organization": "organization/street-gang" },
        { "connection": 2, "loyalty": 1, "organization": { "custom": "Draco Foundation" },
          "organization-karma": 9 },
    ]);
    assert_eq!(json!(only(&server.desk()).contacts), contacts);
    refused(
        &server,
        json!([
            // 2 + 4 + 1 for family is the most.
            { "edit": "set-contact", "contact": 0, "blackmail": true },
            { "edit": "set-contact", "contact": 1, "connection": 2 },
            { "edit": "set-contact", "contact": 1, "loyalty": 2 },
            { "edit": "set-contact", "contact": 1, "family": true },
            { "edit": "set-contact", "contact": 1, "service": "swag" },
            { "edit": "set-contact", "contact": 1, "role": "contact-role/fixer" },
            { "edit": "add-organization", "organization": "organization/crime-syndicate" },
            { "edit": "add-organization", "organization": "organization/nope" },
            { "edit": "add-organization", "organization": "organization/street-gang", "karma": 2 },
            { "edit": "add-organization", "organization": { "custom": "" }, "karma": 2 },
        ]),
    );
}

#[test]
fn equal_skills_of_a_point_buy_character_are_a_group() {
    let server = started();
    let rate = |id: &str, rating| json!({ "edit": "set-skill", "id": id, "rating": rating });
    let edits = json!([
        { "edit": "set-method", "method": "point-buy" },
        rate("skill/running", 3),
        rate("skill/gymnastics", 3),
        rate("skill/swimming", 3),
        rate("skill/swimming", 2),
        { "edit": "set-skill-group", "id": "skill-group/athletics", "rating": 3 },
    ]);
    let answer = edit(&server, edits, false).unwrap();
    let changes = answer["changes"].as_array().unwrap();
    assert!(changes.contains(&json!("Skill groups: Athletics 0 → 3")));
    let c = only(&server.desk());
    assert_eq!(json!(c.skill_groups), json!({ "skill-group/athletics": 3 }));
    assert!(c.skills.is_empty());

    // So are those of a document that lists them one by one.
    let mut single = c.clone();
    single.skill_groups.clear();
    for id in ["skill/running", "skill/gymnastics", "skill/swimming"] {
        single.skills.push(SkillPick {
            id: id.into(),
            rating: 3,
            ..Default::default()
        });
    }
    let mut desk = server.desk();
    let seen = revision(&desk, None);
    let answer = desk.replace(None, &seen, false, single).unwrap();
    assert_eq!(answer["changes"], json!([]));
    assert_eq!(answer["revision"], json!(seen));
}

#[test]
fn edits_of_spells_forms_and_powers() {
    let server = started();
    let stream = json!({ "id": "spell/acid-stream" });
    let life = json!({ "id": "spell/detect-life-form", "detail": "elves" });
    let curse = json!({ "id": "ritual/curse" });
    let edits = json!([
        { "edit": "set-magic-type", "id": "magic-type/magician" },
        { "edit": "learn-spell", "pick": stream },
        { "edit": "learn-spell", "pick": life },
        { "edit": "learn-preparation", "pick": stream },
        { "edit": "learn-ritual", "pick": curse },
    ]);
    edit(&server, edits, false).unwrap();
    refused(
        &server,
        json!([
            { "edit": "learn-spell", "pick": stream },
            { "edit": "learn-spell", "pick": { "id": "spell/nope" } },
            { "edit": "learn-spell", "pick": { "id": "spell/detect-life-form" } },
            { "edit": "forget-preparation", "pick": life },
            { "edit": "set-power-points", "points": 1 },
            { "edit": "set-swapped-spells", "spells": 100 },
        ]),
    );
    let edits = json!([
        { "edit": "forget-spell", "pick": stream },
        { "edit": "forget-preparation", "pick": stream },
        { "edit": "forget-ritual", "pick": curse },
    ]);
    edit(&server, edits, false).unwrap();
    let magic = only(&server.desk()).magic.unwrap();
    assert_eq!(json!(magic.spells), json!([life]));
    assert!(magic.preparations.is_empty() && magic.rituals.is_empty());

    // A mentor's own choices.
    let edits = json!([
        { "edit": "set-mentor", "id": "mentor/oak" },
        { "edit": "set-mentor-advantage", "advantage": "air" },
    ]);
    edit(&server, edits, false).unwrap();
    let edits = json!([{ "edit": "set-mentor-advantage", "advantage": "health" }]);
    refused(&server, edits);
    let edits = json!([
        { "edit": "set-mentor", "id": "mentor/giraffe" },
        { "edit": "set-mentor-advantage", "advantage": "assensing" },
    ]);
    edit(&server, edits, false).unwrap();
    let edits = json!([
        { "edit": "set-mentor", "id": "mentor/cat" },
        { "edit": "set-mentor-skill", "skill": "skill/sneaking" },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    assert_eq!(c.qualities[0].skill.as_deref(), Some("skill/sneaking"));

    let form = json!({
        "id": "complex-form/diffusion-of-matrix-attribute",
        "matrix-attribute": "firewall",
    });
    let edits = json!([
        { "edit": "set-mentor" },
        { "edit": "set-magic-type", "id": "magic-type/technomancer" },
        { "edit": "learn-complex-form", "pick": form },
    ]);
    edit(&server, edits, false).unwrap();
    let forms = only(&server.desk()).magic.unwrap().complex_forms;
    assert_eq!(json!(forms), json!([form]));
    let edits = json!([
        { "edit": "forget-complex-form", "pick": form },
        { "edit": "register-sprite", "pick": { "id": "sprite/crack", "tasks": 1 } },
        { "edit": "register-sprite", "pick": { "id": "sprite/fault", "tasks": 2 } },
        { "edit": "set-sprite-tasks", "sprite": 0, "tasks": 3 },
        { "edit": "remove-sprite", "sprite": 1 },
    ]);
    edit(&server, edits, false).unwrap();
    let sprites = only(&server.desk()).magic.unwrap().sprites;
    let left = json!([{ "id": "sprite/crack", "tasks": 3 }]);
    assert_eq!(json!(sprites), left);
    refused(
        &server,
        json!([
            { "edit": "register-sprite", "pick": { "id": "sprite/nope", "tasks": 1 } },
            { "edit": "set-sprite-tasks", "sprite": 0, "tasks": 0 },
            { "edit": "remove-sprite", "sprite": 1 },
        ]),
    );

    let sense = json!({ "id": "adept-power/combat-sense", "level": 1 });
    let edits = json!([
        { "edit": "set-priority", "column": "magic", "letter": "A" },
        { "edit": "set-magic-type", "id": "magic-type/mystic-adept" },
        { "edit": "set-power-points", "points": 3 },
        { "edit": "add-power", "pick": sense },
        { "edit": "add-power", "pick": { "id": "adept-power/astral-perception" } },
        { "edit": "set-power", "power": 0, "level": 2 },
        { "edit": "remove-power", "power": 1 },
    ]);
    edit(&server, edits, false).unwrap();
    let magic = only(&server.desk()).magic.unwrap();
    assert_eq!((magic.power_points, magic.powers.len()), (Some(3), 1));
    assert_eq!(magic.powers[0].level, Some(2));
    refused(
        &server,
        json!([
            { "edit": "set-power", "power": 0, "level": 100 },
            // No Way to discount it.
            { "edit": "set-power", "power": 0, "way": true },
            { "edit": "remove-power", "power": 1 },
        ]),
    );
}

#[test]
fn edits_of_qualities_and_drakes() {
    let server = started();
    let addiction = |detail: &str| {
        json!({ "id": "quality/addiction", "detail": { "custom": detail }, "dependency": "physiological",
            "parts": { "severity": "mild" } })
    };
    let pain = |rating: u8| json!({ "id": "quality/high-pain-tolerance", "rating": rating });
    let edits = json!([
        { "edit": "add-quality", "pick": pain(1) },
        { "edit": "add-quality", "pick": addiction("a") },
        { "edit": "add-quality", "pick": addiction("b") },
        { "edit": "set-quality", "quality": 0, "pick": pain(3) },
    ]);
    edit(&server, edits, false).unwrap();
    refused(
        &server,
        json!([
            { "edit": "set-quality", "quality": 0, "pick": pain(9) },
            { "edit": "set-quality", "quality": 1, "pick": pain(1) },
            { "edit": "set-quality", "quality": 1, "pick": addiction("b") },
            { "edit": "remove-quality", "id": "quality/addiction" },
            { "edit": "remove-quality", "id": "quality/addiction", "quality": 0 },
            { "edit": "set-drake-owed", "karma": 1 },
        ]),
    );
    let edits = json!([
        { "edit": "remove-quality", "id": "quality/addiction", "quality": 1 },
        { "edit": "allow-book", "id": "book/hs", "on": true },
        { "edit": "set-drake", "id": "quality/drake" },
        { "edit": "set-drake-type", "id": "drake-type/eastern" },
        { "edit": "set-drake-owed", "karma": 5 },
        { "edit": "set-drake-power", "id": "drake-power/fangs", "times": 1 },
        { "edit": "set-drake-power", "id": "drake-power/tail", "times": 1 },
        { "edit": "set-drake-power", "id": "drake-power/tail", "times": 0 },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    assert_eq!(c.qualities[0].rating, Some(3));
    assert_eq!(c.qualities[1].detail, Some(Picked::custom("b")));
    let drake = c.qualities.last().unwrap();
    assert_eq!(drake.owed, 5);
    assert_eq!(json!(drake.drake_powers), json!({ "drake-power/fangs": 1 }));
    refused(
        &server,
        json!([
            { "edit": "set-drake-power", "id": "drake-power/claws", "times": 1 },
            { "edit": "set-drake-power", "id": "drake-power/fangs", "times": 2 },
            { "edit": "set-drake-element", "id": "element/nope" },
            { "edit": "set-drake-owed", "karma": 255 },
        ]),
    );
}

#[test]
fn qualities_and_mentors_say_what_they_do() {
    let server = started();
    let edits = json!([
        { "edit": "set-magic-type", "id": "magic-type/adept" },
        { "edit": "add-quality", "pick": { "id": "quality/exceptional-attribute", "attribute": "agility" } },
        { "edit": "set-mentor", "id": "mentor/eagle" },
    ]);
    edit(&server, edits, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let qualities = &read["values"]["qualities"];
    // The Allergy comes with the mentor.
    assert_eq!(qualities[0]["from"], "Eagle");
    assert_eq!(qualities[1]["quality"], "Exceptional Attribute (Agility)");
    assert_eq!(qualities[1]["does"], json!(["Maximum of Agility +1"]));
    assert_eq!(qualities[2]["mentor"][0], "Advantage: Perception +2 dice");

    let rules = rules_as_written();
    let shown = lookup::show(&rules, "mentor-spirits", &["mentor/cat".into()]).unwrap();
    let does = shown[0]["does"].as_array().unwrap();
    assert!(does.contains(&json!("As magician: Illusion spells +2 dice")));
    assert!(does.contains(&json!("As adept: Light Body (free, level 2)")));
}

#[test]
fn edits_of_what_an_item_is_like() {
    let server = started();
    let apds = json!({ "id": "ammo/apds", "class": "heavy-pistols" });
    let edits = json!([
        { "edit": "buy-gear", "pick": apds },
        { "edit": "set-gear-quantity", "place": [0], "quantity": 4 },
        { "edit": "set-gear-purpose", "place": [0], "class": "assault-rifles" },
        { "edit": "buy-gear", "pick": { "id": "clothing/clothing" } },
        { "edit": "set-gear-price", "place": [1], "price": 500 },
        { "edit": "buy-gear", "pick": { "id": "cyber/cybereyes", "rating": 1 } },
        { "edit": "set-grade", "place": [2], "grade": "alphaware" },
        { "edit": "buy-gear", "pick": { "id": "weapon/ares-alpha" } },
        { "edit": "buy-gear", "pick": { "id": "explosive/flash-bang" } },
        { "edit": "load-weapon", "place": [3], "ammo": 0 },
        { "edit": "load-weapon", "place": [3], "ammo": 4 },
        // Only the grenade launcher.
        { "edit": "load-weapon", "place": [3], "way": 1 },
    ]);
    edit(&server, edits, false).unwrap();
    let gear = only(&server.desk()).gear;
    assert_eq!(gear[0].quantity, 4);
    assert_eq!(json!(gear[0].class), "assault-rifles");
    assert_eq!(gear[1].price, Some(500));
    assert_eq!(json!(gear[2].grade), "alphaware");
    assert_eq!(gear[3].loaded.len(), 1);
    assert_eq!(gear[3].loaded[0].id, "ammo/apds");
    refused(
        &server,
        json!([
            { "edit": "set-gear-quantity", "place": [0], "quantity": 0 },
            { "edit": "set-gear-purpose", "place": [0], "spells": "combat" },
            { "edit": "set-gear-purpose", "place": [0], "model": "weapon/ares-alpha" },
            { "edit": "set-gear-price", "place": [0], "price": 5 },
            { "edit": "set-gear-price", "place": [1], "price": 5_000_000 },
            { "edit": "set-grade", "place": [1], "grade": "alphaware" },
            { "edit": "load-weapon", "place": [3], "ammo": 0, "way": 1 },
        ]),
    );
}

#[test]
fn edits_of_lifestyles() {
    let server = started();
    let edits = json!([
        { "edit": "allow-book", "id": "book/rf", "on": true },
        { "edit": "allow-book", "id": "book/ht", "on": true },
        { "edit": "add-lifestyle", "id": "lifestyle/low" },
        { "edit": "add-lifestyle", "id": "lifestyle/low" },
        { "edit": "set-lifestyle", "lifestyle": 1, "id": "lifestyle/middle", "name": "Loft",
          "months": 3, "people": 2 },
        { "edit": "set-primary-lifestyle", "lifestyle": 1 },
        { "edit": "remove-lifestyle", "lifestyle": 1 },
        { "edit": "raise-lifestyle", "lifestyle": 0, "category": "security", "levels": 1 },
        { "edit": "add-lifestyle-option", "lifestyle": 0, "id": "lifestyle-option/cramped" },
        { "edit": "add-entertainment", "lifestyle": 0, "id": "entertainment/garage-car" },
        { "edit": "add-lifestyle-option", "lifestyle": 0, "entertainment": 0,
          "id": "lifestyle-option/work-area-workplace" },
        { "edit": "add-entertainment", "lifestyle": 0, "id": "entertainment/greenhouse" },
        { "edit": "remove-entertainment", "lifestyle": 0, "entertainment": 1 },
    ]);
    edit(&server, edits, false).unwrap();
    let home = json!([{
        "id": "lifestyle/middle",
        "name": "Loft",
        "months": 3,
        "people": 2,
        "options": ["lifestyle-option/cramped"],
        "raised": { "security": 1 },
        "entertainment": [{
            "id": "entertainment/garage-car",
            "options": ["lifestyle-option/work-area-workplace"],
        }],
    }]);
    assert_eq!(json!(only(&server.desk()).lifestyles), home);
    refused(
        &server,
        json!([
            { "edit": "add-lifestyle", "id": "lifestyle/nope" },
            { "edit": "set-lifestyle", "lifestyle": 0, "months": 0 },
            { "edit": "set-lifestyle", "lifestyle": 0, "months": 100 },
            { "edit": "set-lifestyle", "lifestyle": 0, "rolled": 3 },
            { "edit": "set-primary-lifestyle", "lifestyle": 1 },
            { "edit": "raise-lifestyle", "lifestyle": 0, "category": "security", "levels": 9 },
            { "edit": "add-lifestyle-option", "lifestyle": 0, "id": "lifestyle-option/cramped" },
            { "edit": "remove-lifestyle-option", "lifestyle": 0, "id": "lifestyle-option/thrifty" },
            { "edit": "add-entertainment", "lifestyle": 0, "id": "entertainment/gym",
              "detail": "named" },
            { "edit": "set-entertainment", "lifestyle": 0, "entertainment": 0, "points": 9 },
        ]),
    );
    let edits = json!([
        { "edit": "remove-lifestyle-option", "lifestyle": 0, "id": "lifestyle-option/cramped" },
        { "edit": "set-entertainment", "lifestyle": 0, "entertainment": 0,
          "without-points": true },
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk());
    let home = &c.lifestyles[0];
    assert!(home.options.is_empty() && home.entertainments[0].without_points);
}

#[test]
fn lookups() {
    let server = started();
    let desk = server.desk();
    let (rules, c) = desk.rules(None).unwrap();
    let find = |category: Option<&str>, text: Option<&str>, only_allowed| {
        let search = Search {
            handle: None,
            category: category.map(Into::into),
            text: text.map(Into::into),
            only_allowed,
            offset: 0,
        };
        lookup::search(rules, c, &search)
    };
    assert!(
        find(None, None, false).unwrap()["categories"]
            .to_string()
            .contains("spells")
    );
    assert!(find(Some("nope"), None, false).is_err());
    // By the German name.
    let elves = find(Some("metatypes"), Some("metatype/elf"), false).unwrap();
    assert_eq!(elves["entries"][0]["source"]["book"], "book/sr5");
    let total =
        |only_allowed| find(Some("qualities"), None, only_allowed).unwrap()["total"].clone();
    assert!(total(true).as_u64() < total(false).as_u64());
    assert!(find(Some("books"), Some("forbidden"), true).unwrap()["total"] != 0);

    let show = |category, id: &str| lookup::show(rules, category, &[id.into()]);
    let elf = show("metatypes", "metatype/elf").unwrap();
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
        choices: [("option/uncouth-points".into(), choice.into())].into(),
    };
    Profiles {
        new_characters: Some("Table".into()),
        list: vec![
            profile(
                "Table",
                &["book/rf", "book/sg"],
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
    desk.start("A".into(), vec!["book/fa".into()]).unwrap();
    let c = only(&desk);
    assert_eq!(c.creation.method(), CreationMethod::PointBuy);
    assert!(
        ["book/rf", "book/sg", "book/fa"]
            .iter()
            .all(|b| c.rules.allows(b))
    );

    let set = |name: &str| {
        vec![Edit::SetProfile {
            name: Some(name.into()),
        }]
    };
    let revision = revision(&desk, None);
    assert!(desk.edit(None, &revision, false, &set("Nope")).is_err());
    desk.edit(None, &revision, false, &set("Other")).unwrap();
    assert!(!only(&desk).rules.allows("book/sg"));

    // A file saved before the profile got its book `book/sg`.
    let mut old = c;
    old.rules.books.clear();
    old.rules.profile.as_mut().unwrap().books = vec!["book/rf".into()];
    let path = std::env::temp_dir().join(format!("persona-prof-{}.psr5", std::process::id()));
    std::fs::write(&path, old.to_toml().unwrap()).unwrap();
    desk.close(None, true).unwrap();
    let kept = desk.open(&path, false, true);
    let allows = |desk: &Desk| only(desk).rules.allows("book/sg");
    let kept = (kept.unwrap()["profile-would-change"].clone(), allows(&desk));
    let used = desk.open(&path, true, true).unwrap();
    let used = (used["profile-would-change"].clone(), allows(&desk));
    std::fs::remove_file(&path).ok();
    assert_eq!(kept, (json!(["Street Grimoire: allowed"]), false));
    assert_eq!(used, (Value::Null, true));
}

#[test]
fn an_old_revision_is_refused() {
    let server = started();
    let mut desk = server.desk();
    let seen = &revision(&desk, None);
    let elf = json!([{ "edit": "set-metatype", "id": "metatype/elf" }]);
    let elf: Vec<Edit> = serde_json::from_value(elf).unwrap();
    // A try changes nothing, so its answer names the state there is.
    let tried = desk.edit(None, seen, true, &elf).unwrap();
    assert_eq!(tried["revision"], **seen);
    // Nor is it taken for another character that has the handle now.
    desk.start("B".into(), vec![]).unwrap();
    assert!(desk.edit(Some(2), seen, false, &elf).is_err());

    let changed = desk.edit(Some(1), seen, false, &elf).unwrap();
    assert_eq!(changed["revision"], *revision(&desk, Some(1)));
    assert!(desk.edit(Some(1), seen, false, &elf).is_err());
    let same = desk.rules(Some(1)).unwrap().1.unwrap().clone();
    assert!(desk.replace(Some(1), seen, false, same).is_err());
}

/// The status and the body of the answer to a request with these header lines. Its body comes
/// after its head, as agents may send it: a refusal has to arrive all the same.
fn post(port: u16, headers: &str, body: &Value) -> (u16, String) {
    let body = body.to_string();
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    write!(
        stream,
        "POST /mcp HTTP/1.1\r\nConnection: close\r\nContent-Type: application/json\r\n\
         Accept: application/json, text/event-stream\r\nContent-Length: {}\r\n{headers}\r\n",
        body.len()
    )
    .unwrap();
    std::thread::sleep(Duration::from_millis(20));
    stream.write_all(body.as_bytes()).unwrap();
    let mut answer = String::new();
    stream.read_to_string(&mut answer).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    (head[9..12].parse().unwrap(), body.to_owned())
}

#[test]
fn the_app_is_reached_only_with_the_token_and_not_from_web_pages() {
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let token = new_token().unwrap();
    let (listener, mut calls) = listen(port, &token).unwrap();
    assert!(listen(port, &token).is_err());

    // Stands in for the app, which is in German: one free window, and one with a dialog.
    let app = std::thread::spawn(move || {
        Language::German.use_here();
        let base = Arc::new(rules_as_written());
        let human = Desk::new(base.clone(), || Ok(Profiles::default()))
            .start("A".into(), vec![])
            .unwrap();
        let human: Character = serde_json::from_value(human["character"].clone()).unwrap();
        let mut open = [
            (4, human.clone(), None),
            (7, human, Some("a dialog is open")),
        ];
        while let Some(call) = calls.blocking_recv() {
            let docked = open.iter().map(|(handle, character, busy)| Docked {
                handle: *handle,
                character: character.clone(),
                file: None,
                unsaved: false,
                busy: *busy,
            });
            let after = call.run(&base, || Ok(Profiles::default()), docked.collect());
            for (handle, character) in after {
                open.iter_mut().find(|o| o.0 == handle).unwrap().1 = character;
            }
        }
        open.map(|(_, character, _)| character.metatype)
    });

    let host = format!("Host: 127.0.0.1:{port}\r\n");
    let key = format!("Authorization: Bearer {token}\r\n");
    let list = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let status = |headers: &str| post(port, headers, &list).0;
    assert_eq!(status(&host), 401);
    assert_eq!(status(&format!("{host}Authorization: Bearer \r\n")), 401);
    assert_eq!(
        status(&format!("{host}Authorization: Bearer {token}0\r\n")),
        401
    );
    let page = "Origin: http://example.com\r\n";
    assert_eq!(status(&format!("{host}{key}{page}")), 403);
    assert_eq!(status(&format!("Host: example.com\r\n{key}")), 403);
    let (ok, tools) = post(port, &format!("{host}{key}"), &list);
    assert_eq!(ok, 200, "{tools}");
    assert!(tools.contains("edit_character") && !tools.contains("save_character"));

    let call = |tool: &str, args: Value| -> Value {
        let params = json!({ "name": tool, "arguments": args });
        let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": params });
        let (_, answer) = post(port, &format!("{host}{key}"), &call);
        serde_json::from_str::<Value>(&answer).unwrap()["result"].take()
    };
    let read = call("read_character", json!({ "handle": 4 }));
    let read: Value = serde_json::from_str(read["content"][0]["text"].as_str().unwrap()).unwrap();
    let search = json!({ "handle": 4, "category": "metatypes", "text": "zwerg" });
    let found = call("search_rules", search)["content"][0]["text"].to_string();
    assert!(
        found.contains("Dwarf") && !found.contains("Zwerg"),
        "{found}"
    );
    // Both windows have the same character.
    let elf = |handle: u32| {
        let edits = json!([{ "edit": "set-metatype", "id": "metatype/elf" }]);
        let args = json!({ "handle": handle, "revision": read["revision"], "edits": edits });
        call("edit_character", args)["isError"] == true
    };
    assert_eq!([4, 7, 5].map(elf), [false, true, true]);

    // Dropping it ends the calls and frees the port.
    drop(listener);
    assert_eq!(app.join().unwrap(), ["metatype/elf", "metatype/human"]);
    listen(port, &token).unwrap();
}

#[test]
fn an_agent_submerges_the_character() {
    let server = started();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let finished = Character::parse(finished).unwrap();
    let seen = revision(&server.desk(), None);
    server.desk().replace(None, &seen, false, finished).unwrap();
    let technomancer = json!([
        { "edit": "set-skill", "id": "skill/perception", "rating": 0 },
        { "edit": "set-skill", "id": "skill/gunnery", "rating": 0 },
        { "edit": "set-magic-type", "id": "magic-type/technomancer" },
        { "edit": "set-attribute", "attribute": "resonance", "rating": 3 },
    ]);
    edit(&server, technomancer, false).unwrap();
    let submerge = |echo: &str| json!({ "edit": "submerge", "echo": format!("echo/{echo}") });
    // Not at creation, unless a rule option allows it.
    refused(&server, json!([submerge("overclocking")]));
    let option = json!([
        { "edit": "set-rule-option", "id": "option/initiation-at-creation", "choice": "any-level" },
    ]);
    edit(&server, option, false).unwrap();
    edit(&server, json!([submerge("mind-over-machine")]), false).unwrap();
    let twice = json!([submerge("overclocking"), submerge("overclocking")]);
    let error = edit(&server, twice, true).unwrap_err();
    assert!(error.contains("or not again"), "{error}");
    // No metamagics, and no schooling.
    for wrong in [
        json!([{ "edit": "submerge", "echo": "metamagic/masking" }]),
        json!([{ "edit": "submerge", "echo": "echo/nope" }]),
        json!([{ "edit": "set-initiation", "grade": 1, "schooling": true }]),
    ] {
        refused(&server, wrong);
    }
    let jumped_in = server.desk().read(None).unwrap()["values"]["jumped-in"].take();
    assert_eq!(jumped_in["over-the-matrix"][0]["mode"], "hot-sim");
    // What makes it cheaper, at once and later: 10 % and 20 % off 16 Karma.
    let cheaper = json!([
        { "edit": "submerge", "echo": "echo/overclocking", "group": true, "task": true },
        { "edit": "set-initiation", "grade": 1, "group": true, "ordeal": true },
    ]);
    edit(&server, cheaper, false).unwrap();
    let read = server.desk().read(None).unwrap().to_string();
    assert_eq!(read.matches("ordeal").count(), 2);
    edit(&server, json!([{ "edit": "take-back-initiation" }]), false).unwrap();
}

#[test]
fn an_agent_initiates_the_character() {
    let server = started();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let finished = Character::parse(finished).unwrap();
    let seen = revision(&server.desk(), None);
    server.desk().replace(None, &seen, false, finished).unwrap();
    let magician = json!([
        { "edit": "set-skill", "id": "skill/perception", "rating": 0 },
        { "edit": "set-skill", "id": "skill/gunnery", "rating": 0 },
        { "edit": "set-magic-type", "id": "magic-type/magician" },
        { "edit": "set-tradition", "id": "tradition/hermetic" },
        { "edit": "set-attribute", "attribute": "magic", "rating": 2 },
    ]);
    edit(&server, magician, false).unwrap();
    let centering = json!({ "edit": "initiate", "metamagic": "metamagic/centering" });
    // Not at creation.
    refused(&server, json!([centering]));
    // Unless a rule option allows it; then the grade is there to stay.
    let option = json!([
        { "edit": "set-rule-option", "id": "option/initiation-at-creation", "choice": "any-level" },
    ]);
    edit(&server, option, false).unwrap();
    // An enhancement needs its power, its Way and a grade.
    let mut adept = vec![
        json!({ "edit": "allow-book", "id": "book/sg", "on": true }),
        json!({ "edit": "set-magic-type", "id": "magic-type/adept" }),
        json!({ "edit": "set-way", "id": "quality/athletes-way" }),
        json!({ "edit": "add-power", "pick": { "id": "adept-power/light-body", "level": 1 } }),
        json!({ "edit": "learn-enhancement", "id": "enhancement/air-walking" }),
    ];
    let error = edit(&server, json!(adept), true).unwrap_err();
    assert!(error.contains("can't learn `enhancement/"), "{error}");
    adept.insert(
        4,
        json!({ "edit": "initiate", "metamagic": "metamagic/masking" }),
    );
    edit(&server, json!(adept), true).unwrap();
    adept.push(json!({ "edit": "forget-enhancement", "id": "enhancement/air-walking" }));
    edit(&server, json!(adept), true).unwrap();
    let mut allowed = vec![centering.clone()];
    allowed.push(json!({ "edit": "take-back-initiation" }));
    edit(&server, json!(allowed), true).unwrap();
    allowed.insert(1, json!({ "edit": "start-career" }));
    let error = edit(&server, json!(allowed), true).unwrap_err();
    assert!(error.contains("those from creation"), "{error}");
    let start = json!([
        { "edit": "start-career" },
        { "edit": "add-reward", "note": "Run", "karma": 50, "nuyen": 20000 },
    ]);
    edit(&server, start, false).unwrap();

    let schooled = json!([
        { "edit": "initiate", "metamagic": "metamagic/centering", "ordeal": true, "schooling": true },
    ]);
    let answer = edit(&server, schooled, false).unwrap();
    let logged = json!("Logged: Initiate grade 1: Centering (-11 Karma, -10000 nuyen)");
    let changes = answer["changes"].as_array().unwrap();
    assert!(changes.contains(&logged), "{changes:?}");
    assert_eq!(answer["budgets"]["karma"]["spent"], 11);
    refused(
        &server,
        json!([
            centering,
            { "edit": "initiate", "metamagic": "metamagic/power-point" },
            { "edit": "initiate", "metamagic": "metamagic/nope" },
            { "edit": "set-initiation", "grade": 0, "group": true },
            { "edit": "set-initiation", "grade": 2, "group": true },
        ]),
    );
    // Only from the allowed books, and with what it needs.
    let cleansing = json!([{ "edit": "initiate", "metamagic": "metamagic/cleansing" }]);
    refused(&server, cleansing.clone());
    let grimoire = json!([{ "edit": "allow-book", "id": "book/sg", "on": true }]);
    edit(&server, grimoire, false).unwrap();
    edit(&server, cleansing, true).unwrap();
    // An art gives its first ritual, and the others can be learned after it.
    let line = json!({ "edit": "learn-ritual", "pick": { "id": "ritual/aspect-mana-line" } });
    let sight = json!({ "edit": "learn-ritual", "pick": { "id": "ritual/ley-sight" } });
    let geomancy = json!({ "edit": "initiate", "metamagic": "metamagic/geomancy" });
    refused(&server, json!([line, sight]));
    edit(&server, json!([geomancy, sight]), true).unwrap();
    let error = edit(&server, json!([geomancy, line]), true).unwrap_err();
    assert!(error.contains("listed twice"), "{error}");
    // Enchantments need their art, and enhancements a Way.
    let govi = json!({ "edit": "learn-enchantment", "id": "enchantment/govi" });
    let invocation = json!({ "edit": "initiate", "metamagic": "metamagic/invocation-ally" });
    let claws = json!({ "edit": "learn-enhancement", "id": "enhancement/claws" });
    let unknown = json!({ "edit": "learn-enchantment", "id": "enchantment/nope" });
    refused(&server, json!([govi, claws, unknown]));
    let forget = json!({ "edit": "forget-enchantment", "id": "enchantment/govi" });
    let answer = edit(&server, json!([invocation, govi]), true).unwrap();
    let changes = answer["changes"].to_string();
    assert!(changes.contains("Logged: Govi (-5 Karma)"), "{changes}");
    edit(&server, json!([invocation, govi, forget]), true).unwrap();
    let absorption = json!([{ "edit": "initiate", "metamagic": "metamagic/absorption" }]);
    refused(&server, absorption);
    // A group only helps whoever is bonded to one.
    let with_group = json!({ "edit": "set-initiation", "grade": 1, "group": true });
    let join = |name: &str| json!({ "edit": "join-group", "group": { "name": name, "dues": 50 } });
    refused(&server, json!([with_group, join(" ")]));
    refused(&server, json!([{ "edit": "leave-group", "group": 0 }]));
    let broken = json!({ "edit": "set-group", "group": 0, "strictures": { "secrecy": true } });
    let answer = edit(&server, json!([join("Lodge"), with_group, broken]), true).unwrap();
    let changes = answer["changes"].to_string();
    assert!(
        changes.contains("Magical group Lodge joined (-5 Karma)"),
        "{changes}"
    );
    let cripple = json!({ "edit": "set-group", "group": 0, "strictures": { "secrecy": true },
        "penalties": ["cripple-body", "magic-loss"] });
    let answer = edit(&server, json!([join("Lodge"), cripple]), true).unwrap();
    let changes = answer["changes"].to_string();
    assert!(changes.contains("Cripple body"), "{changes}");
    // Whoever leaves without atonement keeps the loss.
    let over = json!({ "edit": "leave-group", "group": 0, "in-play": "given" });
    let answer = edit(&server, json!([join("Lodge"), cripple, over]), true).unwrap();
    let changes = answer["changes"].to_string();
    assert!(changes.contains("Lost for good: Body -1"), "{changes}");
    let error = edit(&server, json!([join("Lodge"), join("Lodge")]), true).unwrap_err();
    assert!(error.contains("of that name"), "{error}");
    let society = |id: &str| json!({ "edit": "join-society", "id": id });
    let gladio = society("magical-society/gladio");
    let answer = edit(&server, json!([gladio]), true).unwrap();
    let changes = answer["changes"].to_string();
    assert!(changes.contains("Magical group Gladio joined"), "{changes}");
    let error = edit(&server, json!([gladio, gladio]), true).unwrap_err();
    assert!(error.contains("of that name"), "{error}");
    let error = edit(&server, json!([society("magical-society/mephisto")]), true).unwrap_err();
    assert!(error.contains("books don't allow"), "{error}");
    refused(&server, json!([society("magical-society/nope")]));
    let leave = json!({ "edit": "leave-group", "group": 0, "in-play": "bought" });
    let answer = edit(&server, json!([join("Lodge"), leave]), true).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 11 + 5 + 1);
    let more = json!([
        { "edit": "set-initiation", "grade": 1, "schooling": false },
        { "edit": "initiate", "metamagic": "metamagic/masking" },
    ]);
    let answer = edit(&server, more, false).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 12 + 16);
    // Grade 3 is more than Magic.
    refused(
        &server,
        json!([{ "edit": "initiate", "metamagic": "metamagic/shielding" }]),
    );
    let back = json!([{ "edit": "take-back-initiation" }, { "edit": "take-back-initiation" }]);
    let answer = edit(&server, back, false).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 0);
    refused(&server, json!([{ "edit": "take-back-initiation" }]));
}

#[test]
fn a_month_passes_with_bills_paid_or_not() {
    let rules = rules_as_written();
    let mut c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"\n\
         [[lifestyle]]\nid = \"lifestyle/middle\"\n[[lifestyle]]\nid = \"lifestyle/low\"",
    )
    .unwrap();
    let make = |c: &mut Character, edits: Value| make(&rules, c, edits);
    let month = json!([{ "edit": "pass-month" }]);
    assert!(make(&mut c, month.clone()).is_err());
    c.career = Some(persona_sr5_core::character::Career::new(c.clone()));
    let before = c.nuyen_spent(&rules);
    make(&mut c, month).unwrap();
    assert_eq!(c.nuyen_spent(&rules), before + 7000);

    let missed = |home: usize, roll: u8, debt: u32| {
        let rent = json!([{ "lifestyle": home, "roll": roll, "debt": debt }]);
        json!([{ "edit": "pass-month", "unpaid": { "rent": rent } }])
    };
    assert!(make(&mut c, missed(2, 6, 0)).is_err());
    let bolt_hole = LifestylePick::new("lifestyle/bolt-hole".into());
    let mut hiding = c.clone();
    hiding.lifestyles.push(bolt_hole);
    let used = |home: usize| json!([{ "edit": "pass-month", "used": [home] }]);
    assert!(make(&mut hiding, used(0)).is_err());
    make(&mut hiding, used(2)).unwrap();
    assert_eq!(hiding.lifestyles[2].months, 0);
    make(&mut c, missed(0, 6, 0)).unwrap();
    assert_eq!(c.lifestyles[0].owed, 5000);
    let pay = |home: Option<usize>, nuyen: u32| json!([{ "edit": "pay-debt", "lifestyle": home, "nuyen": nuyen }]);
    assert!(make(&mut c, pay(Some(2), 1)).is_err());
    assert!(make(&mut c, pay(Some(0), 5001)).is_err());
    make(&mut c, pay(Some(0), 5000)).unwrap();
    assert_eq!(c.lifestyles[0].missed, 0);

    let mut shop = c.clone();
    shop.lifestyles = vec![LifestylePick::new("lifestyle/commercial".into())];
    shop.lifestyles[0].options = vec!["lifestyle-option/household-gremlins-1".into()];
    let rolls = |rolls: Value| json!([{ "edit": "pass-month", "rolls": [rolls] }]);
    let before = shop.nuyen_spent(&rules);
    assert!(make(&mut shop, json!([{ "edit": "pass-month" }])).is_err());
    make(
        &mut shop,
        rolls(json!({ "lifestyle": 0, "business": 2, "gremlins": 5 })),
    )
    .unwrap();
    assert_eq!(shop.nuyen_spent(&rules), before + 8000 - 300 - 2000);
    assert_eq!(shop.lifestyles[0].comforts_change, -1);

    // A 1 costs the other home, and part of its rent stays a debt.
    make(&mut c, missed(1, 1, 1500)).unwrap();
    assert_eq!(c.lifestyles.len(), 1);
    make(&mut c, pay(None, 1000)).unwrap();
    assert_eq!(c.career.as_ref().unwrap().debt, 500);
}

#[test]
fn a_month_brings_income() {
    let rules = rules_as_written();
    let mut c = Character::from_toml(
        "name = \"A\"\nmetatype = \"metatype/human\"\ncreation.method = \"point-buy\"\nrules.books = [\"book/rf\"]\n\
         [[lifestyle]]\nid = \"lifestyle/low\"\n\
         [[quality]]\nid = \"quality/trust-fund\"\nparts.fund = \"low-deal\"\n\
         [[quality]]\nid = \"quality/day-job\"\nrating = 1",
    )
    .unwrap();
    c.career = Some(persona_sr5_core::character::Career::new(c.clone()));
    let left = |c: &Character| i64::from(c.nuyen(&rules)) - i64::from(c.nuyen_spent(&rules));
    let before = left(&c);
    let month = json!({ "edit": "pass-month" });
    assert!(make(&rules, &mut c, json!([month])).is_err());
    let month = json!({ "edit": "pass-month", "fund-roll": 11 });
    make(&rules, &mut c, json!([month])).unwrap();
    assert_eq!(left(&c), before + 1000 + 2000 + 1100);
    let month = json!({ "edit": "pass-month", "withheld": ["trust-fund", "salary"] });
    make(&rules, &mut c, json!([month])).unwrap();
    assert_eq!(left(&c), before + 1000 + 2000 + 1100 - 2000);
}

/// Makes the edits on a character of its own.
fn make(rules: &Rules, c: &mut Character, edits: Value) -> Result<(), String> {
    let edits: Vec<Edit> = serde_json::from_value(edits).unwrap();
    crate::edits::apply(rules, &Ok(Profiles::default()), c, &edits)
}

#[test]
fn the_gamemaster_gives_ways_and_mentors() {
    let rules = rules_as_written();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let mut c = Character::parse(finished).unwrap();
    let make = |c: &mut Character, edits: Value| make(&rules, c, edits);
    let way = json!([{ "edit": "set-way", "id": "quality/warriors-way", "in-play": "given" }]);
    assert!(make(&mut c, way.clone()).is_err());
    c.career = Some(persona_sr5_core::character::Career::new(c.clone()));
    let spent = |c: &Character| c.karma_budget(&rules).0;
    let before = spent(&c);
    make(&mut c, way).unwrap();
    let mentor =
        |id: &str, how: Option<&str>| json!([{ "edit": "set-mentor", "id": id, "in-play": how }]);
    make(&mut c, mentor("mentor/shark", Some("given"))).unwrap();
    assert_eq!(spent(&c), before);
    make(&mut c, mentor("mentor/bear", None)).unwrap();
    assert_eq!(spent(&c), before + 20);
    // Paid for, a Way costs what is listed; the Burnout's Way no Karma.
    let way = |id: &str| json!([{ "edit": "set-way", "id": id, "in-play": "bought" }]);
    make(&mut c, way("quality/athletes-way")).unwrap();
    assert_eq!(spent(&c), before + 40);
    make(&mut c, way("quality/burnouts-way")).unwrap();
    assert_eq!(spent(&c), before + 40);
}

#[test]
fn what_creation_gives_stays_in_play() {
    let rules = rules_as_written();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let mut c = Character::parse(finished).unwrap();
    c.career = Some(persona_sr5_core::character::Career::new(c.clone()));
    let refused = |edit: Value| make(&rules, &mut c.clone(), json!([edit])).unwrap_err();
    for edit in [
        json!({ "edit": "set-metatype", "id": "metatype/elf" }),
        json!({ "edit": "set-method", "method": "point-buy" }),
        json!({ "edit": "set-gear-karma", "karma": 1 }),
        json!({ "edit": "set-attribute", "attribute": "body", "points": 1 }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "points": 1 }),
        json!({ "edit": "set-skill", "id": "skill/pistols", "specialization-points": 1 }),
    ] {
        let why = refused(edit.clone());
        assert!(why.contains("only at creation"), "{edit}: {why}");
    }
    let gift =
        json!({ "edit": "add-contact", "connection": 1, "loyalty": 1, "in-play": { "paid": 5 } });
    assert!(refused(gift).contains("only goods"));
    // Without creation's points they are changed in play, too.
    let rating = json!([{ "edit": "set-skill", "id": "skill/pistols", "rating": 7 }]);
    make(&rules, &mut c, rating).unwrap();
}

#[test]
fn friends_in_high_places_allow_high_connections() {
    let server = started();
    let friend = json!({ "edit": "add-contact", "name": "Senator", "connection": 8, "loyalty": 2 });
    assert!(edit(&server, json!([friend]), false).is_err());
    let quality = json!([
        { "edit": "allow-book", "id": "book/rf", "on": true },
        { "edit": "add-quality", "pick": { "id": "quality/friends-in-high-places" } },
        friend,
    ]);
    let answer = edit(&server, quality, false).unwrap();
    let points = answer["budgets"]["points"].as_array().unwrap();
    let points = points
        .iter()
        .find(|p| p["name"] == "influential contact points");
    assert_eq!(points.unwrap()["used"], 10);
    // The others still stay within 7 together.
    let usual = json!([{ "edit": "add-contact", "connection": 5, "loyalty": 3 }]);
    assert!(edit(&server, usual, false).is_err());
}

#[test]
fn only_the_illiterate_in_play_pay_more_for_reading() {
    let server = started();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let seen = revision(&server.desk(), None);
    let finished = Character::parse(finished).unwrap();
    server.desk().replace(None, &seen, false, finished).unwrap();
    let law = |on: bool| {
        json!({ "edit": "set-knowledge", "name": { "custom": "Runes" }, "kind": "academic",
            "rating": 2, "needs-reading": on })
    };
    let spent = |edits| {
        let answer = edit(&server, edits, false)?;
        Ok::<_, String>(answer["budgets"]["karma"]["spent"].as_u64().unwrap())
    };
    let start = json!([
        { "edit": "start-career" },
        { "edit": "add-reward", "note": "First run", "karma": 40, "nuyen": 0 },
    ]);
    assert!(spent(json!([law(true)])).is_err());
    spent(start).unwrap();
    assert!(spent(json!([law(true)])).is_err());
    let illiterate = json!([{ "edit": "add-quality", "pick": { "id": "quality/illiterate" } }]);
    let before = spent(illiterate).unwrap();
    assert_eq!(spent(json!([law(true)])).unwrap() - before, 6);
    assert_eq!(spent(json!([law(false)])).unwrap() - before, 3);
}

#[test]
fn a_career_logs_what_edits_buy() {
    let server = started();
    // Its points are not spent yet.
    let start = json!([{ "edit": "start-career" }]);
    assert!(edit(&server, start, false).is_err());
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let finished = Character::parse(finished).unwrap();
    let seen = revision(&server.desk(), None);
    let unearned = Character {
        career: Some(persona_sr5_core::character::Career::new(finished.clone())),
        ..finished.clone()
    };
    let replaced = server.desk().replace(None, &seen, false, unearned);
    assert!(replaced.is_err());
    let replaced = server.desk().replace(None, &seen, false, finished);
    let problems = json!({ "errors": [], "warnings": [] });
    assert_eq!(replaced.unwrap()["problems"], problems);

    let start = json!([
        { "edit": "start-career" },
        { "edit": "add-reward", "note": "First run", "karma": 40, "nuyen": 3000 },
    ]);
    let answer = edit(&server, start, false).unwrap();
    let changes = json!(["Career started"]);
    assert_eq!(answer["changes"], changes);
    let karma = json!({ "spent": 0, "available": 40, "left": 40 });
    assert_eq!(answer["budgets"]["karma"], karma);

    // On the street: 1D6 x 20.
    let had = answer["budgets"]["nuyen"]["available"].as_u64().unwrap();
    let roll = |n: u8| json!([{ "edit": "set-starting-roll", "roll": n }]);
    let answer = edit(&server, roll(4), false).unwrap();
    assert_eq!(answer["changes"], json!(["Starting nuyen 0 → 80"]));
    assert_eq!(answer["budgets"]["nuyen"]["available"], had + 80);
    assert!(edit(&server, roll(7), false).is_err());
    edit(&server, roll(0), false).unwrap();

    let buy = json!([
        { "edit": "set-attribute", "attribute": "body", "rating": 5 },
        { "edit": "set-skill", "id": "skill/archery", "rating": 2 },
    ]);
    let answer = edit(&server, buy, false).unwrap();
    let changes = json!([
        "Body 4 → 5",
        "Added skill Archery (rating 2)",
        "Logged: Body 5 (-25 Karma)",
        "Logged: Archery 1 (-2 Karma)",
        "Logged: Archery 2 (-4 Karma)",
    ]);
    assert_eq!(answer["changes"], changes);
    assert_eq!(answer["budgets"]["karma"]["spent"], 31);

    // Replaced as a whole, it pays the same way.
    let mut character = only(&server.desk());
    character
        .attributes
        .insert(persona_sr5_core::rules::Attribute::Body, 6);
    let seen = revision(&server.desk(), None);
    let replaced = server.desk().replace(None, &seen, false, character);
    assert_eq!(replaced.unwrap()["budgets"]["karma"]["spent"], 61);

    for refused in [
        json!({ "edit": "start-career" }),
        json!({ "edit": "set-metatype", "id": "metatype/elf" }),
        json!({ "edit": "set-attribute", "attribute": "body", "points": 1 }),
        json!({ "edit": "set-attribute", "attribute": "body", "rating": 3 }),
        json!({ "edit": "add-reward", "note": "Nothing" }),
        json!({ "edit": "remove-reward", "entry": 1 }),
        json!({ "edit": "remove-reward", "entry": 9 }),
    ] {
        assert!(edit(&server, json!([refused]), false).is_err(), "{refused}");
    }
    let known = json!([
        { "edit": "add-reward", "note": "Left them behind", "notoriety": 2, "public-awareness": 1 },
        { "edit": "clear-name" },
    ]);
    let answer = edit(&server, known, false).unwrap();
    let changes = json!([
        "Logged: Left them behind (+2 Notoriety, +1 Public Awareness)",
        "Logged: -2 Street Cred, -1 Notoriety",
    ]);
    assert_eq!(answer["changes"], changes);
    let c = only(&server.desk());
    let scores = [
        c.street_cred().total(),
        c.public_awareness(&rules_as_written()).total(),
    ];
    assert_eq!(scores, [2, 1]);

    let drained = json!([{ "edit": "lose-essence", "note": "Vampire", "essence": 0.5 }]);
    let answer = edit(&server, drained, false).unwrap();
    assert_eq!(answer["budgets"]["essence-left"], 5.5);
    assert_eq!(answer["budgets"]["essence-hole"], Value::Null);
    let logged = json!("Logged: Vampire (-0.5 Essence)");
    assert!(answer["changes"].as_array().unwrap().contains(&logged));
    let more = json!([{ "edit": "lose-essence", "essence": 5.6 }]);
    assert!(edit(&server, more, false).is_err());
    let entry = only(&server.desk()).career.unwrap().log.len() - 1;
    let back = json!([{ "edit": "remove-reward", "entry": entry }]);
    let answer = edit(&server, back, false).unwrap();
    assert_eq!(answer["budgets"]["essence-left"], 6.0);

    let twice = json!([{ "edit": "clear-name" }, { "edit": "clear-name" }]);
    assert!(edit(&server, twice, false).is_err());

    let with_mum = |more: Value| {
        let mut edits = vec![
            json!({ "edit": "add-contact", "name": "Mum", "connection": 1, "loyalty": 1, "in-play": "given" }),
            json!({ "edit": "set-contact", "contact": 0, "family": true, "payment": "drek-jobs", "chips": 3 }),
        ];
        edits.push(more);
        edit(&server, json!(edits), true)
    };
    // Family takes one chip less than the new Loyalty.
    let improve = json!({ "edit": "improve-loyalty", "contact": 0, "surcharge": "karma" });
    let answer = with_mum(improve).unwrap();
    let changes = answer["changes"].as_array().unwrap();
    let logged = json!("Logged: Contact Mum: Connection 1, Loyalty 1 → 2 (-1 Chips)");
    assert!(changes.contains(&logged), "{changes:?}");
    let earned = json!("Logged: Contact Mum (+3 Chips)");
    assert!(changes.contains(&earned), "{changes:?}");
    with_mum(json!({ "edit": "set-contact", "contact": 0, "blackmail": true })).unwrap();
    for refused in [
        json!({ "edit": "set-contact", "contact": 0, "blackmail": true, "chips": 1 }),
        json!({ "edit": "improve-loyalty", "contact": 1, "surcharge": "karma" }),
    ] {
        assert!(with_mum(refused.clone()).is_err(), "{refused}");
    }

    let met = json!([
        { "edit": "add-contact", "name": "Fixer", "connection": 9, "loyalty": 3, "in-play": "given" },
        { "edit": "add-quality", "pick": { "id": "quality/gremlins", "rating": 1 } },
    ]);
    let answer = edit(&server, met, false).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 61);
    let changes = answer["changes"].as_array().unwrap();
    let logged = json!("Logged: Contact Fixer: Connection 9, Loyalty 3");
    assert!(changes.contains(&logged), "{changes:?}");
    // Paid for, though taking it back would cost nothing.
    let rid = json!({ "edit": "remove-quality", "id": "quality/gremlins", "in-play": "bought" });
    let answer = edit(&server, json!([rid]), false).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 69);
    for refused in [
        json!({ "edit": "add-contact", "name": "Saint", "connection": 1, "loyalty": 7 }),
        json!({ "edit": "set-power-points", "points": 1 }),
        json!({ "edit": "add-quality", "pick": { "id": "quality/bilingual" } }),
    ] {
        assert!(edit(&server, json!([refused]), false).is_err(), "{refused}");
    }
    let undone = json!([
        { "edit": "add-quality", "pick": { "id": "quality/gremlins", "rating": 1 } },
        { "edit": "remove-quality", "id": "quality/gremlins" },
        { "edit": "remove-contact", "contact": 0 },
    ]);
    let answer = edit(&server, undone, false).unwrap();
    assert_eq!(answer["budgets"]["karma"]["spent"], 61);

    let back = json!([
        { "edit": "set-attribute", "attribute": "body", "rating": 4 },
        { "edit": "remove-reward", "entry": 0 },
    ]);
    let karma = &edit(&server, back, false).unwrap()["budgets"]["karma"];
    assert_eq!(*karma, json!({ "spent": 6, "available": 0, "left": -6 }));

    let nuyen = |edits: serde_json::Value| {
        let answer = edit(&server, edits, false).unwrap();
        answer["budgets"]["nuyen"]["spent"].as_u64().unwrap()
    };
    let paid = nuyen(json!([
        { "edit": "buy-gear", "pick": { "id": "medical/trauma-patch" }, "in-play": { "paid": 750 } },
    ]));
    assert_eq!(paid, 750);
    let place = only(&server.desk()).gear.len() - 1;
    let more = json!([
        { "edit": "set-gear-quantity", "place": [place], "quantity": 2, "in-play": { "paid": 50 } },
        { "edit": "set-gear-quantity", "place": [place], "quantity": 1, "in-play": "given" },
    ]);
    assert_eq!(nuyen(more), 800);
    let sold = json!([{ "edit": "remove-gear", "place": [place], "in-play": { "sold": 125 } }]);
    let answer = edit(&server, sold, false).unwrap();
    let logged = json!("Logged: Trauma patch, sold (+125 nuyen)");
    let changes = answer["changes"].as_array().unwrap();
    assert!(changes.contains(&logged), "{changes:?}");
    // Karma pays no nuyen.
    let mixed = json!([
        { "edit": "add-contact", "name": "Fixer", "connection": 1, "loyalty": 1, "in-play": { "paid": 5 } },
    ]);
    assert!(edit(&server, mixed, false).is_err());

    let answer = edit(&server, json!([{ "edit": "end-career" }]), false).unwrap();
    let changes = json!(["Removed skill Archery", "Back to creation"]);
    assert_eq!(answer["changes"], changes);
    let gone = edit(&server, json!([{ "edit": "end-career" }]), false);
    assert!(gone.is_err());
}

#[test]
fn items_are_read_with_rating_amount_and_parts() {
    let server = started();
    let count = only(&server.desk()).gear.len();
    let gear = json!([
        { "edit": "buy-gear", "pick": { "id": "device/stealth-tags", "quantity": 2 } },
        { "edit": "buy-gear", "pick": { "id": "identity/fake-sin", "rating": 2, "detail": { "custom": "Jane Doe" },
            "with": [{ "id": "identity/fake-license", "rating": 1, "detail": { "custom": "Pistols" } }] } },
        { "edit": "buy-gear", "pick": { "id": "medical/stim-patch", "rating": 3 } },
        { "edit": "buy-gear", "pick": { "id": "device/erika-mcd-1" } },
    ]);
    edit(&server, gear, false).unwrap();
    let read = server.desk().read(None).unwrap();
    let items = read["values"]["gear"].as_array().unwrap();
    // They are listed by name.
    let items = [0, 1, 2, 3].map(|i| {
        let place = json!([count + i]);
        items.iter().find(|item| item["place"] == place).unwrap()
    });
    let value = |i: usize, item: &str, rating: Value, amount: u32, used_up: bool| {
        json!({ "place": [count + i], "item": item, "detail": null, "rating": rating, "amount": amount,
            "used-up": used_up, "built-in": [], "parts": [] })
    };
    assert_eq!(items[0], &value(0, "Stealth tags", json!(null), 20, false));
    assert_eq!(items[1]["detail"], "Jane Doe");
    let license = &items[1]["parts"][0];
    assert_eq!(license["place"], json!([count + 1, 0]));
    assert_eq!(
        [&license["detail"], &license["rating"]],
        [&json!("Pistols"), &json!(1)]
    );
    assert_eq!(items[2], &value(2, "Stim patch", json!(3), 1, true));
    let module = json!([{ "item": "Sim module with hot-sim", "rating": null }]);
    assert_eq!(items[3]["built-in"], module);
}

#[test]
fn values_are_listed_by_name() {
    let server = started();
    let knowledge = |name: &str, kind: &str| json!({ "edit": "set-knowledge", "name": { "custom": name }, "kind": kind, "rating": 1 });
    let buy = |id: &str| json!({ "edit": "buy-gear", "pick": { "id": id } });
    let quality = |id: &str| json!({ "edit": "add-quality", "pick": { "id": id } });
    let edits = json!([
        knowledge("Zoology", "academic"),
        knowledge("Bars", "street"),
        knowledge("Or'zet", "language"),
        knowledge("Alchemy", "academic"),
        knowledge("English", "language"),
        buy("weapon/katana"),
        buy("weapon/ares-predator-v"),
        quality("quality/toughness"),
        quality("quality/guts"),
    ]);
    edit(&server, edits, false).unwrap();
    let c = only(&server.desk()).clone();
    let read = server.desk().read(None).unwrap();
    let names = |list: &str, key: &str| -> Vec<String> {
        let list = read["values"][list].as_array().unwrap().iter();
        list.map(|entry| entry[key].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(
        names("knowledge", "skill"),
        ["English", "Or'zet", "Bars", "Alchemy", "Zoology"]
    );
    assert_eq!(names("weapons", "weapon"), ["Ares Predator V", "Katana"]);
    assert_eq!(names("qualities", "quality"), ["Guts", "Toughness"]);
    // The document keeps the places, which each item names.
    for item in read["values"]["gear"].as_array().unwrap() {
        let place = item["place"][0].as_u64().unwrap() as usize;
        let id = &c.gear[place].id;
        assert_eq!(item["item"] == "Katana", id == "weapon/katana");
    }
}

#[test]
fn a_quality_without_the_name_it_needs_is_refused() {
    let server = started();
    let add = |code: &str, detail: Value| {
        let pick = json!({ "id": "quality/code-of-honor", "parts": { "code": code },
            "detail": detail });
        edit(
            &server,
            json!([{ "edit": "add-quality", "pick": pick }]),
            false,
        )
    };
    let error = add("protected-group", Value::Null).unwrap_err();
    assert!(error.contains("needs a `detail`: Group"), "{error}");
    add("assassins-creed", Value::Null).unwrap();
    // A code of Run Faster, which is not among the allowed books.
    let error = add("omerta", Value::Null).unwrap_err();
    assert!(
        error.contains("`omerta`: not in the allowed books"),
        "{error}"
    );
    let unnamed = json!({ "id": "quality/code-of-honor", "parts": { "code": "protected-group" } });
    let change = json!([{ "edit": "set-quality", "quality": 0, "pick": unnamed }]);
    let error = edit(&server, change, false).unwrap_err();
    assert!(error.contains("needs a `detail`: Group"), "{error}");
}

#[test]
fn a_mastery_without_its_choices_is_refused() {
    let server = started();
    let change = |place: Option<usize>, rating: u8, choices: &[&str]| {
        let pick = json!({ "id": "quality/illusionist", "rating": rating, "choices": choices });
        let change = match place {
            None => json!([{ "edit": "add-quality", "pick": pick }]),
            Some(place) => json!([{ "edit": "set-quality", "quality": place, "pick": pick }]),
        };
        edit(&server, change, false)
    };
    let error = change(None, 1, &[]).unwrap_err();
    assert!(error.contains("`choices`: Spell type missing"), "{error}");
    change(None, 1, &["mana"]).unwrap();
    let error = change(Some(0), 2, &["mana"]).unwrap_err();
    assert!(error.contains("1 of 2 chosen"), "{error}");
    change(Some(0), 2, &["mana", "physical"]).unwrap();
}

#[test]
fn an_unknown_detail_is_refused_and_own_text_is_marked() {
    let server = started();
    let with = |detail: Value| {
        [
            json!({ "edit": "set-skill", "id": "skill/exotic-melee-weapon", "detail": detail,
                "rating": 1 }),
            json!({ "edit": "buy-gear", "pick": { "id": "identity/fake-sin", "rating": 1,
                "detail": { "custom": "Ann" },
                "with": [{ "id": "identity/fake-license", "rating": 1, "detail": detail }] } }),
            json!({ "edit": "add-quality", "pick": { "id": "quality/allergy", "detail": detail,
                "parts": { "prevalence": "common", "severity": "mild" } } }),
        ]
    };
    for bad in with(json!("Falconry")) {
        let error = edit(&server, json!([bad]), false).unwrap_err();
        assert!(error.contains("no detail `Falconry`"), "{error}");
    }
    for good in with(json!({ "custom": "Falconry" })) {
        edit(&server, json!([good]), false).unwrap();
    }
}

#[test]
fn an_elemental_focus_is_on_a_listed_element_or_own_text() {
    let server = started();
    let magic = json!({ "edit": "set-magic-type", "id": "magic-type/magician" });
    edit(&server, json!([magic]), false).unwrap();
    let focus = |detail: Value| {
        json!([{ "edit": "add-quality",
            "pick": { "id": "quality/elemental-focus", "detail": detail } }])
    };
    // Only for toxic magicians.
    let error = edit(&server, focus(json!("element/radiation")), false).unwrap_err();
    assert!(error.contains("no detail `element/radiation`"), "{error}");
    for good in [json!("element/fire"), json!({ "custom": "Sound" })] {
        edit(&server, focus(good), false).unwrap();
    }
}

#[test]
fn money_comes_in_other_currencies() {
    let server = started();
    let finished = include_str!("../../persona-sr5-core/src/character/tests/finished.psr5");
    let finished = Character::parse(finished).unwrap();
    let seen = revision(&server.desk(), None);
    server.desk().replace(None, &seen, false, finished).unwrap();
    let reward = |currency: Value, amount: i32| {
        json!({
            "edit": "add-reward",
            "other-currency": { "currency": currency, "amount": amount },
        })
    };
    let own = json!({ "custom": "Barter chips" });
    let rate = json!({ "edit": "set-rate", "currency": own, "per-nuyen": 2.5 });
    refused(&server, json!([reward(json!("currency/euro"), 5)]));
    edit(&server, json!([{ "edit": "start-career" }]), false).unwrap();
    // An own currency needs its rate first.
    refused(&server, json!([reward(own.clone(), 100)]));
    refused(&server, json!([reward(json!("currency/nope"), 100)]));
    refused(
        &server,
        json!([{ "edit": "set-rate", "currency": "currency/euro", "per-nuyen": 2 }]),
    );
    let dollars = "currency/ucas-dollar";
    let earned = json!([
        { "edit": "add-reward", "nuyen": 1000 },
        rate,
        reward(own.clone(), 100),
        { "edit": "exchange", "currency": dollars, "given": { "nuyen": 500 }, "fee": 10 },
        { "edit": "exchange", "currency": own, "given": { "currency": 50 } },
        { "edit": "buy-gear", "pick": { "id": "weapon/knife" }, "in-play": { "paid": 10 } },
        { "edit": "pay-in", "currency": dollars, "fee": 5 },
    ]);
    let answer = edit(&server, earned, false).unwrap();
    assert_eq!(
        answer["budgets"]["other-currencies"],
        json!([
            { "currency": dollars, "left": 900 - 21 },
            { "currency": own, "left": 50 },
        ])
    );
    assert_eq!(answer["budgets"]["nuyen"]["spent"], 500);
    let changes = answer["changes"].to_string();
    assert!(changes.contains("(-21 UCAS dollar)"), "{changes}");
    assert!(changes.contains("Barter chips"), "{changes}");
    let proteus = json!({
        "edit": "set-rate",
        "currency": "currency/proteus-scrip",
        "per-nuyen": 4,
    });
    let answer = edit(&server, json!([proteus]), false).unwrap();
    assert_eq!(
        answer["changes"],
        json!(["Added currency Proteus scrip (per nuyen 4.0)"])
    );
    let no_price = json!([{ "edit": "pay-in", "entry": 0, "currency": dollars }]);
    refused(&server, no_price);
}

#[tokio::test]
async fn a_bug_in_a_tool_is_answered_and_leaves_the_characters() {
    let server = started();
    let before = only(&server.desk());
    let answer = server.at_desk(|_| panic!("a bug")).await;
    assert_eq!(
        answer.unwrap_err(),
        "Persona failed at this and changed nothing"
    );
    let after = server
        .at_desk(move |desk| Ok(json!(only(desk) == before)))
        .await;
    assert_eq!(after.unwrap(), "true");
}
