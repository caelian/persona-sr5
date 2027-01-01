use super::*;

/// A point-buy character with this in the file, and the first lifestyle's cost a month.
fn month(rules: &Rules, metatype: &str, picks: &str) -> u32 {
    let c = character(metatype, picks);
    assert_eq!(c.check(rules).texts(), Vec::<String>::new(), "{picks}");
    c.lifestyle_costs(rules)[0].month
}

fn character(metatype: &str, picks: &str) -> Character {
    let head =
        format!("name = \"A\"\nmetatype = \"{metatype}\"\ncreation.method = \"point-buy\"\n");
    let books = "rules.books = [\"book/rf\", \"book/btb\"]\n";
    let mut c = Character::from_toml(&(head + books + picks)).unwrap();
    // Enough for any metatype's minimum.
    c.attributes = NATURAL.map(|a| (a, 6)).into();
    c
}

const LOW: &str = "[[lifestyle]]\nid = \"lifestyle/low\"\n";

#[test]
fn metatypes_and_months() {
    let rules = rules();
    let troll = character("metatype/troll", &format!("{LOW}months = 3"));
    assert_eq!(troll.nuyen_spent(&rules), 12_000);
    let dwarf = character("metatype/dwarf", &format!("{LOW}permanent = true"));
    assert_eq!(dwarf.nuyen_spent(&rules), 240_000);
}

#[test]
fn percentages_add_up_and_flat_costs_come_on_top() {
    let rules = rules();
    let options = "options = [\"lifestyle-option/extra-secure\", \"lifestyle-option/special-work-area\", \"lifestyle-option/cramped\"]\n";
    // 2,000 + 20 % - 10 % + 1,000, and the troll's 100 % of the 2,000.
    let low = format!("{LOW}{options}");
    assert_eq!(month(&rules, "metatype/human", &low), 3_200);
    assert_eq!(month(&rules, "metatype/troll", &low), 5_200);
}

#[test]
fn a_team_splits_the_cost_but_not_what_only_one_needs() {
    let rules = rules();
    // Hard Targets p.140: 5,000 + 500, 10 % for the second person.
    let home = "[[lifestyle]]\nid = \"lifestyle/middle\"\npeople = 2\noptions = [\"lifestyle-option/obscure\"]\n";
    assert_eq!(month(&rules, "metatype/human", home), 3_025);
    assert_eq!(month(&rules, "metatype/dwarf", home), 3_525);
    // 2,000 + 20 % in three parts, rounded up.
    let three = character("metatype/human", &format!("{LOW}people = 3"));
    let costs = three.lifestyle_costs(&rules);
    assert_eq!(costs[0].month, 800);
    let seven = character("metatype/human", &format!("{LOW}people = 7"));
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
        "quality/dependents",
        "detail = { custom = \"A\" }\nparts.commitment = \"regular-inconvenience\"\n",
    );
    assert_eq!(month(&rules, "metatype/human", &dependents), 2_400);
    assert_eq!(
        month(
            &rules,
            "metatype/human",
            &quality("quality/quadriplegic", "")
        ),
        2_600
    );
    let hard_luck = quality("quality/hard-luck", "");
    assert_eq!(month(&rules, "metatype/human", &hard_luck), 5_000);
    // The percentage is of what is paid; nothing is above Luxury.
    assert_eq!(month(&rules, "metatype/dwarf", &hard_luck), 6_000);
    let luxury = hard_luck.replace("lifestyle/low", "lifestyle/luxury");
    assert_eq!(month(&rules, "metatype/human", &luxury), 100_000);

    let gland = format!("{LOW}[[gear]]\nid = \"bio/suprathyroid-gland\"\n");
    assert_eq!(month(&rules, "metatype/human", &gland), 2_500);
}

