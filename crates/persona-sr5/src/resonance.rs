use super::*;

/// The resonance priority's free skills, the learned complex forms, the registered sprites and
/// the Resonance actions.
pub(super) fn resonance(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let Some(magic) = character.magic.as_ref() else {
        return div();
    };
    let submersion = character.may_have_initiations(rules) || !magic.initiations.is_empty();
    let submersion = submersion && character.submerges(rules);
    // Learned forms stay listed after a type change so they can be removed.
    let available = character.magic_attribute(rules) == Some(Attribute::Resonance);
    let forms = complex_forms(rules, character, available, &magic.complex_forms, cx);
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .children(free_skills(rules, character, Attribute::Resonance, cx))
        .child(forms)
        .child(sprites(rules, character, available, &magic.sprites, cx))
        .children(submersion.then(|| initiation_list(rules, character, cx)))
        .children(available.then(|| actions(rules, character, cx)))
}

/// The Resonance actions with a test.
fn actions(rules: &Rules, character: &Character, cx: &App) -> Div {
    let rows = resonance_tests(rules).into_iter().map(|(name, id, test)| {
        let pool = character.resonance_pool(rules, id);
        let pool = pool.map(|pool| Breakdown::pool(rules, name.clone(), &pool));
        let limit = match test.limit {
            Some(limit) => action_limit(rules, id, &name, &character.limit(rules, limit), cx),
            None => tr!("Level").into_any_element(),
        };
        let about = resonance_test_text(rules, test);
        action_row(id, name, about, pool, Some(limit), cx)
    });
    let rows = rows.collect();
    let hint = tr!(
        "The Level is that of the complex form or sprite. The persona has to be the living one."
    );
    action_list(tr!("Resonance actions"), rows, cx).child(muted(hint, cx).pt_2().text_xs())
}

/// The Resonance actions with a test, by name, each with its id.
pub(super) fn resonance_tests(rules: &Rules) -> Vec<(String, &str, &ResonanceTest)> {
    let actions = rules.resonance_actions.iter();
    let tests = actions.filter_map(|a| {
        let name = display_name(rules, Category::ResonanceActions, &a.id);
        Some((name, a.id.as_str(), a.test.as_ref()?))
    });
    let mut tests: Vec<_> = tests.collect();
    tests.sort_by_cached_key(|(name, ..)| sort_key(name));
    tests
}

/// "Software + RES [Level]"
pub(super) fn resonance_test_text(rules: &Rules, test: &ResonanceTest) -> String {
    let limit = test.limit.map_or(tr!("Level"), limit_name);
    let skill = display_name(rules, Category::Skills, &test.skill);
    format!("{skill} + {} [{limit}]", abbreviation(Attribute::Resonance))
}

