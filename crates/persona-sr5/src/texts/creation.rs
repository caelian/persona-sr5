use persona_sr5_core::names::{attribute_name, counted};
use persona_sr5_core::rules::{MagicOption, MagicType, PriorityRow, Rules};
use persona_sr5_core::tr;

/// "Magic 6, 2 skills at 5, 10 spells".
pub(crate) fn magic_option_text(kind: &MagicType, option: &MagicOption) -> String {
    let mut gives = vec![format!(
        "{} {}",
        attribute_name(kind.attribute),
        option.rating
    )];
    for (choice, one, many) in [
        (&option.free_skills, tr!("skill"), tr!("skills")),
        (
            &option.free_skill_groups,
            tr!("skill group"),
            tr!("skill groups"),
        ),
    ] {
        if let Some(choice) = choice {
            let count = counted(choice.count.into(), one, many);
            gives.push(tr!("{count} at {rating}", count, rating = choice.rating));
        }
    }
    for (count, one, many) in [
        (option.spells, tr!("spell"), tr!("spells")),
        (
            option.complex_forms,
            tr!("complex form"),
            tr!("complex forms"),
        ),
    ] {
        if count > 0 {
            gives.push(counted(count, one, many));
        }
    }
    gives.join(", ")
}

/// "7 special points, 4 Karma": what a priority row gives and asks for the metatype.
pub(crate) fn metatype_points(rules: &Rules, row: &PriorityRow, id: &str) -> Option<String> {
    let points = counted(
        *row.special_attribute_points.get(id)?,
        tr!("special point"),
        tr!("special points"),
    );
    let metatype = rules.metatype(id)?;
    Some(match metatype.priority_karma {
        0 => points,
        karma => tr!("{points}, {karma} Karma", points, karma),
    })
}
