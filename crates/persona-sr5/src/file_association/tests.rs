use super::*;

#[test]
fn removing_leaves_the_choice_of_another_program() {
    let folder = format!(r"Software\Persona SR5 test {}", std::process::id());
    let classes = CURRENT_USER.create(&folder).unwrap();
    let opens_with = || classes.open(EXTENSION).unwrap().get_string("").ok();

    add_to(&classes, Path::new(r"C:\a b\persona-sr5.exe")).unwrap();
    assert_eq!(opens_with().as_deref(), Some(CLASS));
    let class = classes.open(CLASS).unwrap();
    let command = class.open(r"shell\open\command").unwrap().get_string("");
    assert_eq!(command.unwrap(), r#""C:\a b\persona-sr5.exe" "%1""#);
    remove_from(&classes).unwrap();
    assert_eq!(opens_with(), None);
    assert!(classes.open(CLASS).is_err());

    add_to(&classes, Path::new("persona-sr5.exe")).unwrap();
    let extension = classes.create(EXTENSION).unwrap();
    extension.set_string("", "Other.File").unwrap();
    remove_from(&classes).unwrap();
    assert_eq!(opens_with().as_deref(), Some("Other.File"));

    CURRENT_USER.remove_tree(&folder).unwrap();
}
