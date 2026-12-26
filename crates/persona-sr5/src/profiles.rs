use super::*;

impl Persona {
    /// Opens the page of rule profiles, at the character's own.
    pub(super) fn edit_profiles(&mut self, cx: &mut Context<Self>) {
        let profile = self
            .character
            .as_ref()
            .and_then(|c| c.rules.profile.as_ref());
        self.editing_profile = Some(profile.map_or(String::new(), |p| p.name.clone()));
        cx.notify();
    }

    /// The followed profile where the settings say something else than the character's copy.
    pub(super) fn changed_profile(&self, cx: &App) -> Option<Profile> {
        let copy = self.character.as_ref()?.rules.profile.as_ref()?;
        cx.global::<Settings>().profiles.changed(copy).cloned()
    }

    /// Brings an opened character up to its profile. When that changes the rules it plays
    /// by, it keeps them as its own until the user picks the profile's.
    pub(super) fn meet_profile(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(profile) = self.changed_profile(cx) else {
            return;
        };
        let base = self.base.clone();
        let (Ok(rules), Some(character)) = (base.as_ref(), &mut self.character) else {
            return;
        };
        let Some(followed) = character.meet_profile(rules, profile) else {
            // The same rules as before: nothing worth saving.
            self.saved = self.character.clone();
            return;
        };
        let using = Character {
            rules: followed.clone(),
            ..character.clone()
        };
        let changes = rule_changes(rules, character, &using);
        cx.notify();
        let follow: MenuAction = Rc::new(move |this, _, cx| {
            this.edit(cx, |c| {
                // The profile may have changed again behind the dialog.
                let profile = c.rules.profile.take();
                c.rules = RuleChoices {
                    profile,
                    ..followed.clone()
                };
            })
        });
        ask(
            tr!("The profile differs from the saved character. Using it changes:"),
            changes,
            vec![(tr!("Use the profile"), follow)],
            tr!("Keep the character's rules"),
            window,
            cx,
        );
    }

    fn edit_profile(
        &mut self,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Profile),
    ) {
        self.change_settings(window, cx, |s| {
            if let Some(profile) = s.profiles.list.iter_mut().find(|p| p.name == name) {
                change(profile);
            }
        });
    }
}

/// The page that edits the profiles: books and rule options for all their characters,
/// and the creation method new ones start with.
pub(super) fn profiles_page(rules: &Rules, shown: &str, cx: &mut Context<Persona>) -> Div {
    let settings = cx.global::<Settings>().clone();
    let profile = settings
        .profiles
        .get(shown)
        .or(settings.profiles.list.first());
    let done = add_button("profiles-done", tr!("Done"), cx, |this, _, cx| {
        this.editing_profile = None;
        cx.notify();
    });
    let new = add_button("new-profile", tr!("New profile…"), cx, |_, window, cx| {
        let names = cx.global::<Settings>().profiles.list.iter();
        let names: Vec<_> = names.map(|p| p.name.clone()).collect();
        let read = move |name: &str| {
            Some(match names.iter().any(|n| n == name) {
                true => Err(tr!("Another profile has this name").to_string()),
                false => Ok(String::new()),
            })
        };
        ask_in(
            tr!("Name of the new profile"),
            "",
            tr!("Create"),
            read,
            window,
            cx,
            |this, window, cx, name| {
                this.change_settings(window, cx, |s| {
                    if s.profiles.get(&name).is_none() {
                        s.profiles.list.push(Profile {
                            name: name.clone(),
                            ..Profile::default()
                        });
                    }
                });
                this.editing_profile = Some(name);
            },
        );
    });
    let page = div().v_flex().gap_4().child(list_head(
        tr!("Rule profiles"),
        tr!("Characters follow a profile and can extend or override it on their Rules tab.").into(),
        vec![new.into_any_element(), done.into_any_element()],
        cx,
    ));
    let Some(profile) = profile else {
        return page.child(muted(tr!("No profiles yet."), cx));
    };

    let name = profile.name.clone();
    let names = settings.profiles.list.iter().map(|p| {
        let name = p.name.clone();
        let show: MenuAction = Rc::new(move |this, _, cx| {
            this.editing_profile = Some(name.clone());
            cx.notify();
        });
        (p.name.clone(), show)
    });
    let pick = menu("shown-profile", name.clone(), names.collect(), cx);
    let deleted = name.clone();
    let delete = add_button(
        "delete-profile",
        tr!("Delete…"),
        cx,
        move |_, window, cx| {
            let name = deleted.clone();
            let title = tr!("Delete {name}?", name = quoted(&name));
            let delete: MenuAction = Rc::new(move |this, window, cx| {
                this.change_settings(window, cx, |s| {
                    s.profiles.list.retain(|p| p.name != name);
                    s.profiles.new_characters.take_if(|n| *n == name);
                })
            });
            ask(
                title,
                vec![tr!("Its characters keep their saved copy of it.").into()],
                vec![(tr!("Delete"), delete)],
                tr!("Cancel"),
                window,
                cx,
            );
        },
    );
    let starts = settings.profiles.new_characters.as_ref() == Some(&name);
    let start = name.clone();
    let start = toggle(
        "new-characters".into(),
        starts,
        cx,
        move |this, window, cx, on| {
            let name = on.then(|| start.clone());
            this.change_settings(window, cx, |s| s.profiles.new_characters = name);
        },
    )
    .label(tr!("New characters start with this profile"));

    let followed = RuleChoices {
        profile: Some(profile.clone()),
        ..RuleChoices::default()
    };
    let method = method_menu(
        "profile-method",
        &followed,
        followed.starting_method(),
        cx,
        |method| {
            let name = name.clone();
            Rc::new(move |this, window, cx| {
                this.edit_profile(&name, window, cx, |p| p.method = method)
            })
        },
    );

    let edited = name.clone();
    let books = book_list(
        rules,
        |book| (profile.books.iter().any(|b| b == book), ""),
        cx,
        move |this, window, cx, book, on| {
            this.edit_profile(&edited, window, cx, |p| {
                p.books.retain(|b| b != book);
                if on {
                    p.books.push(book.to_owned());
                }
            })
        },
    );
    let options = option_list(
        rules,
        &profile.choices,
        None,
        cx,
        move |this, window, cx, option, choice| {
            this.edit_profile(&name, window, cx, |p| {
                set_choice(&mut p.choices, option, choice)
            })
        },
    );
    page.child(field(
        tr!("Profile"),
        div().h_flex().gap_2().child(pick).child(delete),
        cx,
    ))
    .child(start)
    .child(field(
        tr!("New characters use"),
        cell(220.0).child(method),
        cx,
    ))
    .child(columns(480.0, books, options))
}
