use super::*;

#[test]
fn paragraphs_are_apart_once() {
    assert!(gaps("").is_empty());
    assert!(gaps("One").is_empty());
    assert_eq!(gaps("One\nTwo\nThree"), [0, 1]);
    assert_eq!(gaps("One\n\nTwo\nThree\n"), [2]);
}
