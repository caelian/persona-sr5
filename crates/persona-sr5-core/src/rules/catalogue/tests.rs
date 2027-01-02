use super::*;

fn element(id: &str) -> Element {
    toml::from_str(&format!("id = \"{id}\"")).unwrap()
}

#[test]
fn entries_keep_their_order_and_are_found_by_id() {
    let listed = Catalogue::from(Vec::from(["m", "a", "z", "a"].map(element)));
    let ids: Vec<_> = listed.iter().map(|e| &*e.id).collect();
    assert_eq!(ids, ["m", "a", "z", "a"]);
    let place = |id: &str| {
        let found = listed.by_id(id)?;
        listed.iter().position(|e| std::ptr::eq(e, found))
    };
    assert_eq!(["m", "a", "z"].map(place), [Some(0), Some(1), Some(2)]);
    assert_eq!(["", "b", "zz"].map(place), [None; 3]);
    assert!(Catalogue::from(Vec::<Element>::new()).by_id("a").is_none());
}
