use super::*;

fn pick(rules: &Rules, id: &str) -> GearPick {
    new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
}

#[test]
fn areas_have_the_columns_their_items_need() {
    let (rules, mut c) = rules_and_human();
    let columns = |c: &Character, area| {
        let of = Columns::of(&rules, c, area);
        (of.rating, of.quantity, of.worn)
    };
    let wifi = |c: &Character| Columns::of(&rules, c, GearArea::Electronics).wifi;
    assert_eq!(columns(&c, GearArea::Electronics), (false, false, false));
    // Glasses are worn, so bought singly, and sold by their Capacity.
    c.gear.push(pick(&rules, "vision/glasses"));
    assert_eq!(columns(&c, GearArea::Electronics), (true, false, true));
    // A scope has no Rating of its own, but its part does.
    c.gear = vec![pick(&rules, "vision/imaging-scope")];
    assert_eq!(columns(&c, GearArea::Electronics), (false, true, false));
    assert!(!wifi(&c));
    c.gear[0].with.push(pick(&rules, "vision/enhancement"));
    assert_eq!(columns(&c, GearArea::Electronics), (true, true, false));
    assert!(wifi(&c));
    assert_eq!(columns(&c, GearArea::Armor), (false, false, false));
    // Implants are bought singly, the clips in the port of a cybergun are not.
    let mut gun = pick(&rules, "cyber/hold-out");
    gun.with.push(pick(&rules, "cyber/external-clip-port"));
    c.gear = vec![gun];
    assert_eq!(columns(&c, GearArea::Implants), (false, false, false));
    c.gear[0].with[0]
        .with
        .push(pick(&rules, "accessory/spare-clip"));
    assert_eq!(columns(&c, GearArea::Implants), (false, true, false));
}

#[test]
fn offers_name_price_and_availability() {
    let (rules, mut c) = rules_and_human();
    c.gear_karma = 1;
    let offers = GearArea::ALL.map(|area| offers(&rules, &c, area, 2000));
    assert_eq!(
        offers.each_ref().map(Vec::len),
        [68, 34, 115, 17, 93, 29, 41, 78]
    );
    let offers = offers.concat();
    let offer = |label: &str| offers.iter().find(|o| o.label == label).unwrap();
    let link = offer("Renraku Sensei");
    assert_eq!(link.note, "Device 3 · Avail 6 · 1,000¥");
    assert_eq!((link.affordable, link.avail), (Some(true), Some((6, 12))));
    let sin = offer("Fake SIN");
    assert_eq!(sin.note, "Avail 3F · from 2,500¥");
    assert_eq!(sin.affordable, Some(false));
    let jack = offer("Datajack");
    assert_eq!(jack.note, "Essence 0.1 · Avail 2 · 1,000¥");
    // Parts are bought on the item they go into.
    assert!(!offers.iter().any(|o| o.label == "Sim module"));
    assert!(offers.iter().all(|o| o.group.is_some()));
    // With cybereyes nothing more goes into the natural ones.
    c.gear = vec![pick(&rules, "cyber/cybereyes")];
    let offers = self::offers(&rules, &c, GearArea::Implants, 2000);
    let eyes = |o: &&Offer| o.group.as_deref() == Some("Eyeware");
    assert_eq!(offers.iter().filter(eyes).count(), 0);
}

#[test]
fn items_are_bought_once_their_choices_are_made() {
    let (rules, _) = rules_and_human();
    let buy = |pick: &GearPick, text: &str| {
        finished(&rules, pick.gear(&rules).unwrap(), None, pick, text)
    };
    let mut sin = pick(&rules, "identity/fake-sin");
    sin.rating = Some(4);
    assert_eq!(buy(&sin, " "), Err(not_typed("Name")));
    let bought = buy(&sin, " Jane Doe ").unwrap();
    assert_eq!(bought.detail, Some(Picked::custom("Jane Doe")));
    assert_eq!(bought.cost(&rules), 10_000);

    let mut kit = pick(&rules, "tool/kit");
    assert_eq!(buy(&kit, ""), Err(not_chosen("Skill")));
    kit.skill = Some("skill/first-aid".into());
    assert_eq!(buy(&kit, ""), Ok(kit.clone()));

    let clothing = pick(&rules, "clothing/clothing");
    let price = |text| buy(&clothing, text).map(|p| p.price);
    assert_eq!(price(""), Ok(None));
    assert_eq!(price("1500"), Ok(Some(1500)));
    assert_eq!(price("1.5"), Err(whole_nuyen().into()));
    assert!(price("999999").unwrap_err().starts_with("Costs"));
}