#[test]
fn symbiotes_are_fed_apart_from_the_lifestyles() {
    let rules = rules();
    let symbiotes = "[[gear]]\nid = \"bio/symbiotes\"\nrating = 3\n";
    let fed = |lifestyles: &str| {
        let c = character("metatype/human", &format!("{lifestyles}{symbiotes}"));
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
    assert_eq!(
        fed(&format!("{LOW}[[lifestyle]]\nid = \"lifestyle/high\"\n")),
        0
    );
}

#[test]
fn lifestyle_problems() {
    let rules = rules();
    for (pick, problem) in [
        ("id = \"x\"", "unknown lifestyle `x`"),
        (
            "id = \"lifestyle/low\"\nmonths = 0",
            "lifestyle `lifestyle/low`: needs a month at least",
        ),
        (
            "id = \"lifestyle/low\"\npeople = 0",
            "lifestyle `lifestyle/low`: needs someone to live there",
        ),
        (
            "id = \"lifestyle/low\"\noptions = [\"x\"]",
            "lifestyle `lifestyle/low`: unknown lifestyle option `x`",
        ),
        (
            "id = \"lifestyle/low\"\noptions = [\"lifestyle-option/cramped\", \"lifestyle-option/cramped\"]",
            "lifestyle `lifestyle/low`: lifestyle option `lifestyle-option/cramped` listed twice",
        ),
        (
            "id = \"lifestyle/traveler\"\nrolled = 7",
            "lifestyle `lifestyle/traveler`: needs a roll of 1 to 6",
        ),
        (
            "id = \"lifestyle/low\"\noptions = [\"lifestyle-option/safety-third\"]",
            "lifestyle `lifestyle/low`: lifestyle option `lifestyle-option/safety-third` is for an asset",
        ),
        (
            "id = \"lifestyle/low\"\n[[lifestyle.entertainment]]\nid = \"x\"",
            "lifestyle `lifestyle/low`: unknown entertainment `x`",
        ),
        (
            "id = \"lifestyle/low\"\n[[lifestyle.entertainment]]\nid = \"entertainment/gym\"\npoints = 3",
            "lifestyle `lifestyle/low`: entertainment `entertainment/gym`: takes 2 to 2 points",
        ),
        (
            "id = \"lifestyle/low\"\n[[lifestyle.entertainment]]\nid = \"entertainment/gym\"\noptions = [\"lifestyle-option/cramped\"]",
            "lifestyle `lifestyle/low`: lifestyle option `lifestyle-option/cramped` is for a whole home",
        ),
    ] {
        let c = character("metatype/human", &format!("[[lifestyle]]\n{pick}"));
        assert_eq!(c.check(&rules).texts(), [problem]);
        // A broken one still has a cost.
        assert!(c.nuyen_spent(&rules) <= 3_000);
    }
}

/// A lifestyle with these entertainments, by id.
fn home(id: &str, more: &str, entertainments: &[&str]) -> String {
    let list = entertainments.iter();
    let list = list.map(|e| format!("[[lifestyle.entertainment]]\nid = \"{e}\"\n"));
    format!(
        "[[lifestyle]]\nid = \"{id}\"\n{more}\n{}",
        list.collect::<String>()
    )
}

/// What the creation report says about the homes.
fn report(rules: &Rules, picks: &str) -> Vec<String> {
    let problems = character("metatype/human", picks)
        .problems(rules)
        .errors
        .texts();
    problems
        .into_iter()
        .filter(|p| p.starts_with("lifestyle"))
        .collect()
}

#[test]
fn the_homes_the_books_print() {
    let rules = rules();
    // Run Faster p.227: the armory comes with the safehouse.
    let options = "options = [\"lifestyle-option/obscure\", \"lifestyle-option/safehouse\"]\n";
    let raised = "raised = { comforts = 1, neighborhood = 1 }";
    let safehouse = home(
        "lifestyle/low",
        &format!("{options}{raised}"),
        &["entertainment/armory"],
    );
    // Robyn's, with one point left.
    let books = home(
        "lifestyle/commercial",
        "raised.security = 2",
        &["entertainment/merchandise-goods"],
    );
    let books = format!("{books}detail = \"hard-copy books\"\n");
    let shack = home(
        "lifestyle/commercial",
        "",
        &[
            "entertainment/merchandise-goods",
            "entertainment/soy-processing-unit",
            "entertainment/walk-in-freezer",
        ],
    );
    let shack = shack.replacen("goods\"\n", "goods\"\ndetail = \"food\"\n", 1);
    let suburb = home(
        "lifestyle/middle",
        "",
        &[
            "entertainment/patron-public",
            "entertainment/public-transportation",
            "entertainment/zen-den",
        ],
    );
    let suburb = suburb.replacen("public\"\n", "public\"\ndetail = \"Museum\"\n", 1);
    let suburb = suburb.replacen("tation\"\n", "tation\"\ndetail = \"Seattle\"\n", 1);
    // Hard Targets p.140: the second one of two pays 400 for the cleaning alone.
    let team = home(
        "lifestyle/middle",
        "people = 2",
        &[
            "entertainment/shooting-range",
            "entertainment/cleaning-pollution",
        ],
    );
    // Hard Targets p.142, without its Dug a Hole for 2,000.
    let oubliette = home(
        "lifestyle/bolt-hole",
        "raised = { comforts = 1, security = 1 }",
        &["entertainment/indoor-arboretum"],
    );
    for (pick, cost, points) in [
        (safehouse, 3_100, (2, 4)),
        (books, 9_600, (3, 4)),
        (shack, 8_000, (3, 4)),
        (suburb, 5_000, (4, 4)),
        (team, 3_425, (3, 4)),
        (oubliette, 1_700, (4, 4)),
    ] {
        assert_eq!(month(&rules, "metatype/human", &pick), cost, "{pick}");
        assert_eq!(report(&rules, &pick), Vec::<String>::new());
        let c = character("metatype/human", &pick);
        let LifestylePoints { spent, available } = c.lifestyle_points(&rules, &c.lifestyles[0]);
        assert_eq!((spent, available), points, "{pick}");
    }
}

#[test]
fn points_from_options() {
    let rules = rules();
    let points = |pick: &str| {
        let c = character("metatype/human", pick);
        c.lifestyle_points(&rules, &c.lifestyles[0]).available
    };
    // 3, at most doubled.
    let many = "options = [\"lifestyle-option/cramped\", \"lifestyle-option/dangerous-area\", \"lifestyle-option/obscure\", \"lifestyle-option/w-zone\"]";
    assert_eq!(points(&home("lifestyle/low", many, &[])), 6);
    assert_eq!(
        points(&home(
            "lifestyle/low",
            "options = [\"lifestyle-option/corporate-owned\"]",
            &[]
        )),
        0
    );
    // 1D6 + 2.
    assert_eq!(points(&home("lifestyle/traveler", "", &[])), 3);
    let thrifty = home(
        "lifestyle/traveler",
        "rolled = 4\noptions = [\"lifestyle-option/thrifty\"]",
        &[],
    );
    assert_eq!(points(&thrifty), 4);
    assert_eq!(month(&rules, "metatype/human", &thrifty), 2_000);
}

#[test]
fn what_a_lifestyle_pays_for() {
    let rules = rules();
    let cost = |id: &str, e: &str| month(&rules, "metatype/human", &home(id, "", &[e]));
    assert_eq!(cost("lifestyle/low", "entertainment/yard"), 2_000);
    assert_eq!(cost("lifestyle/squatter", "entertainment/yard"), 550);
    // It ranks with Middle, but Commercial goods are free for Commercial alone.
    assert_eq!(cost("lifestyle/commercial", "entertainment/gym"), 8_000);
    assert_eq!(
        cost("lifestyle/high", "entertainment/walk-in-freezer"),
        11_000
    );
    assert_eq!(cost("lifestyle/luxury", "entertainment/candyman"), 101_000);
    // What a traveler finds comes with the place.
    assert_eq!(cost("lifestyle/traveler", "entertainment/armory"), 3_000);
    // A raised level on the street is 50.
    let street = home(
        "lifestyle/street",
        "raised = { comforts = 1, security = 1 }",
        &[],
    );
    assert_eq!(month(&rules, "metatype/human", &street), 100);
    let bolt_hole = home("lifestyle/bolt-hole", "months = 0", &[]);
    assert_eq!(
        character("metatype/human", &bolt_hole).nuyen_spent(&rules),
        0
    );

    // Ten percent of the workshop's own cost, and 1,000 on top.
    let workshop = home("lifestyle/low", "", &["entertainment/workshop"]);
    let options = "options = [\"lifestyle-option/cramped-workplace\", \"lifestyle-option/work-area-workplace\"]\n";
    let workshop = format!("{workshop}{options}");
    assert_eq!(month(&rules, "metatype/human", &workshop), 5_250);
}

#[test]
fn levels_fatigue_and_response() {
    let rules = rules();
    let with = |more: &str| character("metatype/human", &home("lifestyle/low", more, &[]));
    let fatigue = |c: &Character| {
        let fatigue = c.fatigue(&rules, &c.lifestyles[0]);
        let more: u8 = fatigue.allergies.iter().map(|(_, n)| n).sum();
        (fatigue.damage, more)
    };
    let response = |more: &str| {
        let at = with(more).lifestyles[0].response_time(&rules);
        (at.zone, at.time, at.remote)
    };
    assert_eq!(fatigue(&with("")), (2, 0));
    assert_eq!(fatigue(&with("raised.comforts = 1")), (0, 0));
    assert_eq!(response(""), ("D", "1D6 × 12 minutes", false));
    let secure = response("options = [\"lifestyle-option/extra-secure\"]");
    assert_eq!(secure, ("D", "1D6 × 10 minutes", false));
    let wild =
        response("options = [\"lifestyle-option/w-zone\", \"lifestyle-option/dangerous-area\"]");
    assert_eq!(wild, ("E", "2D6 hours", true));

    // Run Faster p.219: Sad Sam resists 9S.
    let allergy = |prevalence: &str, severity: &str| {
        let parts =
            format!("parts = {{ prevalence = \"{prevalence}\", severity = \"{severity}\" }}");
        format!("[[quality]]\nid = \"quality/allergy\"\ndetail = {{ custom = \"A\" }}\n{parts}\n")
    };
    let sam = [
        home("lifestyle/street", "", &[]),
        allergy("common", "severe"),
        allergy("common", "moderate"),
    ];
    assert_eq!(fatigue(&character("metatype/human", &sam.concat())), (6, 3));
    let rare = [
        home("lifestyle/low", "", &[]),
        allergy("uncommon", "extreme"),
    ];
    assert_eq!(
        fatigue(&character("metatype/human", &rare.concat())),
        (2, 2)
    );
    let high = [
        home("lifestyle/high", "", &[]),
        allergy("common", "extreme"),
    ];
    assert_eq!(
        fatigue(&character("metatype/human", &high.concat())),
        (0, 0)
    );
}

#[test]
fn homes_help_at_home_only() {
    let rules = rules();
    let asset = |options: &str| {
        format!(
            "{}options = [{options}]\n",
            home("lifestyle/low", "", &["entertainment/garage-car"])
        )
    };
    let two = "\"lifestyle-option/work-area-workplace\", \"lifestyle-option/work-area-workplace\", \"lifestyle-option/safety-third\"";
    // The second home adds nothing.
    let homes = format!(
        "{}{}",
        asset(two),
        asset("\"lifestyle-option/work-area-workplace\"")
    );
    let c = character(
        "metatype/human",
        &format!(
            "{homes}{}",
            home("lifestyle/low", "", &["entertainment/zen-den"])
        ),
    );
    let mut found: Vec<_> = c
        .situational_dice(&rules)
        .iter()
        .map(|b| (b.when.unwrap(), b.by))
        .collect();
    found.sort();
    let expected = [
        ("condition/in-the-equipped-workplace", 4),
        ("condition/in-the-hazardous-workplace", -1),
        ("condition/in-the-zen-den", 1),
    ];
    assert_eq!(found, expected);
    // Logic tests name the cramped home, the limit itself stays.
    let cramped = character(
        "metatype/human",
        &home(
            "lifestyle/low",
            "options = [\"lifestyle-option/cramped\"]",
            &[],
        ),
    );
    let pool = cramped
        .dice_pool(&rules, &SkillId::new("skill/computer"), None)
        .unwrap();
    let limits = pool.bonuses.iter().filter(|b| b.kind == BonusKind::Limit);
    let limits: Vec<_> = limits.map(|b| (b.when, b.by)).collect();
    assert_eq!(limits, [(Some("condition/in-the-cramped-home"), -2)]);
}

#[test]
fn what_does_not_fit_is_reported() {
    let rules = rules();
    let sin = "[[quality]]\nid = \"quality/sinner-layered\"\ndetail = \"Ares\"\nparts.sin = \"corporate\"\n";
    let corporate = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/corporate-owned\"]",
        &[],
    );
    assert_eq!(report(&rules, &format!("{corporate}{sin}")), [""; 0]);
    let workshop = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/obscure\"]",
        &["entertainment/workshop"],
    );
    let shop = home("lifestyle/commercial", "", &[]);
    assert_eq!(report(&rules, &format!("{workshop}{shop}")), [""; 0]);
    for (picks, problem) in [
        (
            corporate,
            "lifestyle/low`: lifestyle option `lifestyle-option/corporate-owned` needs quality `quality/sinner-layered` (Corporate or Corporate limited)",
        ),
        (
            workshop,
            "lifestyle/low`: entertainment `entertainment/workshop` needs a lifestyle `lifestyle/commercial`, this one or another",
        ),
        (
            home("lifestyle/low", "raised.security = 2", &[]),
            "lifestyle/low`: Security 4, at most 3",
        ),
        (
            home(
                "lifestyle/low",
                "",
                &["entertainment/gym", "entertainment/zen-den"],
            ),
            "lifestyle/low`: 4 lifestyle points spent, 3 available",
        ),
        (
            home("lifestyle/low", "", &["entertainment/sports-court"]),
            "lifestyle/low`: entertainment `entertainment/sports-court` needs a name",
        ),
        (
            home("lifestyle/bolt-hole", "", &["entertainment/cleaning"]),
            "lifestyle/bolt-hole`: entertainment `entertainment/cleaning` not with lifestyle `lifestyle/bolt-hole`",
        ),
        (
            home(
                "lifestyle/low",
                "options = [\"lifestyle-option/thrifty\"]",
                &[],
            ),
            "lifestyle/low`: lifestyle option `lifestyle-option/thrifty` only with lifestyle `lifestyle/traveler`",
        ),
        (
            home(
                "lifestyle/street",
                "options = [\"lifestyle-option/w-zone\"]",
                &[],
            ),
            "lifestyle/street`: lifestyle option `lifestyle-option/w-zone` Neighborhood is too low for it",
        ),
        (
            home(
                "lifestyle/squatter",
                "options = [\"lifestyle-option/corporate-owned\"]",
                &[],
            ),
            "lifestyle/squatter`: lifestyle option `lifestyle-option/corporate-owned` needs 3 lifestyle points at the start",
        ),
        (
            home("lifestyle/low", "", &["entertainment/garage-car"])
                + "options = [\"lifestyle-option/safety-third\"]\n",
            "lifestyle/low`: lifestyle option `lifestyle-option/safety-third` needs `tool/shop` or `tool/facility`",
        ),
    ] {
        assert_eq!(report(&rules, &picks), [format!("lifestyle `{problem}")]);
    }
    // The reputation counts for every home, but not the homes' own options.
    let drunk = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/angry-drunk\"]",
        &[],
    );
    let bar = home("lifestyle/low", "", &["entertainment/local-bar-patron"]) + "detail = \"A\"\n";
    let both = report(&rules, &(drunk + &bar));
    assert_eq!(both.len(), 2, "{both:?}");
}

