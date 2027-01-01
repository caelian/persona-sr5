use super::*;
use crate::rules_and_human;
use persona_sr5_core::edit::gear::new_pick;

#[test]
fn drugs_say_what_they_do_and_what_they_get_in_the_way_of() {
    let (rules, mut human) = rules_and_human();
    let drug = |id: &str, taken| GearPick {
        taken,
        ..new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
    };
    human.attributes.insert(Attribute::Body, 3);
    let cram = drug("drug/cram", None);
    let lines = [
        "Ingestion, inhalation · After 10 minutes · Lasts 9 hours · \
            Addiction 4, threshold 3, psychological, test after 7 weeks of use in a row",
        "In effect: Reaction +1 · Initiative dice +1D6",
        "Afterwards: 6 Stun damage, unresisted",
    ];
    assert_eq!(drug_lines(&rules, &human, &cram), lines);
    human
        .gear
        .push(drug("drug/novacoke", Some(DrugPhase::InEffect)));
    let overdose = "Overdose if taken while on Novacoke: DV 11S, resisted with Body + Willpower";
    assert_eq!(drug_lines(&rules, &human, &cram)[3], overdose);
    let another = "Overdose with another dose: DV 14S, resisted with Body + Willpower";
    let novacoke = drug_lines(&rules, &human, &human.gear[0]);
    assert_eq!(novacoke.last().unwrap(), another);
    let syringe = GearPick {
        with: vec![drug("drug/bliss", Some(DrugPhase::InEffect))],
        ..drug("medical/disposable-syringe", None)
    };
    assert_eq!(taken_title(&rules, &syringe), Some("In effect".into()));
    assert!(drug_notes(&rules, &human, &syringe)[0].starts_with("Bliss: Inhalation"));
    let chip = drug("btl/moodchip", None);
    let addiction = "Addiction 6, threshold 2, psychological, \
        test after 5 weeks of use in a row";
    assert_eq!(drug_lines(&rules, &human, &chip), [addiction]);
}