/// Learned complex forms; each Matrix attribute version is learned on its own.
fn complex_forms(
    rules: &Rules,
    character: &Character,
    available: bool,
    learned: &[ComplexFormPick],
    cx: &mut Context<Persona>,
) -> Div {
    let name = |id: &str| display_name(rules, Category::ComplexForms, id);
    let rows: Vec<_> = by_name(learned.iter().enumerate(), |(_, pick)| {
        form_label(rules, pick)
    })
    .into_iter()
    .map(|(i, pick)| {
        let label = form_label(rules, pick);
        magic_row(label, String::new(), format!("form-{i}"), cx, move |m| {
            m.complex_forms.remove(i);
        })
    })
    .collect();
    let add = |pick: ComplexFormPick| -> MenuAction {
        Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| learn(c, |m| &mut m.complex_forms, pick))
        })
    };
    let forms = rules
        .complex_forms
        .iter()
        .filter(|form| available && allowed(rules, character, Category::ComplexForms, &form.id))
        .filter_map(|form| {
            let pick = |matrix_attribute| ComplexFormPick {
                id: form.id.clone(),
                matrix_attribute,
            };
            let new = |p: &ComplexFormPick| !learned.contains(p);
            let action = if form.per_matrix_attribute {
                let versions: Vec<_> = MatrixAttribute::ALL
                    .into_iter()
                    .map(|a| (a, pick(Some(a))))
                    .filter(|(_, p)| new(p))
                    .map(|(a, p)| (matrix_attribute_name(a).to_string(), add(p)))
                    .collect();
                (!versions.is_empty()).then_some(Pick::Choose(tr!("Matrix attribute"), versions))
            } else {
                let p = pick(None);
                new(&p).then(|| Pick::Add(add(p)))
            };
            let source = source_text(rules, Category::ComplexForms, &form.id);
            Some(Offer {
                about: [
                    (tr!("Target"), target_text(form.target).into()),
                    (tr!("Duration"), duration_text(form.duration)),
                    (tr!("Fading"), level_text(tr!("Level"), form.fading)),
                ]
                .into_iter()
                .chain(source)
                .collect(),
                ..Offer::new(name(&form.id), action?)
            })
        })
        .collect();
    let (free, max) = character.complex_form_limits(rules);
    let count = learned.len();
    let about = match character.career {
        Some(_) => tr!(
            "{count} learned, at most {max} · {price} Karma each",
            count,
            max,
            price = rules.point_buy.complex_form
        ),
        None => tr!(
            "{learned} learned: {free} free, at most {max}",
            learned = count,
            free,
            max
        ),
    };
    let add = picker("form-add", tr!("Add complex form"), forms, cx);
    let add = add.into_iter().collect();
    let head = list_head(tr!("Complex forms"), about, add, cx);
    magic_list(head, rows, tr!("No complex forms learned"), cx)
}

/// Registered sprites, with what they have and the tasks they owe.
fn sprites(
    rules: &Rules,
    character: &Character,
    available: bool,
    registered: &[SpritePick],
    cx: &mut Context<Persona>,
) -> Div {
    let level = character.sprite_level(rules);
    let name = |id: &str| display_name(rules, Category::Sprites, id);
    let mut rows = Vec::new();
    if !registered.is_empty() {
        let head = head_row(cx)
            .gap_2p5()
            .pl_2()
            .child(div().flex_1().child(tr!("Sprite")))
            .child(cell(STEPPER).child(tr!("Tasks")))
            .child(cell(REMOVE));
        rows.push(head);
    }
    for (i, pick) in by_name(registered.iter().enumerate(), |(_, pick)| name(&pick.id)) {
        let lines = pick.sprite(rules).filter(|_| available).map(|sprite| {
            let values = sprite_values(rules, sprite, level);
            let [(_, matrix), values @ ..] = values;
            let values = values.map(|(label, value)| format!("{label} {value}"));
            [matrix, values.join(" · ")]
                .into_iter()
                .chain(sprite_power_lines(rules, sprite, Some(level)))
                .map(|text| muted(text, cx).text_xs())
                .collect::<Vec<_>>()
        });
        let about = div()
            .v_flex()
            .flex_1()
            .min_w_0()
            .child(name(&pick.id))
            .children(lines.into_iter().flatten());
        let tasks = stepper(
            format!("sprite-{i}-tasks"),
            pick.tasks,
            // There is no maximum; this one keeps the stepper narrow.
            1..=pick.tasks.saturating_add(1),
            cx,
            move |_, c, tasks| {
                if let Some(pick) = c.magic.as_mut().and_then(|m| m.sprites.get_mut(i)) {
                    pick.tasks = tasks;
                }
            },
        );
        let remove = remove_magic(format!("sprite-{i}"), cx, move |m| {
            m.sprites.remove(i);
        })
        .into_any_element();
        rows.push(
            ruled_row(cx)
                .gap_2p5()
                .py_1()
                .pl_2()
                .child(about)
                .child(cell(STEPPER).flex_none().child(tasks))
                .child(cell(REMOVE).flex_none().child(remove)),
        );
    }
    let offered = rules
        .sprites
        .iter()
        .filter(|s| available && allowed(rules, character, Category::Sprites, &s.id));
    let offers = offered.map(|sprite| {
        let pick = SpritePick {
            id: sprite.id.clone(),
            tasks: 1,
        };
        let add: MenuAction = Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| {
                if let Some(m) = &mut c.magic {
                    m.sprites.push(pick);
                }
            })
        });
        let powers = sprite_powers(rules, sprite, Some(level)).map(|(name, ..)| name);
        let powers = (tr!("Powers"), powers.collect::<Vec<_>>().join(", "));
        Offer {
            about: sprite_values(rules, sprite, level)
                .into_iter()
                .chain([powers])
                .chain(source_text(rules, Category::Sprites, &sprite.id))
                .collect(),
            ..Offer::new(name(&sprite.id), Pick::Add(add))
        }
    });
    let offers = offers.collect();
    let max = character.sprites_max(rules);
    let count = registered.len();
    let about = tr!(
        "{count} registered, at most {max} (Logic), at Level {level} (Resonance)",
        count,
        max,
        level
    );
    let add = picker("sprite-add", tr!("Register sprite"), offers, cx);
    let head = list_head(tr!("Sprites"), about, add.into_iter().collect(), cx);
    magic_list(head, rows, tr!("No sprites registered"), cx)
}

