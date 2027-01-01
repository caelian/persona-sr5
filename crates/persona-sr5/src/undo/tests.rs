use super::*;

fn named(name: &str) -> Character {
    let (_, mut c) = rules_and_human();
    c.name = name.into();
    c
}

#[test]
fn steps_go_back_and_forward_and_typing_is_one() {
    let mut trail = Trail::default();
    let input = Some(EntityId::from(1));
    let [a, b, c, d] = ["A", "B", "C", "D"].map(named);
    trail.record(&a, &a, None);
    assert_eq!(trail.back(&a), None);

    trail.record(&a, &b, None);
    trail.record(&b, &c, input);
    trail.record(&c, &d, input);
    assert_eq!(trail.back(&d), Some(b.clone()));
    assert_eq!(trail.back(&b), Some(a.clone()));
    assert_eq!(trail.back(&a), None);
    assert_eq!(trail.forward(&a), Some(b.clone()));
    assert_eq!(trail.forward(&b), Some(d.clone()));

    // Typing on after an undo is a new step, and drops what was undone.
    assert_eq!(trail.back(&d), Some(b.clone()));
    trail.record(&b, &c, input);
    assert_eq!(trail.forward(&c), None);
    assert_eq!(trail.back(&c), Some(b.clone()));

    // Typing back to how it was leaves no step, and the one before alone.
    trail.record(&b, &c, input);
    trail.record(&c, &b, input);
    trail.record(&b, &d, input);
    assert_eq!(trail.back(&d), Some(b.clone()));
    assert_eq!(trail.back(&b), Some(a));
}

#[test]
fn a_notification_counts_what_it_leaves_out() {
    let lines = |n: usize| (0..n).map(|i| i.to_string()).collect::<Vec<_>>();
    assert_eq!(shortened(lines(TOLD)), lines(TOLD));
    let short = shortened(lines(TOLD + 1));
    assert_eq!((short.len(), &*short[TOLD - 1]), (TOLD, "and 2 more"));

    // Losses are never left out.
    let lost = lines(TOLD + 5);
    let changes = vec!["Body 3 → 4".into()];
    let text = format!("Lost: {}\nBody 3 → 4", lost.join(", "));
    assert_eq!(message(changes, &lost), text);
}

#[test]
fn a_change_that_was_no_step_stays() {
    let mut trail = Trail::default();
    let a = named("A");
    let mut b = named("B");
    trail.record(&a, &b, None);
    b.rules.profile = Some(Profile::default());
    let undone = trail.back(&b).unwrap();
    assert_eq!((undone.name, undone.rules), (a.name, b.rules));
}

#[test]
fn the_oldest_steps_go_first() {
    let mut trail = Trail::default();
    let first = named("");
    let names: Vec<_> = (0..STEPS + 2)
        .map(|i| Character {
            name: i.to_string(),
            ..first.clone()
        })
        .collect();
    for pair in names.windows(2) {
        trail.record(&pair[0], &pair[1], None);
    }
    let mut now = names.last().cloned().unwrap();
    while let Some(before) = trail.back(&now) {
        now = before;
    }
    assert_eq!(now.name, "1");
}
