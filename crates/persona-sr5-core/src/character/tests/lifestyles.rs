use super::*;

/// A point-buy character with this in the file, and the first lifestyle's cost a month.
fn month(rules: &Rules, metatype: &str, picks: &str) -> u32 {
    let c = character(metatype, picks);
    assert_eq!(c.check(rules), Vec::<String>::new(), "{picks}");
    c.lifestyle_costs(rules)[0].month
}

fn character(metatype: &str, picks: &str) -> Character {
    let head =
        format!("name = \"A\"\nmetatype = \"{metatype}\"\ncreation.method = \"point-buy\"\n");
    let books = "rules.books = [\"rf\", \"btb\"]\n";
    let mut c = Character::from_toml(&(head + books + picks)).unwrap();
    // Enough for any metatype's minimum.
    c.attributes = NATURAL.map(|a| (a, 6)).into();
    c
}

const LOW: &str = "[[lifestyle]]\nid = \"low\"\n";

#[test]
fn metatypes_and_months() {
    let rules = rules();
    let troll = character("troll", &format!("{LOW}months = 3"));
    assert_eq!(troll.nuyen_spent(&rules), 12_000);
    let dwarf = character("dwarf", &format!("{LOW}permanent = true"));
    assert_eq!(dwarf.nuyen_spent(&rules), 240_000);
}

#[test]
fn percentages_add_up_and_flat_costs_come_on_top() {
    let rules = rules();
    let options = "options = [\"extra-secure\", \"special-work-area\", \"cramped\"]\n";
    // 2,000 + 20 % - 10 % + 1,000, and the troll's 100 % of the 2,000.
    let low = format!("{LOW}{options}");
    assert_eq!(month(&rules, "human", &low), 3_200);
    assert_eq!(month(&rules, "troll", &low), 5_200);
}

#[test]
fn a_team_splits_the_cost_but_not_what_only_one_needs() {
    let rules = rules();
    // Hard Targets p.140: 5,000 + 500, 10 % for the second person.
    let home = "[[lifestyle]]\nid = \"middle\"\npeople = 2\noptions = [\"obscure\"]\n";
    assert_eq!(month(&rules, "human", home), 3_025);
    assert_eq!(month(&rules, "dwarf", home), 3_525);
    // 2,000 + 20 % in three parts, rounded up.
    let three = character("human", &format!("{LOW}people = 3"));
    let costs = three.lifestyle_costs(&rules);
    assert_eq!(costs[0].month, 800);
    let seven = character("human", &format!("{LOW}people = 7"));
    assert_eq!(seven.lifestyle_costs(&rules)[0].month, 458);
    for c in [three, seven] {
        let cost = &c.lifestyle_costs(&rules)[0];
        let sum: i64 = cost.parts.iter().map(|(_, n)| n).sum();
        assert_eq!(sum, i64::from(cost.month));
    }
}

#[test]
fn qualities_and_bioware_raise_the_cost() {
    let rules = rules();
    let quality = |id: &str, more: &str| format!("{LOW}[[quality]]\nid = \"{id}\"\n{more}");
    let dependents = quality(
        "dependents",
        "detail = \"A\"\nparts.commitment = \"regular-inconvenience\"\n",
    );
    assert_eq!(month(&rules, "human", &dependents), 2_400);
    assert_eq!(month(&rules, "human", &quality("quadriplegic", "")), 2_600);
    let hard_luck = quality("hard-luck", "");
    assert_eq!(month(&rules, "human", &hard_luck), 5_000);
    // The percentage is of what is paid; nothing is above Luxury.
    assert_eq!(month(&rules, "dwarf", &hard_luck), 6_000);
    let luxury = hard_luck.replace("low", "luxury");
    assert_eq!(month(&rules, "human", &luxury), 100_000);

    let gland = format!("{LOW}[[gear]]\nid = \"suprathyroid-gland\"\n");
    assert_eq!(month(&rules, "human", &gland), 2_500);
}

#[test]
fn symbiotes_are_fed_apart_from_the_lifestyles() {
    let rules = rules();
    let symbiotes = "[[gear]]\nid = \"symbiotes\"\nrating = 3\n";
    let fed = |lifestyles: &str| {
        let c = character("human", &format!("{lifestyles}{symbiotes}"));
        let food: u32 = c.upkeep(&rules).iter().map(|(_, cost)| cost).sum();
        let bought = 3 * 3_500 + c.lifestyle_nuyen(&rules);
        assert_eq!(c.nuyen_spent(&rules), bought + food);
        food
    };
    assert_eq!(fed(""), 600);
    // Once, whatever the lifestyles are and however long they are paid.
    assert_eq!(fed(&format!("{LOW}{LOW}months = 3\n")), 600);
    assert_eq!(fed(&format!("{LOW}permanent = true\n")), 600);
    // Any lifestyle covers it, not only the primary.
    assert_eq!(fed(&format!("{LOW}[[lifestyle]]\nid = \"high\"\n")), 0);
}

#[test]
fn lifestyle_problems() {
    let rules = rules();
    for (pick, problem) in [
        ("id = \"x\"", "unknown lifestyle `x`"),
        (
            "id = \"low\"\nmonths = 0",
            "lifestyle `low`: needs a month at least",
        ),
        (
            "id = \"low\"\npeople = 0",
            "lifestyle `low`: needs someone to live there",
        ),
        (
            "id = \"street\"\noptions = [\"cramped\"]",
            "lifestyle `street`: takes no options",
        ),
        (
            "id = \"low\"\noptions = [\"x\"]",
            "lifestyle `low`: unknown lifestyle option `x`",
        ),
        (
            "id = \"low\"\noptions = [\"cramped\", \"cramped\"]",
            "lifestyle `low`: lifestyle option `cramped` listed twice",
        ),
    ] {
        let c = character("human", &format!("[[lifestyle]]\n{pick}"));
        assert_eq!(c.check(&rules), [problem]);
        // A broken one still has a cost.
        assert!(c.nuyen_spent(&rules) <= 2_000);
    }
}