/// What a sprite of the Level has: "Attack 6 · Sleaze 9 · …", Initiative, monitor and skills.
pub(super) fn sprite_values(
    rules: &Rules,
    sprite: &Sprite,
    level: u8,
) -> [(&'static str, String); 4] {
    let attributes = MatrixAttribute::ALL.map(|a| {
        let value = sprite.attribute(a, level);
        format!("{} {value}", matrix_attribute_name(a))
    });
    let skills = sprite.skills.iter();
    let skills: Vec<_> = skills
        .map(|id| display_name(rules, Category::Skills, id))
        .collect();
    [
        (tr!("Matrix"), attributes.join(" · ")),
        (
            tr!("Initiative"),
            initiative_text(&sprite.initiative(level)),
        ),
        (tr!("Monitor"), Sprite::monitor(level).to_string()),
        (
            tr!("Skills"),
            tr!(
                "{skills} ({dice} dice)",
                skills = skills.join(", "),
                dice = Sprite::dice(level)
            ),
        ),
    ]
}

/// Its powers, each with its test ("Hacking + Level [Sleaze 9], 12 dice", or without a Level
/// "Hacking + Level [Sleaze]") if it has one.
pub(super) fn sprite_powers<'a>(
    rules: &'a Rules,
    sprite: &'a Sprite,
    level: Option<u8>,
) -> impl Iterator<Item = (String, Option<String>, &'a [String])> {
    let powers = sprite.powers.iter();
    let powers = powers.filter_map(|id| rules.sprite_powers.iter().find(|p| p.id == *id));
    powers.map(move |power| {
        let test = power.test.as_ref().map(|test| {
            let skill = display_name(rules, Category::Skills, &test.skill);
            let limit = matrix_attribute_name(test.limit);
            let Some(level) = level else {
                return tr!("{skill} + Level [{limit}]", skill, limit);
            };
            let value = sprite.attribute(test.limit, level);
            let dice = Sprite::dice(level);
            tr!(
                "{skill} + Level [{limit} {value}], {dice} dice",
                skill,
                limit,
                value,
                dice
            )
        });
        let name = display_name(rules, Category::SpritePowers, &power.id);
        (name, test, notes(rules, Category::SpritePowers, &power.id))
    })
}

/// "Cookie: Hacking + Level [Sleaze 9], 12 dice · Against Intuition + Firewall · …"
pub(super) fn sprite_power_lines(rules: &Rules, sprite: &Sprite, level: Option<u8>) -> Vec<String> {
    let powers = sprite_powers(rules, sprite, level);
    let lines = powers.map(|(name, test, notes)| {
        let texts: Vec<_> = test.into_iter().chain(notes.iter().cloned()).collect();
        format!("{name}: {}", texts.join(" · "))
    });
    lines.collect()
}
