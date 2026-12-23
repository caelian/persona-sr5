use super::*;
use crate::rules::Legality;

/// Kyra (street level) with only this gear.
fn kyra(gear: &str) -> Character {
    let bare = &PRIORITY[..PRIORITY.find("[[gear]]").unwrap()];
    Character::from_toml(&format!("{bare}{gear}")).unwrap()
}

#[test]
fn gear_costs_and_availability() {
    let rules = rules();
    let of = |gear: &str| {
        let c = kyra(gear);
        assert_eq!(c.check(&rules), Vec::<String>::new());
        let avail = c.gear[0].availability(&rules);
        (c.nuyen_spent(&rules), avail.number, avail.legality)
    };
    let tags = "[[gear]]\nid = \"stealth-tags\"\nquantity = 2";
    assert_eq!(of(tags), (20, 7, Some(Legality::Restricted)));
    // The price per rating doubles from 4 on.
    let agent = |rating| of(&format!("[[gear]]\nid = \"agent\"\nrating = {rating}"));
    assert_eq!((agent(3), agent(4)), ((3000, 9, None), (8000, 12, None)));
    let link = |part: &str| {
        of(&format!(
            "[[gear]]\nid = \"renraku-sensei\"\n[[gear.with]]\nid = \"{part}\""
        ))
    };
    assert_eq!(link("sim-module"), (1100, 6, None));
    // The sim module is included (ruling).
    let forbidden = Some(Legality::Forbidden);
    assert_eq!(link("hot-sim-module"), (1250, 10, forbidden));
    let license = "[[gear]]\nid = \"fake-sin\"\nrating = 2\ndetail = \"A\"\nquantity = 2\n\
        [[gear.with]]\nid = \"fake-license\"\nrating = 4\ndetail = \"Pistol\"";
    assert_eq!(of(license), (11_600, 6, forbidden));
}

#[test]
fn gear_pick_problems() {
    let rules = rules();
    for (gear, problem) in [
        ("id = \"nope\"", "unknown gear `nope`"),
        ("id = \"agent\"", "gear `agent`: needs a rating from 1 to 6"),
        (
            "id = \"agent\"\nrating = 7",
            "gear `agent`: needs a rating from 1 to 6",
        ),
        (
            "id = \"trodes\"\nrating = 1",
            "gear `trodes`: takes no rating",
        ),
        (
            "id = \"trodes\"\nquantity = 0",
            "gear `trodes`: needs a quantity",
        ),
        ("id = \"tool-kit\"", "gear `tool-kit`: needs a skill"),
        (
            "id = \"tool-kit\"\nskill = \"x\"",
            "gear `tool-kit`: unknown skill `x`",
        ),
        (
            "id = \"trodes\"\nskill = \"x\"",
            "gear `trodes`: takes no skill",
        ),
        ("id = \"datasoft\"", "gear `datasoft`: needs a detail"),
        (
            "id = \"trodes\"\ndetail = \"x\"",
            "gear `trodes`: takes no detail",
        ),
        (
            "id = \"sim-module\"",
            "gear `sim-module`: is only sold as a part",
        ),
        (
            "id = \"trodes\"\n[[gear.with]]\nid = \"sim-module\"",
            "gear `sim-module`: does not go into `trodes`",
        ),
        (
            "id = \"meta-link\"\n[[gear.with]]\nid = \"trodes\"",
            "gear `trodes`: does not go into `meta-link`",
        ),
    ] {
        let problems = kyra(&format!("[[gear]]\n{gear}")).check(&rules);
        assert_eq!(problems, [problem], "{gear}");
    }
}

#[test]
fn gear_within_the_creation_limits() {
    let rules = rules();
    let lines = |level: &str, gear: &str| {
        let mut c = kyra(gear);
        if let Creation::Priority { level: l, .. } = &mut c.creation {
            *l = match level {
                "street" => Some(Level::Street),
                "prime" => Some(Level::Prime),
                _ => None,
            };
        }
        let report = c.creation_report(&rules);
        let lines = report.errors.into_iter().chain(report.warnings);
        lines.filter(|l| l.starts_with("gear")).collect::<Vec<_>>()
    };
    let over = |level, gear| -> Vec<String> {
        let mut lines = lines(level, gear);
        lines.retain(|l| l.contains("at most"));
        lines
    };
    // 10 / 4, 12 / 6 and 15 / 6; a rated device's Rating is its Device Rating.
    let link = "[[gear]]\nid = \"hermes-ikon\"";
    let too_good = "gear `hermes-ikon`: Device Rating 5, at most 4";
    assert_eq!(over("street", link), [too_good]);
    assert!(over("standard", link).is_empty());
    let noise = "[[gear]]\nid = \"white-noise-generator\"\nrating = 5";
    let too_good = "gear `white-noise-generator`: Device Rating 5, at most 4";
    assert_eq!(over("street", noise), [too_good]);
    let tutor = "[[gear]]\nid = \"tutorsoft\"\nrating = 5\ndetail = \"Con\"";
    assert!(over("street", tutor).is_empty());
    let deck = "[[gear]]\nid = \"shiawase-cyber-5\"";
    let too_rare = "gear `shiawase-cyber-5`: availability 15, at most 12";
    assert_eq!(over("standard", deck), [too_rare]);
    assert!(over("prime", deck).is_empty());

    // Resources D at street level: 15,000.
    let tools = |quantity| {
        format!("[[gear]]\nid = \"tool-shop\"\nskill = \"armorer\"\nquantity = {quantity}")
    };
    let nothing = "gear: 15000 nuyen unspent, only 5000 carry over";
    assert_eq!(lines("street", ""), [nothing]);
    assert!(lines("street", &tools(2)).is_empty());
    let broke = "gear: 20000 nuyen spent, 15000 available";
    assert_eq!(lines("street", &tools(4)), [broke]);
}

#[test]
fn gear_paid_with_karma() {
    let rules = rules();
    let mut c = kyra("[[gear]]\nid = \"erika-elite\"\nquantity = 5");
    c.creation = Creation::PointBuy { level: None };
    // 12,500 nuyen at 2,000 each.
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 7);
    c.gear_karma = 20;
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 20);
    c.gear[0].quantity = 255;
    c.pay_gear_with_karma(&rules);
    assert_eq!(c.gear_karma, 225);
    assert_eq!(Character::from_toml(&c.to_toml().unwrap()), Ok(c));
}
