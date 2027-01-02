//! That values and problems of a character with a lot of gear don't take ever more work.

use super::*;
use crate::rules::LOOKUPS;

/// An adept on a Way with a qi focus and this many other things.
fn laden(things: usize) -> Character {
    let thing = "[[gear]]\nid = \"tool/flashlight\"\n";
    Character::from_toml(&format!(
        "name = \"A\"\nmetatype = \"metatype/human\"\n[creation]\nmethod = \"point-buy\"\n\
        [rules]\nbooks = [\"book/rf\", \"book/sg\"]\n[magic]\ntype = \"magic-type/adept\"\n\
        [attributes]\nbody = 3\nagility = 3\nreaction = 3\nstrength = 3\nwillpower = 3\n\
        logic = 3\nintuition = 3\ncharisma = 3\nedge = 2\nmagic = 6\n\
        [[quality]]\nid = \"quality/burnouts-way\"\n\
        [[gear]]\nid = \"focus/qi\"\nrating = 1\nbonded = true\n\
        power = {{ id = \"adept-power/danger-sense\", level = 1 }}\n{}",
        thing.repeat(things)
    ))
    .unwrap()
}

fn lookups(work: impl FnOnce()) -> usize {
    let before = LOOKUPS.get();
    work();
    LOOKUPS.get() - before
}

/// The lookups that each further thing adds. Every value collects the effects anew, so a detour
/// there counts many times.
#[test]
fn carried_things_add_little_work() {
    let rules = rules();
    let (few, many) = (laden(10), laden(60));
    assert_eq!(many.check(&rules).texts(), [""; 0]);
    let each = |work: &dyn Fn(&Character)| {
        let [few, many] = [&few, &many].map(|c| lookups(|| work(c)));
        (many - few) / 50
    };
    let value = each(&|c| {
        c.attribute(&rules, Attribute::Agility);
    });
    let report = each(&|c| {
        c.problems(&rules);
    });
    // Were 15 and 847 when written; a slower character is felt in the app.
    assert!(value <= 20, "{value}");
    assert!(report <= 1000, "{report}");
}
