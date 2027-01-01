use super::*;
use crate::rules::SkillCategory;

/// A point-buy character with 4 in every attribute, and this in the file.
fn born(metatype: &str, picks: &str) -> Character {
    let head = format!(
        "name = \"A\"\nmetatype = \"metatype/{metatype}\"\ncreation.method = \"point-buy\"\nrules.books = [\"book/rf\"]\n"
    );
    let mut c = Character::from_toml(&(head + picks)).unwrap();
    c.attributes = NATURAL.map(|a| (a, 4)).into();
    c
}

#[test]
fn some_metavariants_are_faster() {
    let rules = rules();
    let moves = |metatype| {
        let d = born(metatype, "").derived(&rules);
        (d.walk, d.run, d.sprint_per_hit)
    };
    assert_eq!(moves("human"), (8, 16, 2));
    assert_eq!(moves("troll"), (8, 16, 1));
    assert_eq!(moves("wakyambi"), (12, 24, 3));
    assert_eq!(moves("satyr"), (8, 24, 3));
}

#[test]
fn natural_weapons_attack() {
    let rules = rules();
    let attacks = |c: &Character| -> Vec<_> {
        let attacks = c.natural_attacks(&rules).map(|(q, _, a)| {
            let dice = a.pool.map(|pool| pool.total());
            let damage = a.damage.unwrap().to_string();
            (q.id.clone(), dice, damage, a.ap, a.reach)
        });
        attacks.collect()
    };
    assert_eq!(attacks(&born("ork", "")), []);
    let fangs = |dice| {
        (
            QualityId::new("quality/fangs"),
            Some(dice),
            "5P".to_owned(),
            0,
            -1,
        )
    };
    assert_eq!(attacks(&born("hobgoblin", "")), [fangs(3)]);
    let horns = |dice| {
        (
            QualityId::new("quality/goring-horns"),
            dice,
            "6P".to_owned(),
            -1,
            0,
        )
    };
    assert_eq!(attacks(&born("minotaur", "")), [horns(None)]);
    let trained = |detail: &str| {
        let skill = "[[skill]]\nid = \"skill/exotic-melee-weapon\"\nrating = 2\n";
        born("minotaur", &format!("{skill}detail = {detail}"))
    };
    let named = trained("\"quality/goring-horns\"");
    assert_eq!(attacks(&named), [horns(Some(6))]);
    let own = trained("{ custom = \"Horns\" }");
    assert_eq!(attacks(&own), [horns(None)]);
}

#[test]
fn satyrs_kick_harder() {
    let rules = rules();
    let attacks = |metatype| -> Vec<_> {
        let c = born(metatype, "");
        let attacks = c.unarmed(&rules).into_iter();
        attacks.map(|a| (a.limb, a.damage)).collect()
    };
    assert_eq!(attacks("ork"), [(None, 4)]);
    assert_eq!(attacks("satyr"), [(None, 4), (Some("kick".to_owned()), 6)]);
}

#[test]
fn traits_change_armor_monitor_and_dice() {
    let rules = rules();
    let derived = |metatype| born(metatype, "").derived(&rules);
    let human = derived("human");
    assert_eq!(derived("giant").armor, human.armor + 2);
    let gnome = derived("gnome");
    assert_eq!(gnome.physical_monitor, human.physical_monitor - 2);
    assert_eq!(gnome.stun_monitor, human.stun_monitor);
    let situational = situational_of(&born("gnome", ""), &rules);
    for when in ["resisting-spells", "unresisted-spells"] {
        assert!(situational.contains(&(format!("condition/{when}"), 4)));
    }
    let dice = |metatype, skill: &str| {
        let c = born(metatype, "");
        skill_dice(&c, &rules, skill).total()
    };
    for (skill, less) in [("pistols", 1), ("gunnery", 1), ("sneaking", 0)] {
        let skill = format!("skill/{skill}");
        assert_eq!(dice("cyclops", &skill), dice("human", &skill) - less);
    }
}

#[test]
fn long_limbs_need_dearer_clothes() {
    let rules = rules();
    let cost = |metatype, gear: &str| born(metatype, gear).nuyen_spent(&rules);
    // Only the jacket itself, not what is in it.
    let jacket = "[[gear]]\nid = \"armor/armor-jacket\"\nquantity = 2\n[[gear.with]]\nid = \"protection/nonconductivity\"\nrating = 2\n";
    let plain = cost("elf", jacket);
    assert_eq!(cost("wakyambi", jacket), plain + 200);
    let knife = "[[gear]]\nid = \"blade/knife\"\n";
    assert_eq!(cost("wakyambi", knife), cost("elf", knife));
}

