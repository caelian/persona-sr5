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

    let gland = format!("{LOW}[[gear]]\nid = \"bio/suprathyroid-gland\"\n");
    assert_eq!(month(&rules, "human", &gland), 2_500);
}

#[test]
fn symbiotes_are_fed_apart_from_the_lifestyles() {
    let rules = rules();
    let symbiotes = "[[gear]]\nid = \"bio/symbiotes\"\nrating = 3\n";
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
            "id = \"low\"\noptions = [\"x\"]",
            "lifestyle `low`: unknown lifestyle option `x`",
        ),
        (
            "id = \"low\"\noptions = [\"cramped\", \"cramped\"]",
            "lifestyle `low`: lifestyle option `cramped` listed twice",
        ),
        (
            "id = \"traveler\"\nrolled = 7",
            "lifestyle `traveler`: needs a roll of 1 to 6",
        ),
        (
            "id = \"low\"\noptions = [\"safety-third\"]",
            "lifestyle `low`: lifestyle option `safety-third` is for an asset",
        ),
        (
            "id = \"low\"\n[[lifestyle.entertainment]]\nid = \"x\"",
            "lifestyle `low`: unknown entertainment `x`",
        ),
        (
            "id = \"low\"\n[[lifestyle.entertainment]]\nid = \"gym\"\npoints = 3",
            "lifestyle `low`: entertainment `gym`: takes 2 to 2 points",
        ),
        (
            "id = \"low\"\n[[lifestyle.entertainment]]\nid = \"gym\"\noptions = [\"cramped\"]",
            "lifestyle `low`: lifestyle option `cramped` is for a whole home",
        ),
    ] {
        let c = character("human", &format!("[[lifestyle]]\n{pick}"));
        assert_eq!(c.check(&rules), [problem]);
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
    let problems = character("human", picks).problems(rules).errors;
    problems
        .into_iter()
        .filter(|p| p.starts_with("lifestyle"))
        .collect()
}

#[test]
fn the_homes_the_books_print() {
    let rules = rules();
    // Run Faster p.227: the armory comes with the safehouse.
    let options = "options = [\"obscure\", \"safehouse\"]\n";
    let raised = "raised = { comforts = 1, neighborhood = 1 }";
    let safehouse = home("low", &format!("{options}{raised}"), &["armory"]);
    // Robyn's, with one point left.
    let books = home("commercial", "raised.security = 2", &["merchandise-goods"]);
    let books = format!("{books}detail = \"hard-copy books\"\n");
    let shack = home(
        "commercial",
        "",
        &[
            "merchandise-goods",
            "soy-processing-unit",
            "walk-in-freezer",
        ],
    );
    let shack = shack.replacen("goods\"\n", "goods\"\ndetail = \"food\"\n", 1);
    let suburb = home(
        "middle",
        "",
        &["patron-public", "public-transportation", "zen-den"],
    );
    let suburb = suburb.replacen("public\"\n", "public\"\ndetail = \"Museum\"\n", 1);
    let suburb = suburb.replacen("tation\"\n", "tation\"\ndetail = \"Seattle\"\n", 1);
    // Hard Targets p.140: the second one of two pays 400 for the cleaning alone.
    let team = home(
        "middle",
        "people = 2",
        &["shooting-range", "cleaning-pollution"],
    );
    // Hard Targets p.142, without its Dug a Hole for 2,000.
    let oubliette = home(
        "bolt-hole",
        "raised = { comforts = 1, security = 1 }",
        &["indoor-arboretum"],
    );
    for (pick, cost, points) in [
        (safehouse, 3_100, (2, 4)),
        (books, 9_600, (3, 4)),
        (shack, 8_000, (3, 4)),
        (suburb, 5_000, (4, 4)),
        (team, 3_425, (3, 4)),
        (oubliette, 1_700, (4, 4)),
    ] {
        assert_eq!(month(&rules, "human", &pick), cost, "{pick}");
        assert_eq!(report(&rules, &pick), Vec::<String>::new());
        let c = character("human", &pick);
        let LifestylePoints { spent, available } = c.lifestyle_points(&rules, &c.lifestyles[0]);
        assert_eq!((spent, available), points, "{pick}");
    }
}

#[test]
fn points_from_options() {
    let rules = rules();
    let points = |pick: &str| {
        let c = character("human", pick);
        c.lifestyle_points(&rules, &c.lifestyles[0]).available
    };
    // 3, at most doubled.
    let many = "options = [\"cramped\", \"dangerous-area\", \"obscure\", \"w-zone\"]";
    assert_eq!(points(&home("low", many, &[])), 6);
    assert_eq!(
        points(&home("low", "options = [\"corporate-owned\"]", &[])),
        0
    );
    // 1D6 + 2.
    assert_eq!(points(&home("traveler", "", &[])), 3);
    let thrifty = home("traveler", "rolled = 4\noptions = [\"thrifty\"]", &[]);
    assert_eq!(points(&thrifty), 4);
    assert_eq!(month(&rules, "human", &thrifty), 2_000);
}