#[test]
fn qi_foci_are_bought_once_their_power_is_complete() {
    let (rules, _) = rules_and_human();
    let gear = rules.gear.iter().find(|g| g.id == "focus/qi").unwrap();
    let mut focus = new_pick(gear);
    let buy = |pick: &GearPick, text| finished(&rules, gear, None, pick, text);
    let lowest = |id: &str| {
        let mut powers = rules.adept_powers.iter();
        lowest_power(powers.find(|p| p.id == id).unwrap())
    };
    assert_eq!(buy(&focus, ""), Err(not_chosen("Power")));
    set_power(&rules, &mut focus, lowest("adept-power/improved-ability"));
    assert_eq!(buy(&focus, ""), Err(not_chosen("Skill")));
    assert_eq!(
        effects_text(&rules, &focus),
        "Gives you Improved Ability (Skill) 1 while it is active"
    );
    focus.power.as_mut().unwrap().skill = Some("skill/blades".into());
    set_power_level(&rules, &mut focus, 2);
    assert_eq!(focus.rating, Some(4));
    assert_eq!(buy(&focus, "").as_ref(), Ok(&focus));
    assert_eq!(
        effects_text(&rules, &focus),
        "Gives you Improved Ability (Blades) 2 while it is active · Blades +2 dice"
    );
    set_power(&rules, &mut focus, lowest("adept-power/improved-sense"));
    assert_eq!(buy(&focus, ""), Err(not_typed("Name")));
    let power = buy(&focus, "Thermographic").unwrap().power.unwrap();
    assert_eq!(power.detail, Some(Picked::custom("Thermographic")));
    // Only a listed one has effects, also when own text sounds the same.
    let own = buy(&focus, "Direction Sense").unwrap();
    assert!(!effects_text(&rules, &own).contains("Navigation"));
    let power = focus.power.as_mut().unwrap();
    power.detail = Some(Picked::listed("direction-sense"));
    let listed = buy(&focus, "typed before").unwrap();
    assert!(effects_text(&rules, &listed).ends_with(" · Navigation +2 dice"));
    let power = pick(&rules, "focus/power");
    assert_eq!(
        effects_text(&rules, &power),
        "+1 die on every test with Magic"
    );
}

