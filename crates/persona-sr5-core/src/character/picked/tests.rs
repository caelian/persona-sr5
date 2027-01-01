use super::*;

#[test]
fn old_files_are_updated() {
    let rules = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data").as_ref());
    let rules = rules.unwrap();
    let character = |knowledge: &str, log: &str| {
        let base = format!(
            "name = \"X\"\nmetatype = \"metatype/human\"\ncreation = {{ method = \"point-buy\" }}\n{knowledge}"
        );
        let created =
            base.replace("[[", "[[career.created.")
                .replacen("name", "[career.created]\nname", 1);
        Character::from_toml(&format!("{base}\n{created}\n{log}")).unwrap()
    };
    let knowledge = |law: &str, johnsons: &str, own: &str, aptitude: &str| {
        format!(
            "[[knowledge]]\n{law}\nkind = \"academic\"\nrating = 4\n\
             [[knowledge]]\n{johnsons}\nkind = \"street\"\nrating = 1\n\
             [[knowledge]]\n{own}\nkind = \"street\"\nrating = 1\n\
             [[quality]]\nid = \"quality/aptitude\"\nknowledge = {aptitude}\n"
        )
    };
    let log = |advances: &[&str]| -> String {
        let entries = advances.iter();
        entries
            .map(|a| format!("[[career.log]]\nadvance = {{ kind = {a} }}\n"))
            .collect()
    };
    let mut old = character(
        &knowledge(
            "name = \"jura\"\nspecializations = [\"Strafrecht\", \"UCAS\"]",
            "name = \"Mr. Johnsons\"\nspecializations = [\"Aztechnology\", \"Syndicates\"]",
            "name = \"Bars\"\nspecializations = [\"Criminal\"]",
            "\"Law\"",
        ),
        &log(&[
            "\"knowledge\", name = \"Law\", rating = 4",
            "\"knowledge-specialization\", knowledge = \"Law\", name = \"Criminal\"",
            "\"knowledge-specialization\", knowledge = \"Bars\", name = \"Criminal\"",
            "\"specialization\", skill = \"skill/pistols\", name = \"revolvers\"",
            "\"specialization\", skill = \"skill/pistols\", name = \"Hold-outs\"",
            "\"quality\", after = { id = \"quality/aptitude\", knowledge = \"Jura\" }",
        ]),
    );
    let mut new = character(
        &knowledge(
            "name = \"knowledge-skill/law\"\nspecializations = [\"criminal\"]\ncustom-specializations = [\"UCAS\"]",
            "name = \"knowledge-skill/mr-johnsons\"\nspecializations = [\"aztechnology\", \"syndicates\"]",
            "name = { custom = \"Bars\" }\ncustom-specializations = [\"Criminal\"]",
            "\"knowledge-skill/law\"",
        ),
        &log(&[
            "\"knowledge\", name = \"knowledge-skill/law\", rating = 4",
            "\"knowledge-specialization\", knowledge = \"knowledge-skill/law\", name = \"criminal\"",
            "\"knowledge-specialization\", knowledge = { custom = \"Bars\" }, name = { custom = \"Criminal\" }",
            "\"specialization\", skill = \"skill/pistols\", name = \"revolvers\"",
            "\"specialization\", skill = \"skill/pistols\", name = { custom = \"Hold-outs\" }",
            "\"quality\", after = { id = \"quality/aptitude\", knowledge = \"knowledge-skill/law\" }",
        ]),
    );
    let contact = |role: Option<&str>, name: &str| Contact {
        role: role.map(|role| Picked::listed(format!("contact-role/{role}"))),
        name: name.into(),
        connection: 1,
        loyalty: 1,
        ..Contact::default()
    };
    let names = [
        "Fixer",
        "schieber – Old Quill",
        "Street doc - Dr. Who",
        "Mr. Johnson",
        "Anna – Fixer",
        "Tir-Fixer",
    ];
    old.contacts = names.map(|name| contact(None, name)).into();
    new.contacts = vec![
        contact(Some("fixer"), ""),
        contact(Some("fixer"), "Old Quill"),
        contact(Some("street-doc"), "Dr. Who"),
        contact(Some("mr-johnson"), ""),
        contact(None, "Anna – Fixer"),
        contact(None, "Tir-Fixer"),
    ];
    for c in [&mut old, &mut new] {
        let met = c.contacts[1].clone();
        let career = c.career.as_mut().unwrap();
        career.created.contacts.clone_from(&c.contacts);
        career.log.push(Entry {
            advance: Some(Advance::Contact {
                before: None,
                after: Some(met),
            }),
            ..Entry::default()
        });
    }
    old.update_choices(&rules);
    assert_eq!(old, new);
    // Once more changes nothing, not even own text that is a listed name.
    old.knowledge[2].name = Picked::custom("Law");
    let updated = old.clone();
    old.update_choices(&rules);
    assert_eq!(old, updated);
    // It is written the way it is read.
    assert_eq!(Character::from_toml(&old.to_toml().unwrap()).unwrap(), old);
}
