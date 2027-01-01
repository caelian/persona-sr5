use super::*;
use persona_sr5_core::edit::gear::new_pick;

#[test]
fn asks_for_the_change_by_name() {
    let (rules, c) = rules_and_human();
    let mut after = c.clone();
    set_metatype(&rules, &mut after, "metatype/troll".into());
    let (title, _) = change_title(&rules, &c, &after);
    assert_eq!(title, "Change the metatype to Troll?");
    set_magic_type(&rules, &mut after, Some(ADEPT.into()));
    let mut none = after.clone();
    set_magic_type(&rules, &mut none, None);
    let (title, _) = change_title(&rules, &after, &none);
    assert_eq!(title, "Change the magic type to None?");

    let title = |c: &Character, set: &dyn Fn(&mut Character)| {
        let mut after = c.clone();
        set(&mut after);
        change_title(&rules, c, &after).0
    };
    let mut c = c.clone();
    set_magic_type(&rules, &mut c, Some(ADEPT.into()));
    set_mentor(&rules, &mut c, &MENTOR_SPIRIT, Some("mentor/shark".into()));
    let way = |c: &mut Character| set_way(&rules, c, Some(&QualityId::new("quality/beasts-way")));
    let name = display_name(&rules, Category::Qualities, "quality/beasts-way");
    assert_eq!(title(&c, &way), format!("Change the Way to {name}?"));
    let mentor = |c: &mut Character| set_mentor(&rules, c, &MENTOR_SPIRIT, None);
    assert_eq!(title(&c, &mentor), "Change the mentor spirit to None?");
    let drake =
        |c: &mut Character| set_dracomorphosis(&rules, c, Some(&QualityId::new("quality/drake")));
    let name = display_name(&rules, Category::Qualities, "quality/drake");
    assert_eq!(
        title(&c, &drake),
        format!("Change the drake quality to {name}?")
    );
    let free =
        |c: &mut Character| c.magic.as_mut().unwrap().free_skills = vec!["skill/pistols".into()];
    assert_eq!(title(&c, &free), "Make Pistols a free skill?");

    let priorities = Priorities {
        metatype: Priority::D,
        attributes: Priority::A,
        magic: Priority::C,
        skills: Priority::B,
        resources: Priority::E,
    };
    let level = None;
    let letter = |c: &mut Character| set_priority(&rules, c, |p| &mut p.magic, Priority::B);
    c.creation = Creation::Priority { level, priorities };
    assert_eq!(
        title(&c, &letter),
        "Swap the priorities to Magic B and Skills C?"
    );
    c.creation = Creation::SumToTen { level, priorities };
    assert_eq!(title(&c, &letter), "Change the Magic priority to B?");

    let gear = |id| new_pick(rules.gear.iter().find(|g| g.id == id).unwrap());
    let part = gear("device/sim-module");
    let part_name = gear_label(&rules, &part);
    c.gear = vec![gear("device/renraku-sensei")];
    c.gear[0].with = vec![part];
    let remove_part = |c: &mut Character| drop(c.gear[0].with.remove(0));
    assert_eq!(title(&c, &remove_part), format!("Remove {part_name}?"));
    // One of two equal items.
    c.gear.push(c.gear[0].clone());
    let item_name = gear_label(&rules, &c.gear[0]);
    let remove_item = |c: &mut Character| drop(c.gear.remove(1));
    assert_eq!(title(&c, &remove_item), format!("Remove {item_name}?"));
    c.qualities.push(QualityPick {
        id: "quality/aptitude".into(),
        ..Default::default()
    });
    let remove_quality = |c: &mut Character| drop(c.qualities.pop());
    assert_eq!(title(&c, &remove_quality), "Remove Aptitude?");
}