#[test]
fn implants_say_what_they_do_and_when_they_do_not_fit() {
    let (rules, mut c) = rules_and_human();
    let text = |id: &str, rating| {
        let mut pick = pick(&rules, id);
        pick.rating = rating;
        effects_text(&rules, &pick)
    };
    assert_eq!(text("bio/cats-eyes", None), "Low-Light Vision");
    assert_eq!(
        text("cyber/wired-reflexes", Some(2)),
        "Reaction +2 · Initiative dice +2D6 · Doesn't work with Adrenaline pump, \
            Suprathyroid gland, Synaptic booster"
    );
    assert_eq!(
        text("bio/tailored-pheromones", Some(1))
            .matches("+1 die")
            .count(),
        1
    );
    assert!(text("bio/pain-editor", None).contains("· No wound modifiers ·"));
    assert!(text("bio/symbiotes", Some(1)).contains("Monthly upkeep below a High lifestyle +200¥"));
    let wifi = |id: &str, offline| {
        let pick = GearPick {
            offline,
            ..pick(&rules, id)
        };
        wifi_text(&rules, &pick)
    };
    assert_eq!(
        wifi("vision/enhancement", false),
        "Needs WiFi: Noticing by sight +1 die"
    );
    assert_eq!(
        wifi("cyber/wired-reflexes", true),
        "Off without WiFi: Works with Reaction enhancers, together beyond +4"
    );
    assert_eq!(
        wifi("cyber/datajack", false),
        "Needs WiFi: Noise reduction 1"
    );
    assert_eq!(wifi("cyber/tooth-compartment", false), "");
    // None falls back to the name in the code.
    for gear in rules.gear.iter().filter(|g| g.is_implant()) {
        let text = text(&gear.id, gear.ratings.map(|[min, _]| min));
        assert!(!text.contains("Id(") && !text.contains("{ "), "{text}");
    }

    let mut recorder = pick(&rules, "bio/reflex-recorder");
    let gear = recorder.gear(&rules).unwrap();
    let buy = |pick: &GearPick, text| finished(&rules, gear, None, pick, text);
    let open = effects_text(&rules, &recorder);
    assert_eq!(open, "Doesn't work with Skillwires");
    recorder.skill = Some("skill/exotic-melee-weapon".into());
    assert_eq!(buy(&recorder, ""), Err(not_typed("Name")));
    let own = buy(&recorder, "Lasso").unwrap().detail;
    assert_eq!(own, Some(Picked::custom("Lasso")));
    let uses = gear_details(&rules, &c, &recorder);
    assert!(uses.iter().any(|(_, id)| id == "weapon/monofilament-whip"));

    let reason = |c: &Character, id| barred(&rules, c, &pick(&rules, id));
    c.gear = vec![pick(&rules, "bio/cats-eyes"), pick(&rules, "bio/orthoskin")];
    assert_eq!(reason(&c, "bio/orthoskin").unwrap(), "Only one goes in");
    let eyes = reason(&c, "cyber/cybereyes").unwrap();
    assert_eq!(eyes, "No place beside Cat's eyes");
    assert_eq!(reason(&c, "cyber/dermal-plating"), None);
    c.qualities.push(QualityPick {
        id: "quality/sensitive-system".into(),
        ..Default::default()
    });
    let rejected = reason(&c, "bio/muscle-toner").unwrap();
    assert_eq!(rejected, "Sensitive System rejects bioware");
    assert_eq!(reason(&c, "cyber/datajack"), None);
}

#[test]
fn limbs_take_some_parts_twice() {
    let (rules, _) = rules_and_human();
    let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
    let twice = |part, host| of_use_twice(gear(part), gear(host));
    assert!(twice(
        "cyber/smuggling-compartment",
        "cyber/obvious-full-arm"
    ));
    assert!(!twice("cyber/limb-armor", "cyber/obvious-full-arm"));
    assert!(!twice("device/sim-module", "device/meta-link"));
    // A vehicle runs only those for itself.
    let (evasion, targeting) = ("software/evasion-autosoft", "software/targeting-autosoft");
    assert!(twice(evasion, "device/radio-shack-remote-controller"));
    assert!(!twice(evasion, "drone/steel-lynx") && twice(targeting, "drone/steel-lynx"));
}

#[test]
fn usual_details_are_listed_with_custom() {
    let (rules, human) = rules_and_human();
    let labels = |id| {
        let options = gear_details(&rules, &human, &pick(&rules, id));
        let items = detail_items("".into(), options, |_, _, _| {}).into_iter();
        items.map(|(label, _)| label).collect::<Vec<_>>()
    };
    let licences = labels("identity/fake-license");
    assert_eq!(licences[..2], ["Custom…", "Possession of firearms"]);
    assert_eq!(licences.len(), 18);
    assert_eq!(labels("identity/fake-sin"), ["Custom…"]);
    // Softs offer the knowledge skills, or the languages.
    let has = |id, name: &str| labels(id).iter().any(|l| l == name);
    assert!(has("software/knowsoft", "Magical Theory") && !has("software/knowsoft", "Sperethiel"));
    assert!(
        has("software/linguasoft", "Sperethiel") && !has("software/linguasoft", "Magical Theory")
    );
    // Formulas offer the spells of their category.
    assert!(has("magic/combat-spell-formula", "Manabolt"));
    assert!(
        !has("magic/combat-spell-formula", "Heal") && has("magic/health-spell-formula", "Heal")
    );
}

#[test]
fn problems_open_the_area_of_their_item() {
    let (rules, _) = rules_and_human();
    let area = |problem| gear_area_of(&rules, &problem);
    let item = |id: &str| area(Area::Item(id.into()));
    assert_eq!(item("armor/helmet"), Some(GearArea::Armor));
    assert_eq!(item("x"), Some(GearArea::General));
    assert_eq!(area(Area::Gear), None);
    assert_eq!(area(Area::Essence), Some(GearArea::Implants));
}