#[test]
fn traits_rule_out_what_they_do_not_go_with() {
    let rules = rules();
    let unmet = |metatype, picks: &str, id: &str| {
        let report = born(metatype, picks).creation_report(&rules);
        let unmet = format!("quality `quality/{id}`: requirements not met");
        report.errors.texts().contains(&unmet)
    };
    let gear = |id| format!("[[gear]]\nid = \"{id}\"\nrating = 1\n");
    assert!(!unmet("wakyambi", "", "celerity"));
    for id in ["bio/muscle-toner", "cyber/obvious-full-leg"] {
        assert!(unmet("wakyambi", &gear(id), "celerity"), "{id}");
    }
    assert!(unmet("giant", &gear("bio/orthoskin"), "bark-skin"));
    let resistance = "[[quality]]\nid = \"quality/magic-resistance\"\nrating = 1\n";
    assert!(!unmet("dwarf", resistance, "magic-resistance"));
    assert!(unmet("gnome", resistance, "magic-resistance"));
    assert!(unmet(
        "oni",
        &gear("bio/skin-pocket"),
        "striking-skin-pigmentation"
    ));
    assert!(unmet(
        "xapiri-thepe",
        &gear("bio/orthoskin"),
        "photometabolism"
    ));
    // Distinctive Style comes with Glamour.
    let bland = "[[quality]]\nid = \"quality/blandness\"\n";
    assert!(!unmet("elf", bland, "blandness"));
    assert!(unmet("dryad", bland, "blandness"));
}

fn picks(ids: &[&str]) -> String {
    let picks = ids.iter();
    let picks = picks.map(|id| format!("[[quality]]\nid = \"quality/{id}\"\n"));
    picks.collect()
}

#[test]
fn a_stigma_costs_dice_and_every_third_a_limit() {
    let rules = rules();
    let looks = ["cyclopean-eye", "shiva-arms", "satyr-legs"];
    let social = |c: &Character| {
        let etiquette = skill_dice(c, &rules, "skill/etiquette").total();
        (etiquette, c.limit(&rules, Limit::Social).total())
    };
    let (dice, limit) = social(&born("human", ""));
    for (n, less) in [(1, 0), (2, 0), (3, 1)] {
        let c = born("human", &picks(&looks[..n]));
        assert_eq!(social(&c), (dice - n as i32, limit - less));
    }
    assert_eq!(social(&born("nartaki", "")), (dice - 1, limit));
    let mental = |c: Character| c.limit(&rules, Limit::Mental).total();
    assert_eq!(
        mental(born("human", &picks(&looks))),
        mental(born("human", ""))
    );
}

#[test]
fn glamour_charms_but_does_not_scare() {
    let rules = rules();
    let (dryad, elf) = (born("dryad", ""), born("elf", ""));
    let social = rules.skills.iter();
    let social = social.filter(|s| s.category == SkillCategory::Social);
    for skill in social {
        let dice = |c| skill_dice(c, &rules, &skill.id).total();
        let more = i32::from(skill.id != SkillId::new("skill/intimidation"));
        assert_eq!(dice(&dryad), dice(&elf) + more, "{}", skill.id);
    }
    let limit = |c: &Character| c.limit(&rules, Limit::Social).total();
    assert_eq!(limit(&dryad), limit(&elf) + 2);
    assert!(
        dryad
            .quality_ids(&rules)
            .contains(&QualityId::new("quality/distinctive-style"))
    );
    assert!(
        !elf.quality_ids(&rules)
            .contains(&QualityId::new("quality/distinctive-style"))
    );
}

#[test]
fn daylight_tires_each_mental_attribute() {
    let rules = rules();
    let nocturna = born("nocturna", "");
    let by_day = |pool: DicePool| {
        let bonuses = pool.bonuses.iter();
        let bonuses = bonuses.filter(|b| b.when == Some("condition/in-daylight-hours"));
        bonuses.map(|b| b.by).sum::<i32>()
    };
    assert_eq!(by_day(nocturna.test_pool(&rules, Test::Composure)), -2);
    assert_eq!(by_day(nocturna.test_pool(&rules, Test::Defense)), -1);
    assert_eq!(
        by_day(nocturna.test_pool(&rules, Test::DamageResistance)),
        0
    );
    let skill = |id| by_day(skill_dice(&nocturna, &rules, id));
    assert_eq!(skill("skill/perception"), -1);
    assert_eq!(skill("skill/pistols"), 0);
}

