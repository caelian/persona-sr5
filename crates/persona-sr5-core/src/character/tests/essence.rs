use super::*;

const EYES: &str = "[[gear]]\nid = \"cyber/cybereyes\"\nrating = 4\n";
const RIG: &str = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 2\n";

/// Brick (point-buy) of the magic type, bought up to `magic`, with the implants.
fn brick(kind: &str, magic: u8, gear: &str) -> Character {
    let kind = format!("type = \"{kind}\"");
    let text = magical(BRICK, &kind, &format!("magic = {magic}\n"));
    Character::from_toml(&(text + "\n" + gear)).unwrap()
}

fn mundane(gear: &str) -> Character {
    Character::from_toml(&format!("{BRICK}\n{gear}")).unwrap()
}

/// The natural rating, its maximum and its Karma.
fn magic(c: &Character, rules: &Rules) -> (u8, u8, u32) {
    let a = Attribute::Magic;
    let max = c.attribute_max(rules, a).unwrap();
    (c.natural(rules, a), max, c.attribute_karma(rules, a))
}

fn about_essence(c: &Character, rules: &Rules) -> Vec<String> {
    let report = c.creation_report(rules);
    let lines = report
        .errors
        .texts()
        .into_iter()
        .chain(report.warnings.texts());
    lines.filter(|l| l.starts_with("Essence")).collect()
}

#[test]
fn essence_counts_grades_exactly() {
    let rules = rules();
    let essence = |gear: &str| mundane(gear).essence(&rules).to_string();
    assert_eq!(essence(""), "6");
    assert_eq!(essence(EYES), "5.5");
    let jack = |grade: &str| essence(&format!("[[gear]]\nid = \"cyber/datajack\"\n{grade}"));
    assert_eq!(jack(""), "5.9");
    assert_eq!(jack("grade = \"alphaware\""), "5.92");
    assert_eq!(jack("grade = \"used\""), "5.875");
    assert_eq!(jack("quantity = 2"), "5.8");
    // Parts of cybereyes use Capacity, in natural eyes they cost Essence.
    let part = "id = \"cyber/low-light-vision\"\n";
    assert_eq!(essence(&format!("{EYES}[[gear.with]]\n{part}")), "5.5");
    assert_eq!(essence(&format!("[[gear]]\n{part}")), "5.9");
}