#[test]
fn the_advanced_rules_need_their_book() {
    let rules = rules();
    let core = |picks: &str| {
        let mut c = character("metatype/human", picks);
        c.rules.books.clear();
        c
    };
    let raised = core(&home(
        "lifestyle/low",
        "raised.security = 1",
        &["entertainment/gym"],
    ))
    .check(&rules)
    .texts();
    let has = |text: &str| raised.iter().any(|p| p.contains(text));
    assert!(has("raised levels: needs the book `book/rf`"), "{raised:?}");
    assert!(
        has("entertainment `entertainment/gym`: not in the allowed books"),
        "{raised:?}"
    );
    // Core p.370.
    let street = core(&home(
        "lifestyle/street",
        "options = [\"lifestyle-option/cramped\"]",
        &[],
    ));
    let problem = "lifestyle `lifestyle/street`: lifestyle option `lifestyle-option/cramped` not with lifestyle `lifestyle/street`";
    assert!(
        street
            .problems(&rules)
            .errors
            .texts()
            .contains(&problem.to_owned())
    );
    let advanced = report(
        &rules,
        &home(
            "lifestyle/street",
            "options = [\"lifestyle-option/cramped\"]",
            &[],
        ),
    );
    assert_eq!(advanced, [""; 0]);
}

/// A point-buy human whose books have Hard Targets too.
fn with_hard_targets(picks: &str) -> Character {
    let mut c = character("metatype/human", picks);
    c.rules.allow_book("book/ht", true);
    c
}

