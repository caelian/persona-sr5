use super::*;

#[test]
fn vehicles_tell_who_rolls_what() {
    let (rules, mut character) = with_gear(
        r#"gear = [{ id = "drone/mct-fly-spy", with = [
            { id = "software/clearsight-autosoft", rating = 4 }] }]"#,
    );
    character.attributes.insert(Attribute::Reaction, 3);
    character.attributes.insert(Attribute::Intuition, 4);
    let pick = character.gear[0].clone();
    let (driver, remarks) = driver_rolls(&rules, &character, &pick);
    assert!(
        driver.is_empty() && remarks.len() == 1,
        "{driver:?} {remarks:?}"
    );
    character.skills.push(SkillPick {
        id: pick.vehicle(&rules).unwrap().skill.clone(),
        rating: 3,
        ..Default::default()
    });
    let (driver, _) = driver_rolls(&rules, &character, &pick);
    assert_eq!(driver.len(), 2);
    assert_eq!(driver[1], roll("Defense", 7));
    let (itself, _) = own_rolls(&rules, &character, &pick);
    let of = |label: &str| itself.iter().find(|roll| roll.label == label).unwrap();
    assert_eq!(itself[0].label, "Initiative");
    assert!(!of("Perception").doubtful && of("Evasion").doubtful);
}

#[test]
fn things_are_where_they_are_needed() {
    let (rules, character) = with_gear(
        r#"gear = [
            { id = "identity/fake-sin", rating = 4, detail = { custom = "Jane Doe" } },
            { id = "drug/jazz", quantity = 3 },
            { id = "ammo/apds", quantity = 2, class = "assault-rifles" },
            { id = "tool/crowbar" },
            { id = "tool/crowbar", quantity = 2 },
            { id = "weapon/katana", with = [{ id = "focus/weapon", rating = 2, bonded = true }] },
        ]"#,
    );
    let sheet = [
        supplies(&rules, &character),
        drugs(&rules, &character)
            .into_iter()
            .map(|d| d.owned)
            .collect(),
    ];
    let told = sheet.map(|all| {
        let told = all
            .iter()
            .map(|own| (own.item.name.clone(), own.amount, own.weapon));
        told.collect::<Vec<_>>()
    });
    assert_eq!(told[0].len(), 1);
    assert!(told[0][0].2.is_some() && told[0][0].1 == 20, "{told:?}");
    assert_eq!(told[1], [("Jazz".into(), 3, None)]);
    let foci = foci(&rules, &character);
    assert_eq!(foci.len(), 1);
    assert_eq!(
        (foci[0].force, foci[0].within.as_deref()),
        (2, Some("Katana"))
    );
    let equipment = toml::Value::try_from(context(&equipment(&rules, &character))).unwrap();
    let groups = equipment["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    let entries = groups[0]["entries"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["amount"].as_integer(), Some(3));
}

/// TOML has no lists at its top.
fn context<T: Serialize>(groups: &T) -> impl Serialize + use<'_, T> {
    BTreeMap::from([("groups", groups)])
}