#[test]
fn what_a_lifestyle_pays_for() {
    let rules = rules();
    let cost = |id: &str, e: &str| month(&rules, "human", &home(id, "", &[e]));
    assert_eq!(cost("low", "yard"), 2_000);
    assert_eq!(cost("squatter", "yard"), 550);
    // It ranks with Middle, but Commercial goods are free for Commercial alone.
    assert_eq!(cost("commercial", "gym"), 8_000);
    assert_eq!(cost("high", "walk-in-freezer"), 11_000);
    assert_eq!(cost("luxury", "candyman"), 101_000);
    // What a traveler finds comes with the place.
    assert_eq!(cost("traveler", "armory"), 3_000);
    // A raised level on the street is 50.
    let street = home("street", "raised = { comforts = 1, security = 1 }", &[]);
    assert_eq!(month(&rules, "human", &street), 100);
    let bolt_hole = home("bolt-hole", "months = 0", &[]);
    assert_eq!(character("human", &bolt_hole).nuyen_spent(&rules), 0);

    // Ten percent of the workshop's own cost, and 1,000 on top.
    let workshop = home("low", "", &["workshop"]);
    let options = "options = [\"cramped-workplace\", \"work-area-workplace\"]\n";
    let workshop = format!("{workshop}{options}");
    assert_eq!(month(&rules, "human", &workshop), 5_250);
}

#[test]
fn levels_fatigue_and_response() {
    let rules = rules();
    let with = |more: &str| character("human", &home("low", more, &[]));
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
    let secure = response("options = [\"extra-secure\"]");
    assert_eq!(secure, ("D", "1D6 × 10 minutes", false));
    let wild = response("options = [\"w-zone\", \"dangerous-area\"]");
    assert_eq!(wild, ("E", "2D6 hours", true));

    // Run Faster p.219: Sad Sam resists 9S.
    let allergy = |prevalence: &str, severity: &str| {
        let parts =
            format!("parts = {{ prevalence = \"{prevalence}\", severity = \"{severity}\" }}");
        format!("[[quality]]\nid = \"allergy\"\ndetail = \"A\"\n{parts}\n")
    };
    let sam = [
        home("street", "", &[]),
        allergy("common", "severe"),
        allergy("common", "moderate"),
    ];
    assert_eq!(fatigue(&character("human", &sam.concat())), (6, 3));
    let rare = [home("low", "", &[]), allergy("uncommon", "extreme")];
    assert_eq!(fatigue(&character("human", &rare.concat())), (2, 2));
    let high = [home("high", "", &[]), allergy("common", "extreme")];
    assert_eq!(fatigue(&character("human", &high.concat())), (0, 0));
}

#[test]
fn homes_help_at_home_only() {
    let rules = rules();
    let asset = |options: &str| {
        format!(
            "{}options = [{options}]\n",
            home("low", "", &["garage-car"])
        )
    };
    let two = "\"work-area-workplace\", \"work-area-workplace\", \"safety-third\"";
    // The second home adds nothing.
    let homes = format!("{}{}", asset(two), asset("\"work-area-workplace\""));
    let c = character(
        "human",
        &format!("{homes}{}", home("low", "", &["zen-den"])),
    );
    let mut found: Vec<_> = c
        .situational_dice(&rules)
        .iter()
        .map(|b| (b.when.unwrap(), b.by))
        .collect();
    found.sort();
    let expected = [
        ("in-the-equipped-workplace", 4),
        ("in-the-hazardous-workplace", -1),
        ("in-the-zen-den", 1),
    ];
    assert_eq!(found, expected);
    // Logic tests name the cramped home, the limit itself stays.
    let cramped = character("human", &home("low", "options = [\"cramped\"]", &[]));
    let pool = cramped.dice_pool(&rules, "computer", None).unwrap();
    let limits = pool.bonuses.iter().filter(|b| b.kind == BonusKind::Limit);
    let limits: Vec<_> = limits.map(|b| (b.when, b.by)).collect();
    assert_eq!(limits, [(Some("in-the-cramped-home"), -2)]);
}

