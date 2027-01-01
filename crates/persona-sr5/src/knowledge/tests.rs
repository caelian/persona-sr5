use super::*;

#[test]
fn a_draft_asks_for_open_details_and_tells_its_cost() {
    let (rules, mut c) = rules_and_human();
    let named = |name: &str| KnowledgePick {
        name: Picked::listed("knowledge-skill/seattle-street-gangs"),
        rating: Some(3),
        specializations: vec![name.into()],
        ..Default::default()
    };
    assert_eq!(
        finished_knowledge(&named("ancients"), ""),
        Ok(named("ancients"))
    );
    let missing = Err("Enter the gang".to_string());
    assert_eq!(finished_knowledge(&named("[Gang]"), " "), missing);
    let own = KnowledgePick {
        specializations: Vec::new(),
        custom_specializations: vec!["Rats".into()],
        ..named("")
    };
    assert_eq!(finished_knowledge(&named("[Gang]"), " Rats "), Ok(own));
    let native = KnowledgePick {
        native: true,
        ..named(OTHER)
    };
    assert!(finished_knowledge(&native, "").is_ok());

    // Four free points pay for the ranks and the specialization, then Karma does.
    c.attributes.insert(Attribute::Intuition, 1);
    c.attributes.insert(Attribute::Logic, 1);
    let mut costs = Vec::new();
    for _ in 0..2 {
        let before = c.clone();
        add_knowledge_pick(&rules, &mut c, named("ancients"));
        let lines = outcome(&rules, &before, &c, c.knowledge.last().unwrap());
        costs.push(lines[..2].iter().map(|l| l.1.clone()).collect::<Vec<_>>());
    }
    assert_eq!(costs[0], ["4, 6 specialized", "4 free points"]);
    assert!(costs[1][1].ends_with(" Karma"), "{costs:?}");
}