/// The errors and the creation report of the homes.
fn all_problems(rules: &Rules, c: &Character) -> Vec<String> {
    let mut problems = c.check(rules).texts();
    problems.extend(c.problems(rules).errors.texts());
    problems.retain(|p| p.starts_with("lifestyle"));
    problems
}

#[test]
fn the_homes_hard_targets_prints() {
    let rules = rules();
    // Hard Targets p.142.
    let oubliette = home(
        "lifestyle/bolt-hole",
        "options = [\"lifestyle-option/dug-a-hole\"]\nraised = { comforts = 1, security = 1 }",
        &["entertainment/indoor-arboretum"],
    );
    // Harte Ziele p.138.
    let chinatown = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/rough-neighborhood\"]\nraised = { comforts = 1, security = 1, neighborhood = 1 }",
        &["entertainment/railway-pass"],
    ) + "detail = \"A\"\n";
    let bought =
        |id: &str| format!("[[lifestyle.entertainment]]\nid = \"{id}\"\nwithout_points = true\n");
    let zoe = home(
        "lifestyle/high",
        "options = [\"lifestyle-option/corporate-owned\"]",
        &["entertainment/armory", "entertainment/patron-private-club"],
    ) + "detail = \"A\"\n"
        + &bought("entertainment/private-room")
        + &bought("entertainment/soy-processing-unit")
        + "[[quality]]\nid = \"quality/sinner-layered\"\ndetail = { custom = \"A\" }\nparts.sin = \"corporate\"\n";
    // Hard Targets p.140: a point for the second one.
    let team = home(
        "lifestyle/middle",
        "people = 2",
        &[
            "entertainment/gym",
            "entertainment/shooting-range",
            "entertainment/cleaning",
        ],
    );
    for (picks, cost, points) in [
        (oubliette, 3_700, (4, 4)),
        (chinatown, 2_675, (4, 4)),
        (zoe, 10_040, (3, 3)),
        (team, 3_125, (5, 5)),
    ] {
        let c = with_hard_targets(&picks);
        assert_eq!(all_problems(&rules, &c), [""; 0], "{picks}");
        assert_eq!(c.lifestyle_costs(&rules)[0].month, cost, "{picks}");
        let LifestylePoints { spent, available } = c.lifestyle_points(&rules, &c.lifestyles[0]);
        assert_eq!((spent, available), points, "{picks}");
    }
}