#[test]
fn grades_change_price_and_availability_of_the_parts_too() {
    let rules = rules();
    let part = "[[gear.with]]\nid = \"cyber/low-light-vision\"\n";
    let of = |grade: &str| {
        let c = mundane(&format!("{EYES}grade = \"{grade}\"\n{part}"));
        let avail = c.gear[0].availability(&rules).number;
        (c.nuyen_spent(&rules), avail)
    };
    assert_eq!(of("standard"), (15_500, 12));
    assert_eq!(of("alphaware"), (18_600, 14));
    assert_eq!(of("used"), (11_625, 8));
    // The commlink in an implant has no grade.
    let link = "[[gear]]\nid = \"cyber/commlink\"\ngrade = \"alphaware\"\n\
        [[gear.with]]\nid = \"device/renraku-sensei\"\n";
    let link = mundane(link);
    assert_eq!(link.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(link.nuyen_spent(&rules), 2400 + 1000);
    // A part's availability is reported at the implant's grade.
    let duplicate = "[[gear.with]]\nid = \"cyber/retinal-duplication\"\nrating = 1\n";
    let errors = |grade: &str| {
        let c = mundane(&format!("{EYES}grade = \"{grade}\"\n{duplicate}"));
        let errors = c.creation_report(&rules).errors.texts();
        let about = errors.into_iter().filter(|e| e.contains("availability"));
        about.collect::<Vec<_>>()
    };
    assert_eq!(errors("used"), Vec::<String>::new());
    let unavailable = "gear `cyber/retinal-duplication`: availability 16, at most 12";
    assert_eq!(errors("standard"), [unavailable]);
}

#[test]
fn essence_loss_comes_off_before_karma() {
    let rules = rules();
    // The three examples of the ruling.
    let mage = "type = \"magic-type/magician\"\ntradition = \"tradition/hermetic\"";
    let text = magical(PRIORITY, mage, "magic = 6\n").replacen("magic = \"E\"", "magic = \"B\"", 1);
    let bare = &text[..text.find("[[gear]]").unwrap()];
    let priority = Character::from_toml(&format!("{bare}{EYES}")).unwrap();
    assert_eq!(priority.magic_start(&rules), Some((Attribute::Magic, 4)));
    assert_eq!(magic(&priority, &rules), (5, 5, 45));
    assert_eq!(
        magic(&brick("magic-type/magician", 6, EYES), &rules),
        (5, 5, 75)
    );
    let much = format!("{EYES}{RIG}");
    assert_eq!(
        magic(&brick("magic-type/magician", 4, &much), &rules),
        (3, 3, 30)
    );

    // Removing the implants gives everything back.
    let mut c = brick("magic-type/magician", 4, &much);
    c.gear.clear();
    assert_eq!(magic(&c, &rules), (4, 6, 45));
    c.set_natural(&rules, Attribute::Magic, 2);
    assert_eq!(c.attributes[&Attribute::Magic], 2);

    // An adept's Power Points go with it, other attributes stay.
    let adept = brick("magic-type/adept", 4, EYES);
    assert_eq!(adept.power_points(&rules).1, 3.0);
    let body = Attribute::Body;
    assert_eq!(adept.natural(&rules, body), adept.attributes[&body]);
    let above = brick("magic-type/magician", 7, EYES)
        .creation_report(&rules)
        .errors
        .texts();
    assert!(above.contains(&"Magic: above maximum 5".to_owned()));
}

#[test]
fn conversion_keeps_the_reduced_rating() {
    let rules = rules();
    for (bought, gear) in [(4, EYES.to_owned()), (4, format!("{EYES}{RIG}"))] {
        let mut c = brick("magic-type/magician", bought, &gear);
        let before = c.natural(&rules, Attribute::Magic);
        c.convert_from_point_buy(&rules, false);
        assert!(c.magic_option(&rules).is_some());
        assert_eq!(c.natural(&rules, Attribute::Magic), before);
        let wrong = |e: &String| e.contains("Magic:");
        assert!(!c.check(&rules).texts().iter().any(wrong));
        assert!(!c.creation_report(&rules).errors.texts().iter().any(wrong));
    }
}

#[test]
fn too_little_essence_burns_out_or_kills() {
    let rules = rules();
    let rig = "[[gear]]\nid = \"cyber/control-rig\"\nrating = 3\n";
    // 3 + 2 + 0.5: 0.5 left.
    let burned = brick("magic-type/magician", 1, &format!("{rig}{RIG}{EYES}"));
    assert!(burned.burned_out(&rules));
    assert_eq!(burned.magic_attribute(&rules), None);
    assert!(!burned.skill_id_available(&rules, &SkillId::new("skill/spellcasting")));
    let lines = about_essence(&burned, &rules);
    assert_eq!(lines, ["Essence: burned out at 0.5, mundane for good"]);
    // Anything past 5 lost does it, in every method (ruling, user); exactly 5 doesn't.
    let datajack = "[[gear]]\nid = \"cyber/datajack\"\n";
    for (implants, out) in [("", false), (datajack, true)] {
        let mut c = brick("magic-type/magician", 6, &format!("{rig}{RIG}{implants}"));
        assert_eq!(c.burned_out(&rules), out);
        c.convert_from_point_buy(&rules, false);
        assert_eq!(c.burned_out(&rules), out);
    }
    // Exceptional Attribute: maximum 7, so 1 is left (ruling, user).
    let exceptional =
        "[[quality]]\nid = \"quality/exceptional-attribute\"\nattribute = \"magic\"\n";
    let gear = format!("{rig}{RIG}{datajack}{exceptional}");
    let c = brick("magic-type/magician", 6, &gear);
    assert_eq!(c.attribute_max(&rules, Attribute::Magic), Some(1));
    assert!(!c.burned_out(&rules));
    // Magic 0 below a maximum above 0 can be regained.
    let empty = brick("magic-type/magician", 1, EYES);
    assert_eq!(empty.natural(&rules, Attribute::Magic), 0);
    assert!(!empty.burned_out(&rules));
    assert!(empty.skill_id_available(&rules, &SkillId::new("skill/spellcasting")));
    // Resonance works the same (ruling, user).
    let techno = |gear: &str| {
        let text = magical(
            BRICK,
            "type = \"magic-type/technomancer\"",
            "resonance = 1\n",
        );
        Character::from_toml(&(text + "\n" + gear)).unwrap()
    };
    let empty = techno(EYES);
    assert_eq!(empty.natural(&rules, Attribute::Resonance), 0);
    assert_eq!(empty.magic_attribute(&rules), Some(Attribute::Resonance));
    assert!(techno(&format!("{rig}{RIG}{EYES}")).burned_out(&rules));

    let dead = mundane(&format!("{rig}{rig}"));
    let lines = about_essence(&dead, &rules);
    assert_eq!(lines, ["Essence: 0 left, must stay above 0"]);
    assert!(about_essence(&mundane(&format!("{rig}{RIG}{EYES}")), &rules).is_empty());
}

#[test]
fn qualities_change_the_essence_cost() {
    let rules = rules();
    let essence = |kind: Option<&str>, picks: &str| {
        let gear = format!("{EYES}{picks}");
        let c = kind.map_or_else(|| mundane(&gear), |k| brick(k, 4, &gear));
        c.essence(&rules).to_string()
    };
    let sensitive = "[[quality]]\nid = \"quality/sensitive-system\"\n";
    assert_eq!(essence(None, sensitive), "5");
    let way = "[[quality]]\nid = \"quality/burnouts-way\"\n";
    assert_eq!(essence(Some("magic-type/adept"), way), "5.6");
    // Bioware too.
    let skin = "[[gear]]\nid = \"bio/orthoskin\"\nrating = 4\n";
    assert_eq!(
        essence(Some("magic-type/adept"), &format!("{skin}{way}")),
        "4.8"
    );
    // Other grades stay as they are.
    let used = "[[gear]]\nid = \"cyber/datajack\"\ngrade = \"used\"\n";
    assert_eq!(
        essence(Some("magic-type/adept"), &format!("{used}{way}")),
        "5.475"
    );
}

#[test]
fn social_limit_uses_essence_rounded_up() {
    let rules = rules();
    let part = |gear: &str| {
        let c = mundane(gear);
        let Base::Limit([.., essence]) = c.limit(&rules, Limit::Social).base else {
            unreachable!()
        };
        essence.1
    };
    assert_eq!(part(""), 6);
    assert_eq!(part(EYES), 6);
    assert_eq!(part(&format!("{EYES}{RIG}")), 4);
}

#[test]
fn state_of_purity_needs_all_essence() {
    let rules = rules();
    let errors = |gear: &str| {
        let kind =
            "type = \"magic-type/adept\"\npower = [{ id = \"adept-power/state-of-purity\" }]";
        let text = magical(BRICK, kind, "magic = 3\n") + "\n" + gear;
        let c = Character::from_toml(&text).unwrap();
        let errors = c.creation_report(&rules).errors.texts();
        errors.iter().filter(|e| e.contains("requirements")).count()
    };
    assert_eq!((errors(""), errors(EYES)), (0, 1));
}

#[test]
fn cybereyes_replace_natural_vision() {
    let rules = rules();
    // Brick is a troll.
    let sees = |gear: &str| {
        let c = mundane(gear);
        let granted = c.granted_qualities(&rules);
        granted
            .iter()
            .any(|q| &**q.id == "quality/thermographic-vision")
    };
    assert!(sees(""));
    assert!(sees("[[gear]]\nid = \"cyber/flare-compensation\"\n"));
    assert!(!sees(EYES));
}

#[test]
fn implants_help_without_being_worn() {
    let rules = rules();
    let gear = "[[gear]]\nid = \"cyber/voice-modulator\"\nrating = 2\n\
        [[gear]]\nid = \"cyber/control-rig\"\nrating = 1\n[[gear]]\nid = \"cyber/damper\"\n\
        [[gear]]\nid = \"cyber/vision-enhancement\"\nrating = 1\n\
        [[gear]]\nid = \"vision/glasses\"\nrating = 2\n\
        [[gear.with]]\nid = \"vision/enhancement\"\nrating = 2\n";
    let (with, without) = (mundane(gear), mundane(""));
    assert_eq!(with.check(&rules).texts(), Vec::<String>::new());
    let dice = |c: &Character, skill| skill_dice(c, &rules, skill).total();
    let more = dice(&with, "skill/impersonation") - dice(&without, "skill/impersonation");
    assert_eq!(more, 2);
    let driving = skill_dice(&with, &rules, "skill/pilot-ground-craft");
    let jumped = |by| vec![(Some("condition/jumped-in".to_owned()), by)];
    assert!(of(&driving, BonusKind::Dice).contains(&jumped(1)[0]));
    assert_eq!(of(&driving, BonusKind::Limit), jumped(1));
    assert_eq!(of(&driving, BonusKind::Threshold), jumped(-1));
    let sonic = ("condition/resisting-sonic-attacks".to_owned(), 2);
    assert!(situational_of(&with, &rules).contains(&sonic));
    // The better of the implant and the glasses.
    let seeing = skill_dice(&with, &rules, "skill/perception");
    let by_sight = (Some("condition/noticing-by-sight".to_owned()), 2);
    assert_eq!(of(&seeing, BonusKind::Limit), [by_sight]);
}

#[test]
fn implant_problems() {
    let rules = rules();
    for (gear, problem) in [
        (
            "[[gear]]\nid = \"cyber/commlink\"\n",
            "gear `cyber/commlink`: needs one commlink",
        ),
        (
            "[[gear]]\nid = \"cyber-ocular\"\n",
            "unknown gear `cyber-ocular`",
        ),
        (
            "[[gear]]\nid = \"cyber/ocular-drone\"\n",
            "gear `cyber/ocular-drone`: is only sold as a part",
        ),
        (
            "[[gear]]\nid = \"device/trodes\"\ngrade = \"used\"\n",
            "gear `device/trodes`: takes no grade",
        ),
        (
            "[[gear]]\nid = \"cyber/datajack\"\nstowed = true\n",
            "gear `cyber/datajack`: is not worn",
        ),
        (
            &format!("{EYES}[[gear]]\nid = \"cyber/smartlink\"\n"),
            "gear `cyber/smartlink`: belongs into `cyber/cybereyes`",
        ),
        (
            &format!("{EYES}{EYES}"),
            "gear `cyber/cybereyes`: only one goes in",
        ),
        (
            &format!("{EYES}quantity = 2\n"),
            "gear `cyber/cybereyes`: only one goes in",
        ),
        (
            &format!("{EYES}[[gear.with]]\nid = \"cyber/smartlink\"\ngrade = \"used\"\n"),
            "gear `cyber/smartlink`: takes no grade",
        ),
    ] {
        assert_eq!(mundane(gear).check(&rules).texts(), [problem], "{gear}");
    }
}

#[test]
fn a_broken_rating_does_not_overflow() {
    let rules = rules();
    let mut c = brick("magic-type/magician", u8::MAX, EYES);
    c.check(&rules).texts();
    c.creation_report(&rules);
    c.convert_from_point_buy(&rules, false);
}

#[test]
fn what_goes_into_a_cybergun_costs_essence_or_the_capacity_of_the_limb() {
    let rules = rules();
    let gun = "id = \"cyber/light-pistol\"\n";
    let parts = |path: &str| {
        let part = |id: &str| format!("[[{path}]]\nid = \"{id}\"\n");
        part("cyber/silencer") + &part("cyber/external-clip-port")
    };
    let mut c = mundane(&format!("[[gear]]\n{gun}{}", parts("gear.with")));
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(c.essence(&rules).to_string(), "5.65");
    assert_eq!(c.nuyen_spent(&rules), 5_900);
    c.gear[0].grade = Grade::Alphaware;
    assert_eq!(c.essence(&rules).to_string(), "5.72");

    // 4 for the gun, 2 and 1 for the parts.
    let in_arm = |arm: &str| {
        let parts = parts("gear.with.with");
        let arm = format!("[[gear]]\nid = \"{arm}\"\nside = \"left\"\n");
        mundane(&format!("{arm}[[gear.with]]\n{gun}{parts}"))
    };
    let c = in_arm("cyber/synthetic-full-arm");
    assert_eq!(c.check(&rules).texts(), Vec::<String>::new());
    assert_eq!(c.gear[0].capacity_used(&rules), 7);
    assert_eq!(c.essence(&rules).to_string(), "5");
    let problem = "gear `cyber/synthetic-lower-arm`: parts need 7 Capacity, 5 available";
    assert_eq!(
        in_arm("cyber/synthetic-lower-arm").check(&rules).texts(),
        [problem]
    );
}
