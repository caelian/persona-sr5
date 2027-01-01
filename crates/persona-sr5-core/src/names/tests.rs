use super::*;
use crate::language::Language;

#[test]
fn listed_choices_follow_the_language() {
    let rules = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data").as_ref());
    let rules = rules.unwrap();
    let named = |id: &str, detail: &Picked| {
        let pick: GearPick = toml::from_str(&format!("id = \"{id}\"")).unwrap();
        let detail = Some(detail.clone());
        GearPick { detail, ..pick }
    };
    let in_both = |shown: &dyn Fn() -> String| Language::ALL.map(|l| l.during(shown));
    let detail = |pick: GearPick| in_both(&|| gear_detail(&rules, &pick).unwrap());
    let soft = named("software/knowsoft", &Picked::listed("knowledge-skill/law"));
    assert_eq!(detail(soft), ["Law", "Jura"]);
    let special = |skill: &str, id: &str| {
        let skill = format!("knowledge-skill/{skill}");
        in_both(&|| specialization_name(&rules, &skill, id))
    };
    assert_eq!(special("law", "criminal"), ["Criminal", "Strafrecht"]);
    // From the skill that answers its "[Corporation]".
    assert_eq!(special("mr-johnsons", "aztechnology"), ["Aztechnology"; 2]);
    let license = |of: Picked| detail(named("identity/fake-license", &of));
    let listed = license(Picked::listed("concealed-carry"));
    assert_eq!(listed, ["Concealed carry", "Verborgenes Tragen"]);
    // The player's own stays, also when it is the name of a listed one.
    let own = license(Picked::custom("Concealed carry"));
    assert_eq!(own, ["Concealed carry"; 2]);
    let whip = Picked::listed("weapon/monofilament-whip");
    let shown = in_both(&|| {
        skill_label(
            &rules,
            &SkillId::new("skill/exotic-melee-weapon"),
            Some(&whip),
        )
    });
    assert!(shown[0].ends_with("(Monofilament whip)"), "{shown:?}");
    assert!(shown[1].ends_with("(Monofilamentpeitsche)"), "{shown:?}");
    let page = in_both(&|| {
        page_reference(&rules, Category::Gear, "weapon/monofilament-whip", |b| {
            &b.code
        })
        .unwrap()
    });
    assert_eq!(page, ["SR5 p. 423", "SR5 S. 425"]);
}

#[test]
fn umlauts_are_ordered_like_their_vowels() {
    let mut names = [
        "Zauber",
        "Überleben",
        "Tauchen",
        "Ähre",
        "Bogen",
        "Straße",
        "Strast",
    ];
    names.sort_by_cached_key(|name| sort_key(name));
    let ordered = [
        "Ähre",
        "Bogen",
        "Straße",
        "Strast",
        "Tauchen",
        "Überleben",
        "Zauber",
    ];
    assert_eq!(names, ordered);
}

#[test]
fn numbers_are_ordered_by_their_value() {
    let ordered = ["Medkit", "Medkit 2", "Medkit 10", "Medkit 10 mini"];
    assert!(ordered.is_sorted_by_key(|name| sort_key(name)));
}

#[test]
fn a_version_goes_where_the_name_asks_for_it() {
    let shown = |name: &str, v: Option<&str>| versioned(name.into(), v.map(str::to_owned));
    let extended = "Detect [Life Form], Extended";
    assert_eq!(shown(extended, Some("Orks")), "Detect Orks, Extended");
    assert_eq!(shown("[Sense] Link", Some("Taste")), "Taste Link");
    assert_eq!(shown("Watcher", Some("Guard")), "Watcher (Guard)");
    assert_eq!(shown(extended, None), extended);
}