#[test]
fn what_does_not_fit_is_reported() {
    let rules = rules();
    let sin =
        "[[quality]]\nid = \"sinner-layered\"\ndetail = \"Ares\"\nparts.sin = \"corporate\"\n";
    let corporate = home("low", "options = [\"corporate-owned\"]", &[]);
    assert_eq!(report(&rules, &format!("{corporate}{sin}")), [""; 0]);
    let workshop = home("low", "options = [\"obscure\"]", &["workshop"]);
    let shop = home("commercial", "", &[]);
    assert_eq!(report(&rules, &format!("{workshop}{shop}")), [""; 0]);
    for (picks, problem) in [
        (
            corporate,
            "low`: lifestyle option `corporate-owned` needs quality `sinner-layered` (corporate or corporate-limited)",
        ),
        (
            workshop,
            "low`: entertainment `workshop` needs a lifestyle `commercial`, this one or another",
        ),
        (
            home("low", "raised.security = 2", &[]),
            "low`: Security 4, at most 3",
        ),
        (
            home("low", "", &["gym", "zen-den"]),
            "low`: 4 lifestyle points spent, 3 available",
        ),
        (
            home("low", "", &["sports-court"]),
            "low`: entertainment `sports-court` needs a name",
        ),
        (
            home("bolt-hole", "", &["cleaning"]),
            "bolt-hole`: entertainment `cleaning` not with lifestyle `bolt-hole`",
        ),
        (
            home("low", "options = [\"thrifty\"]", &[]),
            "low`: lifestyle option `thrifty` only with lifestyle `traveler`",
        ),
        (
            home("street", "options = [\"w-zone\"]", &[]),
            "street`: lifestyle option `w-zone` Neighborhood is too low for it",
        ),
        (
            home("squatter", "options = [\"corporate-owned\"]", &[]),
            "squatter`: lifestyle option `corporate-owned` needs 3 lifestyle points at the start",
        ),
        (
            home("low", "", &["garage-car"]) + "options = [\"safety-third\"]\n",
            "low`: lifestyle option `safety-third` needs `tool/shop` or needs `tool/facility`",
        ),
    ] {
        assert_eq!(report(&rules, &picks), [format!("lifestyle `{problem}")]);
    }
    // The reputation counts for every home, but not the homes' own options.
    let drunk = home("low", "options = [\"angry-drunk\"]", &[]);
    let bar = home("low", "", &["local-bar-patron"]) + "detail = \"A\"\n";
    let both = report(&rules, &(drunk + &bar));
    assert_eq!(both.len(), 2, "{both:?}");
}

#[test]
fn the_advanced_rules_need_their_book() {
    let rules = rules();
    let core = |picks: &str| {
        let mut c = character("human", picks);
        c.rules.books.clear();
        c
    };
    let raised = core(&home("low", "raised.security = 1", &["gym"])).check(&rules);
    let has = |text: &str| raised.iter().any(|p| p.contains(text));
    assert!(has("raised levels: needs the book `rf`"), "{raised:?}");
    assert!(
        has("entertainment `gym`: not in the allowed books"),
        "{raised:?}"
    );
    // Core p.370.
    let street = core(&home("street", "options = [\"cramped\"]", &[]));
    let problem = "lifestyle `street`: lifestyle option `cramped` not with lifestyle `street`";
    assert!(street.problems(&rules).errors.contains(&problem.to_owned()));
    let advanced = report(&rules, &home("street", "options = [\"cramped\"]", &[]));
    assert_eq!(advanced, [""; 0]);
}

/// A point-buy human whose books have Hard Targets too.
fn with_hard_targets(picks: &str) -> Character {
    let mut c = character("human", picks);
    c.rules.allow_book("ht", true);
    c
}

/// The errors and the creation report of the homes.
fn all_problems(rules: &Rules, c: &Character) -> Vec<String> {
    let mut problems = c.check(rules);
    problems.extend(c.problems(rules).errors);
    problems.retain(|p| p.starts_with("lifestyle"));
    problems
}

