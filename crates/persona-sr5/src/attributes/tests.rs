use super::*;

#[test]
fn a_row_says_what_took_points() {
    let (rules, mut c) = rules_and_human();
    c.magic = Some(toml::from_str("type = 'magic-type/magician'").unwrap());
    c.attributes.insert(Attribute::Body, 3);
    c.career = Some(Career::new(c.clone()));
    let text = |c: &Character| stricture_notes(c, Attribute::Body);
    assert!(text(&c).is_empty());
    let group = "name = 'Lodge'\nstrictures = { deed = true }\npenalties = ['cripple-body']";
    let join = |c: &mut Character| join_group(c, toml::from_str(group).unwrap());
    c.change_in_play(&rules, InPlay::Bought, join);
    let [lost, until] =
        ["for good", "until atoned for"].map(|t| format!("Stricture broken: -1 {t}"));
    assert_eq!(text(&c), [&*until]);
    c.change_in_play(&rules, InPlay::Given, |c| leave_group(c, 0));
    assert_eq!(text(&c), [&*lost]);
    c.change_in_play(&rules, InPlay::Bought, join);
    assert_eq!(text(&c), [lost, until]);
}
