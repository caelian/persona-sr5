use super::*;

#[test]
fn best_skills_come_first() {
    let (rules, human) = rules_and_human();
    let picks = "[[skill]]\nid = \"skill/pistols\"\nrating = 2\n\
        [[skill]]\nid = \"skill/con\"\nrating = 5\n[[skill]]\nid = \"skill/clubs\"\nrating = 2\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    let pools = trained_pools(&rules, &c);
    let shown: Vec<_> = pools.iter().map(|(n, p)| (n.as_str(), p.total())).collect();
    assert_eq!(shown, [("Con", 8), ("Clubs", 5), ("Pistols", 5)]);
}

#[test]
fn a_character_with_errors_is_still_summed_up() {
    let (rules, human) = rules_and_human();
    let picks = "[[gear]]\nid = \"x\"\n[[quality]]\nid = \"x\"\n\
        [[skill]]\nid = \"x\"\nrating = 2\n[magic]\ntype = \"x\"\ntradition = \"x\"\n";
    let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
    c.metatype = "x".into();
    c.attributes = NATURAL.map(|a| (a, 3)).into();
    assert!(!c.check(&rules).is_empty());
    assert_eq!(c.derived(&rules).physical_monitor, 10);
    assert_eq!(trained_pools(&rules, &c).len(), 0);
}
