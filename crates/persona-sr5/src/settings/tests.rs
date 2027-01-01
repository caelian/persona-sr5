use super::*;

#[test]
fn a_broken_file_is_kept_aside() {
    let folder = std::env::temp_dir().join(format!("persona-aside-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("settings.toml");
    assert_eq!(keep_aside(&path), None);
    std::fs::write(&path, "theme = ").unwrap();
    assert!(keep_aside(&path).unwrap().contains("settings.broken.toml"));
    assert!(!path.exists());
    let kept = std::fs::read_to_string(folder.join("settings.broken.toml"));
    assert_eq!(kept.unwrap(), "theme = ");

    // The next one leaves it there.
    std::fs::write(&path, "paper = ").unwrap();
    assert!(
        keep_aside(&path)
            .unwrap()
            .contains("settings.broken-2.toml")
    );
    let kept = |name| std::fs::read_to_string(folder.join(name)).unwrap();
    assert_eq!(kept("settings.broken.toml"), "theme = ");
    assert_eq!(kept("settings.broken-2.toml"), "paper = ");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_change_keeps_what_is_in_the_file() {
    let folder = std::env::temp_dir().join(format!("persona-change-{}", std::process::id()));
    // The first save makes the folder.
    let file = folder.join("settings.toml");
    let path = Some(file.as_path());
    let used = Settings {
        paper: Paper::Letter,
        ..Settings::default()
    };
    let change = |to: fn(&mut Settings)| {
        let (settings, broken) = Settings::changed(path, &used, to);
        (settings.clone(), settings.save_over(path, broken))
    };
    let (first, saved) = change(|s| s.look = Look::Ink);
    assert_eq!((first.paper, first.look), (Paper::Letter, Look::Ink));
    assert_eq!(saved, Ok(None));
    assert_eq!(Settings::load(path), (first, None));

    // Saved by another copy of the app: its paper stays.
    std::fs::write(&file, "paper = \"legal\"").unwrap();
    let (second, saved) = change(|s| s.theme = ThemeChoice::System);
    let both = (second.paper, second.theme);
    assert_eq!(both, (Paper::Legal, ThemeChoice::System));
    assert_eq!(saved, Ok(None));

    // A broken one is kept aside and written anew from what is in use.
    std::fs::write(&file, "paper = ").unwrap();
    let (third, saved) = change(|s| s.theme = ThemeChoice::System);
    assert_eq!(third.paper, Paper::Letter);
    assert!(saved.unwrap().unwrap().contains("settings.broken.toml"));
    assert_eq!(Settings::load(path), (third, None));

    // Nothing is written when the broken one can't be kept, here as it is gone.
    std::fs::remove_file(&file).unwrap();
    assert!(used.save_over(path, Some("broken".into())).is_err());
    assert!(!file.exists());
    std::fs::remove_dir_all(&folder).unwrap();

    assert!(used.save_over(None, None).is_err());
}

#[test]
fn settings_survive_a_round_trip_and_the_theme_parses() {
    let settings = Settings {
        theme: ThemeChoice::System,
        paper: Paper::Letter,
        look: Look::Ink,
        ..Settings::default()
    };
    let text = toml::to_string(&settings).unwrap();
    assert_eq!(
        text,
        "theme = \"system\"\npaper = \"letter\"\nlook = \"ink\"\n"
    );
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
    let settings = Settings {
        language: Some(Language::German),
        profiles: Profiles {
            new_characters: Some("Table".into()),
            list: vec![Profile {
                name: "Table".into(),
                books: vec!["book/sg".into()],
                method: CreationMethod::PointBuy,
                choices: [("option/uncouth-points".into(), "karma-only".into())].into(),
            }],
        },
        agents: AgentAccess {
            on: true,
            token: "secret".into(),
        },
        ..settings
    };
    let text = toml::to_string(&settings).unwrap();
    assert_eq!(toml::from_str::<Settings>(&text).unwrap(), settings);
    // Other programs read only the profiles.
    assert_eq!(
        toml::from_str::<Profiles>(&text).unwrap(),
        settings.profiles
    );
    assert_eq!(toml::from_str::<Settings>("").unwrap(), Settings::default());

    let theme = persona_theme();
    assert!(theme.mode.is_dark());
    assert_eq!(theme.colors.background.as_deref(), Some("#0f151b"));
}