#[test]
fn frugal_stomachs_make_living_cheaper() {
    let rules = rules();
    let home = "[[lifestyle]]\nid = \"lifestyle/low\"\n";
    let month = |metatype| born(metatype, home).lifestyle_costs(&rules)[0].month;
    assert_eq!(month("human"), 2000);
    assert_eq!(month("ogre"), 1600);
    assert_eq!(month("xapiri-thepe"), 1800);
}

const AMBIDEXTROUS: &str = "[[quality]]\nid = \"quality/ambidextrous\"\n";

/// What goes off the dice with each weapon for the off hand, and the Strength used.
fn off_hand(c: &Character) -> Vec<(i32, i32)> {
    let rules = rules();
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    let attacks = c.weapons(&rules).map(|(pick, gear, host)| {
        let attack = c.attack(&rules, pick, host, &gear.weapons[0]);
        let base = attack.pool.unwrap().base;
        let less = base.iter().find(|(part, _)| *part == BasePart::OffHand);
        (less.map_or(0, |(_, n)| *n), attack.strength)
    });
    attacks.collect()
}

fn held(id: &str, hand: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\nhand = \"{hand}\"\n")
}

#[test]
fn each_ambidextrous_adds_a_main_hand_to_four_arms() {
    let rules = rules();
    let hands = [
        "right",
        "left",
        "both",
        "second-left",
        "second-right",
        "second-both",
    ];
    let weapons = hands
        .map(|hand| held("weapon/ares-predator-v", hand))
        .concat();
    let penalties = |c: &Character| -> Vec<_> { off_hand(c).iter().map(|(n, _)| *n).collect() };
    let mut c = born("nartaki", &weapons);
    assert_eq!(penalties(&c), [0, -2, 0, -2, -2, -2]);
    let named = |hand: &str| format!("{AMBIDEXTROUS}hand = \"{hand}\"\n");
    let twice = named("second-left") + &named("left");
    c.qualities = born("nartaki", &twice).qualities;
    assert_eq!(penalties(&c), [0, 0, 0, 0, -2, 0]);
    assert_eq!(c.off_hands(&rules), [Side::SecondRight]);
    // Without the arms their weapons are held as usual.
    c.qualities.truncate(1);
    c.metatype = "metatype/human".to_owned();
    assert_eq!(penalties(&c), [0; 6]);
    c.main_hand = Side::SecondLeft;
    c.qualities.clear();
    assert_eq!(penalties(&c), [-2, 0, 0, 0, 0, 0]);
}

#[test]
fn ambidextrous_names_its_hand_only_with_four_arms() {
    let rules = rules();
    let problems = |metatype, hands: &[&str]| -> Vec<_> {
        let picks = hands.iter().map(|hand| match *hand {
            "" => AMBIDEXTROUS.to_owned(),
            hand => format!("{AMBIDEXTROUS}hand = \"{hand}\"\n"),
        });
        let errors = born(metatype, &picks.collect::<String>())
            .creation_report(&rules)
            .errors
            .texts();
        let own = errors
            .iter()
            .filter_map(|e| e.strip_prefix("quality `quality/ambidextrous`: "));
        own.map(str::to_owned).collect()
    };
    let none = Vec::<String>::new();
    assert_eq!(problems("human", &[""]), none);
    assert_eq!(
        problems("human", &["", "left"]),
        ["only once without a second pair of arms"]
    );
    assert_eq!(
        problems("nartaki", &["left", "second-left", "second-right"]),
        none
    );
    assert_eq!(problems("nartaki", &[""]), ["needs a hand"]);
    assert_eq!(problems("nartaki", &["right"]), ["names the main hand"]);
    let twice = AMBIDEXTROUS.repeat(2);
    assert_eq!(
        born("nartaki", &twice).check(&rules).texts(),
        ["quality `quality/ambidextrous`: listed twice"]
    );
    let mut c = born("nartaki", &(AMBIDEXTROUS.to_owned() + "hand = \"left\""));
    crate::edit::set_main_hand(&rules, &mut c, Side::Left);
    assert_eq!(c.qualities[0].hand, Some(Side::Right));
}