#[test]
fn hard_targets_points() {
    let rules = rules();
    let available = |c: &Character| c.lifestyle_points(&rules, &c.lifestyles[0]).available;
    let options = "options = [\"lifestyle-option/cramped\", \"lifestyle-option/obscure\", \"lifestyle-option/dangerous-area\"]";
    // 2 at the start, 3 of options and one person more, at most 6 in all.
    let two = home("lifestyle/squatter", &format!("people = 2\n{options}"), &[]);
    assert_eq!(available(&with_hard_targets(&two)), 6);
    let five = two.replace("people = 2", "people = 5");
    assert_eq!(available(&with_hard_targets(&five)), 6);
    assert_eq!(available(&character("metatype/human", &five)), 4);
}

#[test]
fn entertainments_without_points() {
    let rules = rules();
    let bought = |id: &str, e: &str, more: &str| {
        let more = format!("without_points = true\ndetail = \"A\"\n{more}");
        with_hard_targets(&(home(id, "", &[e]) + &more))
    };
    for (id, e, more, cost) in [
        ("lifestyle/high", "entertainment/armory", "", 11_000),
        // It costs nuyen with any lifestyle.
        ("lifestyle/low", "entertainment/candyman", "", 3_000),
        (
            "lifestyle/street",
            "entertainment/hunting-gathering",
            "points = 4",
            60,
        ),
        (
            "lifestyle/commercial",
            "entertainment/merchandise-goods",
            "points = 3",
            28_000,
        ),
        // It comes with the place anyway.
        ("lifestyle/traveler", "entertainment/armory", "", 3_000),
    ] {
        let c = bought(id, e, more);
        assert_eq!(c.lifestyle_costs(&rules)[0].month, cost, "{e}");
        assert_eq!(c.lifestyle_points(&rules, &c.lifestyles[0]).spent, 0);
        assert_eq!(all_problems(&rules, &c), [""; 0]);
    }
    let gym = bought("lifestyle/low", "entertainment/gym", "");
    let problem = "lifestyle `lifestyle/low`: entertainment `entertainment/gym` takes points below lifestyle `lifestyle/middle`";
    assert_eq!(all_problems(&rules, &gym), [problem]);
    let mut without = bought("lifestyle/high", "entertainment/gym", "");
    without.rules.allow_book("book/ht", false);
    let problem = "lifestyle `lifestyle/high`: entertainment `entertainment/gym` without points: needs the book `book/ht`";
    assert_eq!(without.check(&rules).texts(), [problem]);
}