#[test]
fn the_homes_hard_targets_prints() {
    let rules = rules();
    // Hard Targets p.142.
    let oubliette = home(
        "bolt-hole",
        "options = [\"dug-a-hole\"]\nraised = { comforts = 1, security = 1 }",
        &["indoor-arboretum"],
    );
    // Harte Ziele p.138.
    let chinatown = home(
        "low",
        "options = [\"rough-neighborhood\"]\nraised = { comforts = 1, security = 1, neighborhood = 1 }",
        &["railway-pass"],
    ) + "detail = \"A\"\n";
    let bought =
        |id: &str| format!("[[lifestyle.entertainment]]\nid = \"{id}\"\nwithout_points = true\n");
    let zoe = home(
        "high",
        "options = [\"corporate-owned\"]",
        &["armory", "patron-private-club"],
    ) + "detail = \"A\"\n"
        + &bought("private-room")
        + &bought("soy-processing-unit")
        + "[[quality]]\nid = \"sinner-layered\"\ndetail = \"A\"\nparts.sin = \"corporate\"\n";
    // Hard Targets p.140: a point for the second one.
    let team = home(
        "middle",
        "people = 2",
        &["gym", "shooting-range", "cleaning"],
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
    let options = "options = [\"cramped\", \"obscure\", \"dangerous-area\"]";
    // 2 at the start, 3 of options and one person more, at most 6 in all.
    let two = home("squatter", &format!("people = 2\n{options}"), &[]);
    assert_eq!(available(&with_hard_targets(&two)), 6);
    let five = two.replace("people = 2", "people = 5");
    assert_eq!(available(&with_hard_targets(&five)), 6);
    assert_eq!(available(&character("human", &five)), 4);
}

#[test]
fn entertainments_without_points() {
    let rules = rules();
    let bought = |id: &str, e: &str, more: &str| {
        let more = format!("without_points = true\ndetail = \"A\"\n{more}");
        with_hard_targets(&(home(id, "", &[e]) + &more))
    };
    for (id, e, more, cost) in [
        ("high", "armory", "", 11_000),
        // It costs nuyen with any lifestyle.
        ("low", "candyman", "", 3_000),
        ("street", "hunting-gathering", "points = 4", 60),
        ("commercial", "merchandise-goods", "points = 3", 28_000),
        // It comes with the place anyway.
        ("traveler", "armory", "", 3_000),
    ] {
        let c = bought(id, e, more);
        assert_eq!(c.lifestyle_costs(&rules)[0].month, cost, "{e}");
        assert_eq!(c.lifestyle_points(&rules, &c.lifestyles[0]).spent, 0);
        assert_eq!(all_problems(&rules, &c), [""; 0]);
    }
    let gym = bought("low", "gym", "");
    let problem = "lifestyle `low`: entertainment `gym` takes points below lifestyle `middle`";
    assert_eq!(all_problems(&rules, &gym), [problem]);
    let mut without = bought("high", "gym", "");
    without.rules.allow_book("ht", false);
    let problem = "lifestyle `high`: entertainment `gym` without points: needs the book `ht`";
    assert_eq!(without.check(&rules), [problem]);
}

#[test]
fn grids_come_with_the_lifestyle() {
    let rules = rules();
    for (id, cost, spent) in [("low", 2_300, 2), ("middle", 5_250, 1), ("high", 10_000, 0)] {
        let c = with_hard_targets(&home(id, "", &["local-grid", "global-grid"]));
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
        "street",
        "options = [\"w-zone\"]\nraised.neighborhood = 1",
        &[],
    );
    assert_eq!(problems(&wild), [""; 0]);
    let masters = home("low", "options = [\"no-masters\"]", &[]);
    assert_eq!(problems(&masters), [""; 0]);
    assert_eq!(month_of(&rules, &masters), 1_800);
    let gremlins = home("low", "options = [\"household-gremlins-2\"]", &[]);
    assert_eq!(problems(&gremlins), [""; 0]);
    assert_eq!(month_of(&rules, &gremlins), 1_400);
    let sin = "[[quality]]\nid = \"sinner-layered\"\ndetail = \"A\"\nparts.sin = \"corporate\"\n";
    for (picks, problem) in [
        (
            masters + sin,
            "low`: lifestyle option `no-masters` not with quality `sinner-layered` (corporate or corporate-limited)",
        ),
        (
            home("low", "options = [\"dug-a-hole\"]", &[]),
            "low`: lifestyle option `dug-a-hole` only with lifestyle `bolt-hole`",
        ),
        (
            gremlins.replace("low", "squatter"),
            "squatter`: lifestyle option `household-gremlins-2` Comforts & Necessities is too low for it",
        ),
    ] {
        assert_eq!(problems(&picks), [format!("lifestyle `{problem}")]);
    }
    let both = "options = [\"household-gremlins-1\", \"household-gremlins-2\"]";
    assert_eq!(problems(&home("low", both, &[])).len(), 2);

    // They build on Run Faster.
    let mut alone = with_hard_targets(&home("low", "options = [\"lax-security\"]", &[]));
    alone.rules.allow_book("rf", false);
    let problem = "lifestyle `low`: lifestyle option `lax-security`: needs the book `rf`";
    assert!(alone.check(&rules).contains(&problem.to_owned()));
}

fn month_of(rules: &Rules, picks: &str) -> u32 {
    with_hard_targets(picks).lifestyle_costs(rules)[0].month
}