#[test]
fn cyberarms_replace_the_second_pair_too() {
    let rules = rules();
    let arm = "[[gear]]\nid = \"cyber/obvious-full-arm\"\nstrength = 7\nside = \"second-left\"\n";
    let blades = ["both", "second-both"]
        .map(|hand| held("weapon/katana", hand))
        .concat();
    let c = born("nartaki", &(arm.to_owned() + &blades));
    // (4 + 7) / 2, rounded up.
    assert_eq!(off_hand(&c), [(0, 4), (-2, 6)]);
    let missing = |c: &Character| {
        let errors = c.creation_report(&rules).errors.texts();
        errors
            .iter()
            .any(|e| e.contains("there is no second left arm"))
    };
    assert!(!missing(&c) && missing(&born("human", arm)));
    let mut c = born("nartaki", "");
    let limb = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    for id in ["cyber/obvious-full-arm", "cyber/obvious-full-leg"].repeat(4) {
        let side = c.side_for(&rules, limb(id));
        c.gear.push(GearPick {
            side,
            ..crate::edit::gear::new_pick(limb(id))
        });
    }
    let arms: Vec<_> = c.gear.iter().step_by(2).filter_map(|p| p.side).collect();
    assert_eq!(arms, Side::ALL);
    // A third leg has no place.
    assert_eq!(c.gear[5].side, Some(Side::Left));
}

fn quality(id: &str, more: &str) -> String {
    format!("[[quality]]\nid = \"quality/{id}\"\n{more}\n")
}

fn item(id: &str, more: &str) -> String {
    format!("[[gear]]\nid = \"{id}\"\n{more}\n")
}

/// Whether the quality is said to lack what it requires.
fn unmet(rules: &Rules, c: &Character, id: &str) -> bool {
    let problem = format!("quality `quality/{id}`: requirements not met");
    c.creation_report(rules).errors.texts().contains(&problem)
}

#[test]
fn lightning_reflexes_do_not_add_to_other_initiative_dice() {
    let rules = rules();
    let reflexes = quality("lightning-reflexes", "");
    let of = |picks: &str| {
        let c = born("human", picks);
        let initiative = c.derived(&rules).initiative;
        let defense = c.test_pool(&rules, Test::Defense).total();
        (initiative.base, initiative.dice, defense)
    };
    assert_eq!(of(""), (8, 1, 8));
    assert_eq!(of(&reflexes), (9, 2, 9));
    let wired = item("cyber/wired-reflexes", "rating = 1");
    let (base, dice, defense) = of(&wired);
    assert_eq!(of(&(reflexes + &wired)), (base, dice, defense + 1));
}

#[test]
fn tough_as_nails_adds_boxes_where_chosen() {
    let rules = rules();
    let boxes = |picks: &str| {
        let d = born("human", picks).derived(&rules);
        (d.physical_monitor, d.stun_monitor)
    };
    assert_eq!(boxes(""), (10, 10));
    let tough = quality("tough-as-nails", "parts.boxes = \"physical-3-stun-1\"");
    assert_eq!(boxes(&tough), (13, 11));
}

#[test]
fn nothing_raises_the_infirm_above_their_maximum() {
    let rules = rules();
    let infirm = |rating| quality("infirm", &format!("rating = {rating}"));
    let max = |c: &Character, a| c.attribute_max(&rules, a).unwrap();
    let weakest = born("human", &infirm(5));
    assert_eq!(max(&weakest, Attribute::Strength), 1);
    assert_eq!(max(&weakest, Attribute::Logic), 6);

    let toner = item("bio/muscle-toner", "rating = 3");
    let agility = |picks: &str| born("human", picks).attribute(&rules, Attribute::Agility);
    assert_eq!(agility(&toner), 7);
    assert_eq!(agility(&(toner + &infirm(1))), 5);
    // Nor a limb of their own.
    let arm = item("cyber/obvious-full-arm", "strength = 5\nside = \"left\"");
    let strength = |picks: &str| {
        let c = born("human", picks);
        c.limb_value(&rules, &c.gear[0], Attribute::Strength)
    };
    assert_eq!(strength(&arm), Some(5));
    assert_eq!(strength(&(arm + &infirm(3))), Some(3));
}

