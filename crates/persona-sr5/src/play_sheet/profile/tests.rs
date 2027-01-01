use super::*;

#[test]
fn identities_have_their_licenses() {
    let (rules, mut character) = with_gear(
        r#"gear = [{ id = "identity/fake-sin", rating = 4, burned = true, detail = { custom = "Jane Doe" }, with = [
            { id = "identity/fake-license", rating = 3, detail = "firearms" }] }]"#,
    );
    let sinner =
        "id = \"quality/sinner-layered\"\ndetail = { custom = \"UCAS\" }\nparts.sin = \"criminal\"";
    character.qualities = vec![toml::from_str(sinner).unwrap()];
    let [real, fake] = &identities(&rules, &character)[..] else {
        panic!("not two")
    };
    assert_eq!((&*real.kind, &*real.name), ("SIN: Criminal", "UCAS"));
    assert_eq!((&*fake.name, fake.rating), ("Jane Doe", Some(4)));
    assert!(fake.burned && !real.burned);
    let license = &fake.licenses[0];
    assert_eq!(
        (&*license.name, license.rating),
        ("Possession of firearms", 3)
    );
    // A criminal SIN is known.
    assert_eq!(Reputation::of(&rules, &character).notoriety, 1);
    character.qualities[0] = toml::from_str("id = \"quality/ex-con\"").unwrap();
    let given = &identities(&rules, &character)[0];
    assert_eq!(
        (&*given.kind, &*given.name),
        ("SIN: Criminal", "Local prison corporation")
    );
}

#[test]
fn street_cred_is_a_tenth_of_all_karma() {
    let (rules, mut character) = rules_and_human();
    assert_eq!(Reputation::of(&rules, &character).street_cred, 0);
    character.career = Some(persona_sr5_core::character::Career::new(character.clone()));
    let run = persona_sr5_core::character::Entry {
        karma: 29,
        ..Default::default()
    };
    persona_sr5_core::edit::add_reward(&mut character, run);
    assert_eq!(Reputation::of(&rules, &character).street_cred, 2);
}

#[test]
fn homes_have_levels_with_run_faster() {
    let (rules, mut character) = rules_and_human();
    let low = "id = \"lifestyle/low\"\nname = \"Attic\"\nmonths = 2";
    character.lifestyles = vec![toml::from_str(low).unwrap()];
    let home = homes(&rules, &character).remove(0);
    assert_eq!(home.costs, ["2,000¥ a month", "2 months paid"]);
    assert_eq!(home.name.as_deref(), Some("Attic"));
    let mut owing = character.clone();
    owing.lifestyles[0].owed = 2000;
    let mut career = persona_sr5_core::character::Career::new(character.clone());
    career.debt = 500;
    owing.career = Some(career);
    assert_eq!(homes(&rules, &owing)[0].costs[2], "Rent owed: 2,500¥");
    assert!(home.levels.is_empty());
    character.rules = toml::from_str("books = [\"book/rf\"]").unwrap();
    let home = homes(&rules, &character).remove(0);
    assert_eq!(home.levels.len(), 3);
    assert_eq!(home.levels[0].about[0], "Fatigue 2S");
}
