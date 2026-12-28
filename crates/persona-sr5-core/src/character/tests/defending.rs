use super::*;

/// The skill, dice and limit of each way.
fn ways(c: &Character) -> Vec<(String, i32, Option<u8>)> {
    let rules = rules();
    let ways = c.ways_to_defend(&rules).into_iter();
    let ways = ways.map(|d| {
        let skill = d.way.skill().map_or("full", |(id, _)| id);
        (skill.replace("skill/", ""), d.pool.total(), d.limit)
    });
    ways.collect()
}

fn fighter(more: &str) -> Character {
    Character::from_toml(&format!(
        "name = \"A\"\nmetatype = \"metatype/human\"\n[creation]\nmethod = \"point-buy\"\n\
        [magic]\ntype = \"magic-type/adept\"\n[attributes]\nbody = 3\nagility = 3\nreaction = 4\n\
        strength = 3\nwillpower = 5\nlogic = 3\nintuition = 3\ncharisma = 3\nedge = 2\nmagic = 4\n\
        {more}"
    ))
    .unwrap()
}

#[test]
fn a_skill_is_added_to_the_defense() {
    let of = |id: &str, dice, limit| (id.to_owned(), dice, limit);
    // Defaulting adds nothing, and without a melee weapon there is no Parry.
    assert_eq!(ways(&fighter("")), [of("full", 12, None)]);

    let skills = "[[skill]]\nid = \"skill/gymnastics\"\nrating = 2\n\
        [[skill]]\nid = \"skill/unarmed-combat\"\nrating = 3\nspecializations = [\"blocking\"]\n\
        [[skill]]\nid = \"skill/blades\"\nrating = 4\nspecializations = [\"swords\"]\n";
    // Its focus helps the katana, but not the knife.
    let gear = "[[gear]]\nid = \"weapon/katana\"\n[[gear.with]]\nid = \"focus/weapon\"\n\
        rating = 2\nbonded = true\n[[gear]]\nid = \"weapon/combat-knife\"\n\
        [[gear]]\nid = \"weapon/ares-predator-v\"\n";
    let physical = fighter("").derived(&rules()).physical_limit;
    let expected = [
        of("gymnastics", 9, Some(physical)),
        of("unarmed-combat", 12, Some(physical)),
        of("blades", 13, Some(7)),
        of("blades", 11, Some(6)),
        of("full", 12, None),
    ];
    assert_eq!(ways(&fighter(&format!("{skills}{gear}"))), expected);
}

#[test]
fn elves_and_trolls_swim_further() {
    let rules = rules();
    let swim = |metatype: &str| {
        let mut c = fighter("");
        c.metatype = metatype.into();
        c.derived(&rules).swim_per_hit
    };
    let all = ["human", "elf", "troll", "nocturna", "ork"];
    let all = all.map(|id| swim(&format!("metatype/{id}")));
    assert_eq!(all, [1, 2, 2, 2, 1]);
}