#[test]
fn a_wheelchair_has_its_own_rates_and_costs() {
    let rules = rules();
    let paraplegic = quality("paraplegic", "");
    let moves = |metatype| {
        let d = born(metatype, &paraplegic).derived(&rules);
        (d.walk, d.run)
    };
    assert_eq!([moves("human"), moves("satyr")], [(12, 16); 2]);

    let c = born("human", &paraplegic);
    let cost = |picks: &str| c.cost_of(&rules, &born("human", picks).gear[0], None);
    let bike = item("vehicle/dodge-scoot", "");
    assert_eq!(cost(&bike), 3150);
    let interface = "[[gear.with]]\nid = \"vehicle-mod/rigger-interface\"\n";
    let rigged = format!("{bike}{interface}");
    let plain = born("human", &rigged).gear[0].cost(&rules);
    assert_eq!(cost(&rigged), plain);
    let drone = item("drone/shiawase-kanmushi", "");
    assert_eq!(cost(&drone), born("human", &drone).gear[0].cost(&rules));

    // The refit is not given back.
    let before = born("human", &format!("{paraplegic}{bike}"));
    let after = born("human", &format!("{paraplegic}{rigged}"));
    let trade = after.trade_since(&before, &rules);
    assert_eq!((trade.bought, trade.gone), (plain - 3000, 0));
}

#[test]
fn eyes_and_astral_sight_decide_the_karma() {
    let rules = rules();
    let blind = |sight: &str| quality("blind", &format!("parts.sight = \"{sight}\""));
    let mage = "attributes.magic = 1\n[magic]\ntype = \"magic-type/magician\"\n";
    for (head, sight, fits) in [
        ("", "mundane", true),
        ("", "awakened", false),
        (mage, "awakened", true),
        (mage, "mundane", false),
    ] {
        let c = born("human", &format!("{head}{}", blind(sight)));
        assert_eq!(unmet(&rules, &c, "blind"), !fits, "{sight}");
    }
    let c = born("human", &blind("mundane"));
    let pistols = c
        .dice_pool(&rules, &SkillId::new("skill/pistols"), None)
        .unwrap();
    assert_eq!(pistols.bonuses.iter().map(|b| b.by).sum::<i32>(), -6);

    let albino = |eyes: &str| quality("albinism", &format!("parts.eyes = \"{eyes}\""));
    let eyes = item("cyber/cybereyes", "rating = 1");
    let albinos = [
        (albino("natural-eyes"), true),
        (albino("cybereyes"), false),
        (albino("natural-eyes") + &eyes, false),
        (albino("cybereyes") + &eyes, true),
    ];
    for (picks, fits) in albinos {
        let c = born("human", &picks);
        assert_eq!(unmet(&rules, &c, "albinism"), !fits, "{picks}");
    }
}

#[test]
fn eye_qualities_rule_each_other_out() {
    let rules = rules();
    let night = quality("night-vision", "");
    let c = born("human", &night);
    assert!(c.has_aid(&rules, crate::rules::Aid::LowLight));
    assert!(!unmet(&rules, &c, "night-vision"));
    let smartlink = item("cyber/smartlink", "");
    let c = born("human", &(night.clone() + &smartlink));
    assert!(unmet(&rules, &c, "night-vision"));
    let night_blind = quality("night-blindness", "");
    let c = born("human", &(night + &night_blind));
    assert!(unmet(&rules, &c, "night-vision") && unmet(&rules, &c, "night-blindness"));
    // What an elf sees by nature is no quality it has chosen.
    let elf = born("elf", &night_blind);
    assert!(!unmet(&rules, &elf, "night-blindness"));
    let dull = quality("reduced-sense", "parts.sense = \"sight\"");
    let c = born("human", &(night_blind + &dull));
    assert!(unmet(&rules, &c, "reduced-sense"));
}

const NATIONAL: &str = "[[quality]]\nid = \"quality/sinner-layered\"\nparts.sin = \"national\"\n";

#[test]
fn some_qualities_need_a_sin() {
    let rules = rules();
    let sin = |more: &str| item("identity/fake-sin", more);
    for (id, more) in [
        ("fame", "parts.fame = \"local\""),
        ("day-job", "rating = 1"),
        ("digital-doppelganger", ""),
    ] {
        let fits = |with: &str| !unmet(&rules, &born("human", &(quality(id, more) + with)), id);
        assert!(!fits("") && fits(NATIONAL) && fits(&quality("ex-con", "")));
        assert_eq!(fits(&sin("rating = 3")), id == "fame", "{id}");
        assert!(fits(&sin("rating = 4")) && !fits(&sin("rating = 4\nburned = true")));
    }
    let fund = quality("trust-fund", "parts.fund = \"high\"");
    assert!(unmet(
        &rules,
        &born("human", &(fund.clone() + &sin("rating = 6"))),
        "trust-fund"
    ));
    assert!(!unmet(
        &rules,
        &born("human", &(fund + NATIONAL)),
        "trust-fund"
    ));
    let erased = quality("erased", "");
    let with = |more: &str| unmet(&rules, &born("human", &format!("{erased}{more}")), "erased");
    assert!(!with("") && !with(&sin("rating = 4")));
    assert!(with(NATIONAL) && with(&quality("ex-con", "")));
    assert!(with(&quality("records-on-file", "rating = 1")));
}

