use super::*;

#[test]
fn a_specialization_replaces_the_last_only_at_creation() {
    let listed = |s: &str| Specialty::Listed(s.into());
    let custom = |s: &str| Specialty::Custom(s.into());
    let (mut ids, mut own) = (Vec::new(), Vec::new());
    let mut choose = |choice: Specialty, several| {
        choice.apply([&mut ids, &mut own], several);
        (ids.join(" "), own.join(" "))
    };
    let is = |ids: &str, own: &str| (ids.to_owned(), own.to_owned());
    choose(listed("a"), false);
    assert_eq!(choose(listed("b"), false), is("b", ""));
    assert_eq!(choose(custom("c"), false), is("", "c"));
    choose(listed("b"), true);
    choose(custom("b"), true);
    choose(listed("b"), true);
    assert_eq!(choose(Specialty::None, true), is("b", "c b"));
    // Of the two with the same text only the one that is meant.
    assert_eq!(
        choose(Specialty::Drop(listed("b").into()), true),
        is("", "c b")
    );
    assert_eq!(
        choose(Specialty::Drop(custom("c").into()), true),
        is("", "b")
    );
    assert_eq!(choose(Specialty::None, false), is("", ""));
}