#[test]
fn grids_come_with_the_lifestyle() {
    let rules = rules();
    for (id, cost, spent) in [
        ("lifestyle/low", 2_300, 2),
        ("lifestyle/middle", 5_250, 1),
        ("lifestyle/high", 10_000, 0),
    ] {
        let c = with_hard_targets(&home(
            id,
            "",
            &["entertainment/local-grid", "entertainment/global-grid"],
        ));
        assert_eq!(c.lifestyle_costs(&rules)[0].month, cost, "{id}");
        assert_eq!(c.lifestyle_points(&rules, &c.lifestyles[0]).spent, spent);
    }
}

#[test]
fn hard_targets_options() {
    let rules = rules();
    let problems = |picks: &str| all_problems(&rules, &with_hard_targets(picks));
    // The raised level makes up for it, as in the sample on Hard Targets p.142.
    let wild = home(
        "lifestyle/street",
        "options = [\"lifestyle-option/w-zone\"]\nraised.neighborhood = 1",
        &[],
    );
    assert_eq!(problems(&wild), [""; 0]);
    let masters = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/no-masters\"]",
        &[],
    );
    assert_eq!(problems(&masters), [""; 0]);
    assert_eq!(month_of(&rules, &masters), 1_800);
    let gremlins = home(
        "lifestyle/low",
        "options = [\"lifestyle-option/household-gremlins-2\"]",
        &[],
    );
    assert_eq!(problems(&gremlins), [""; 0]);
    assert_eq!(month_of(&rules, &gremlins), 1_400);
    let sin = "[[quality]]\nid = \"quality/sinner-layered\"\ndetail = { custom = \"A\" }\nparts.sin = \"corporate\"\n";
    for (picks, problem) in [
        (
            masters + sin,
            "lifestyle/low`: lifestyle option `lifestyle-option/no-masters` not with quality `quality/sinner-layered` (Corporate or Corporate limited)",
        ),
        (
            home(
                "lifestyle/low",
                "options = [\"lifestyle-option/dug-a-hole\"]",
                &[],
            ),
            "lifestyle/low`: lifestyle option `lifestyle-option/dug-a-hole` only with lifestyle `lifestyle/bolt-hole`",
        ),
        (
            gremlins.replace("lifestyle/low", "lifestyle/squatter"),
            "lifestyle/squatter`: lifestyle option `lifestyle-option/household-gremlins-2` Comforts & Necessities is too low for it",
        ),
    ] {
        assert_eq!(problems(&picks), [format!("lifestyle `{problem}")]);
    }
    let both = "options = [\"lifestyle-option/household-gremlins-1\", \"lifestyle-option/household-gremlins-2\"]";
    assert_eq!(problems(&home("lifestyle/low", both, &[])).len(), 2);

    // They build on Run Faster.
    let mut alone = with_hard_targets(&home(
        "lifestyle/low",
        "options = [\"lifestyle-option/lax-security\"]",
        &[],
    ));
    alone.rules.allow_book("book/rf", false);
    let problem = "lifestyle `lifestyle/low`: lifestyle option `lifestyle-option/lax-security`: needs the book `book/rf`";
    assert!(alone.check(&rules).texts().contains(&problem.to_owned()));
}

fn month_of(rules: &Rules, picks: &str) -> u32 {
    with_hard_targets(picks).lifestyle_costs(rules)[0].month
}