#[test]
fn real_sins_and_being_erased_rule_each_other_out() {
    let rules = rules();
    let all = [
        ("sinner-layered", "parts.sin = \"national\""),
        ("volks-sin", "parts.sin = \"normal\""),
        ("ex-con", ""),
        ("erased", ""),
    ];
    for (id, more) in all {
        let alone = quality(id, more);
        assert!(!unmet(&rules, &born("human", &alone), id), "{id}");
        for (other, more) in all.into_iter().filter(|(other, _)| *other != id) {
            let c = born("human", &(alone.clone() + &quality(other, more)));
            assert!(unmet(&rules, &c, id), "{id} beside {other}");
        }
    }
}

#[test]
fn an_ex_con_has_a_criminal_sin_and_no_illegal_implants() {
    let rules = rules();
    let with = |more: &str| born("human", &(quality("ex-con", "") + more));
    let c = with("");
    assert_eq!(c.notoriety(&rules).total(), 1);
    assert!(!unmet(&rules, &c, "ex-con"));
    assert!(unmet(&rules, &with(NATIONAL), "ex-con"));
    // Restricted outside the body, legal within it.
    let fine = item("weapon/ares-predator-v", "") + &item("cyber/datajack", "");
    assert!(!unmet(&rules, &with(&fine), "ex-con"));
    let wired = item("cyber/wired-reflexes", "rating = 1");
    assert!(unmet(&rules, &with(&wired), "ex-con"));
}

#[test]
fn fame_and_being_erased_change_public_awareness() {
    let rules = rules();
    let fame = quality("fame", "parts.fame = \"global\"");
    let job = quality("day-job", "rating = 2");
    let c = born("human", &(fame.clone() + &job));
    assert_eq!(c.public_awareness(&rules).total(), 8);
    assert_eq!(c.salary(&rules), 25_000);
    assert_eq!(born("human", &job).salary(&rules), 2500);
    assert_eq!(born("human", &fame).salary(&rules), 0);
    let c = born("human", &(fame + &quality("erased", "")));
    assert_eq!(c.public_awareness(&rules).total(), 1);
    let c = born("human", &quality("erased", ""));
    assert_eq!(c.public_awareness(&rules).total(), 0);

    let kept = |home: &str| {
        let home = format!(
            "{}[[lifestyle]]\nid = \"lifestyle/{home}\"\n",
            quality("erased", "")
        );
        let errors = born("human", &home).creation_report(&rules).errors;
        !errors.texts().iter().any(|e| e.contains("erased"))
    };
    assert!(kept("high") && kept("middle\"\nmonths = 6\nname = \"A"));
    assert!(!kept("high\"\nmonths = 2\nname = \"A"));
}

#[test]
fn a_trust_fund_pays_one_home() {
    let rules = rules();
    let fund = quality("trust-fund", "parts.fund = \"middle\"") + NATIONAL;
    let home = |id: &str, more: &str| format!("[[lifestyle]]\nid = \"lifestyle/{id}\"\n{more}\n");
    let costs = |homes: &str| {
        let c = born("human", &format!("{fund}{homes}"));
        let costs = c.lifestyle_costs(&rules).into_iter();
        costs.map(|c| (c.month, c.total)).collect::<Vec<_>>()
    };
    let middle = home("middle", "");
    assert_eq!(costs(&middle), [(0, 0)]);
    let two = home("low", "") + &middle + &middle;
    assert_eq!(costs(&two), [(2000, 2000), (0, 0), (5000, 5000)]);
    assert_eq!(costs(&home("middle", "months = 3")), [(0, 10_000)]);
    assert_eq!(costs(&home("middle", "people = 2")), [(2750, 2750)]);

    // Bought in play too, but not a second one.
    let mut c = born("human", &fund);
    c.career = Some(Career::new(c.clone()));
    let spent = |c: &Character| c.nuyen_spent(&rules);
    let before = spent(&c);
    let mut buy = || {
        c.change_in_play(&rules, InPlay::Edited, |c| {
            c.lifestyles
                .push(LifestylePick::new("lifestyle/middle".into()));
        });
        spent(&c) - before
    };
    assert_eq!([buy(), buy()], [0, 5000]);
}
