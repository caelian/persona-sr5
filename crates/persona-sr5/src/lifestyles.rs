use super::*;
use persona_sr5_core::character::{
    CategoryLevel, EntertainmentPick, Income, LifestylePick, LifestylePoints, PERMANENT_MONTHS,
    lifestyle_option,
};
use persona_sr5_core::names::{fund_text, income_name};
use persona_sr5_core::rules::{
    Entertainment, EntertainmentKind, HARD_TARGETS, LevelRange, Lifestyle, LifestyleCategory,
    LifestyleOption, OptionOn, RUN_FASTER, StartingNuyen,
};

/// Where the character lives and what that costs; the first one is the primary.
pub(super) fn lifestyles(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let costs = character.lifestyle_costs(rules);
    let picks = character.lifestyles.iter().zip(&costs);
    let spent = picks.clone().map(|(pick, cost)| {
        let label = lifestyle_label(rules, pick);
        (label, cost.total)
    });
    let spent = spent.chain(upkeep(rules, character));
    let spent: Vec<_> = spent
        .map(|(label, cost)| line(label, nuyen(cost), false, cx))
        .collect();
    let income = income(rules, character).into_iter();
    let income: Vec<_> = income.map(|(label, n)| line(label, n, false, cx)).collect();
    let summary = div()
        .v_flex()
        .flex_1()
        .children((!spent.is_empty()).then(|| heading(costs_title(character), cx)))
        .children(spent)
        .children((!income.is_empty()).then(|| heading(tr!("Income"), cx).pt_2()))
        .children(income)
        .children(debt(character, None, cx));
    let rows: Vec<_> = picks
        .enumerate()
        .map(|(i, (pick, cost))| lifestyle_row(rules, character, i, pick, cost, cx))
        .collect();
    let offers = offers(rules, character);
    let add = picker("lifestyle-add", tr!("Add lifestyle"), offers, cx);
    let head = list_head(
        tr!("Lifestyles"),
        String::new(),
        add.into_iter().collect(),
        cx,
    );
    div()
        .v_flex()
        .gap_6()
        .w_full()
        .max_w(px(PAGE))
        .text_sm()
        .child(
            div()
                .h_flex()
                .items_start()
                .gap_8()
                .child(
                    div()
                        .v_flex()
                        .flex_none()
                        .w(px(300.0))
                        .gap_4()
                        .child(nuyen_gauge(rules, character, cx))
                        .children(gear_karma(rules, character, cx)),
                )
                .child(summary),
        )
        .child(magic_list(head, rows, tr!("No lifestyle chosen"), cx))
}

/// What is owed for the home, or to a creditor, and the way to pay it back.
fn debt(character: &Character, home: Option<usize>, cx: &mut Context<Persona>) -> Option<Div> {
    let most = owed(character, home);
    let missed = home.map_or(0, |i| character.lifestyles[i].missed);
    let missed = (missed > 0).then(|| {
        let months = counted(missed.into(), tr!("month"), tr!("months"));
        tr!(" · {months} missed in a row", months)
    });
    let text = tr!("Rent owed: {nuyen}", nuyen = nuyen(most)) + &missed.unwrap_or_default();
    let id = home.map_or("debt-pay".into(), |i| format!("lifestyle-{i}-pay"));
    let pay = Button::new(SharedString::from(id))
        .label(tr!("Pay back…"))
        .small()
        .on_click(
            cx.listener(move |this, _, window, cx| ask_pay_back(this, home, most, window, cx)),
        );
    (most > 0).then(|| {
        div()
            .h_flex()
            .gap_3()
            .child(div().text_color(cx.theme().danger).child(text))
            .child(pay)
    })
}

/// Asks how much of what is owed is paid back, at first all of it.
fn ask_pay_back(
    this: &Persona,
    home: Option<usize>,
    most: u32,
    window: &mut Window,
    cx: &mut Context<Persona>,
) {
    let Some(picker) = CurrencyPicker::new(this, MoneyFor::Price, (None, 0), window, cx) else {
        return;
    };
    let (below, shown) = (picker.clone(), picker.clone());
    let read = move |text: &str| parse_nuyen(text).filter(|n| (1..=most).contains(n));
    ask_fields(
        tr!("Pay back rent"),
        (
            move |place, cx| (place == 1).then(|| below.rows(cx)),
            [(tr!("Nuyen"), &most.to_string())],
        ),
        [tr!("Pay")],
        move |[text], cx| {
            Some(match read(text) {
                Some(amount) => {
                    let price = i32::try_from(amount).unwrap_or(i32::MAX);
                    let other = shown.priced(-price, cx);
                    other.map(|text| match text.is_empty() {
                        true => nuyen(amount),
                        false => text,
                    })
                }
                None => Err(tr!("From {min} to {max}", min = 1, max = nuyen(most))),
            })
        },
        window,
        cx,
        move |this, _, cx, _, [text]| {
            if let (Some(amount), Ok(payment)) = (read(&text), picker.read(cx)) {
                // Only what the dialog accepts gets here.
                edit_with_rules(this, cx, |r, c| {
                    drop(payment.pay(r, c, |c| pay_debt(c, home, amount)));
                });
            }
        },
    );
}

/// "2,000¥ a month, 3 months".
pub(super) fn paid_text(pick: &LifestylePick, cost: &LifestyleCost) -> String {
    match pick.permanent {
        true => tr!("permanent").into(),
        false => tr!(
            "{nuyen} a month, {months}",
            nuyen = nuyen(cost.month),
            months = counted(pick.months.into(), tr!("month"), tr!("months"))
        ),
    }
}

/// What costs nuyen every month besides the lifestyles.
pub(super) fn expenses(rules: &Rules, character: &Character) -> Vec<(String, u32)> {
    let costs = character.upkeep(rules).into_iter();
    let costs = costs.map(|(source, cost)| (source_label(rules, source), cost));
    let groups = character.magical_groups().iter();
    let dues = groups.filter(|g| g.dues > 0).map(|group| {
        let label = tr!("Dues of {group}", group = group.name);
        (label, character.dues_in_nuyen(rules, group))
    });
    costs.chain(dues).collect()
}

/// The same where the label has to say that it is for a month.
pub(super) fn upkeep(rules: &Rules, character: &Character) -> Vec<(String, u32)> {
    let expenses = expenses(rules, character).into_iter();
    let expenses = expenses.map(|(source, cost)| (tr!("{source}, a month", source), cost));
    expenses.collect()
}

/// What comes in every month.
pub(super) fn income(rules: &Rules, character: &Character) -> Vec<(String, String)> {
    let salary = Some(character.salary(rules)).filter(|n| *n > 0);
    let salary = salary.map(|n| (Income::Salary, nuyen(n)));
    let fund = character.trust_fund(rules);
    let fund = fund.map(|(fund, _)| (Income::TrustFund, fund_text(fund)));
    let income = salary.into_iter().chain(fund);
    let income = income.map(|(from, n)| (tr!("{source}, a month", source = income_name(from)), n));
    income.collect()
}

/// "3D6 × 60¥".
pub(super) fn starting_dice_text(start: &StartingNuyen) -> String {
    tr!(
        "{dice}D6 × {nuyen}",
        dice = start.dice,
        nuyen = nuyen(start.times)
    )
}

fn lifestyle_name(rules: &Rules, id: &str) -> String {
    display_name(rules, "lifestyles", id)
}

/// The lifestyles the character's books have.
fn listed<'a>(rules: &'a Rules, character: &'a Character) -> impl Iterator<Item = &'a Lifestyle> {
    let all = rules.lifestyles.iter();
    all.filter(|l| allowed(rules, character, "lifestyles", &l.id))
}

fn offers(rules: &Rules, character: &Character) -> Vec<Offer> {
    let left = nuyen_left(rules, character);
    let offers = listed(rules, character).map(|lifestyle| {
        let id = lifestyle.id.clone();
        let add = rules_action(move |_, c| c.lifestyles.push(LifestylePick::new(id.clone())));
        // With what this character pays more.
        let mut with = character.clone();
        let pick = LifestylePick::new(lifestyle.id.clone());
        with.lifestyles.push(pick);
        let costs = with.lifestyle_costs(rules);
        let month = costs.last().map_or(0, |c| c.month);
        let source = source_text(rules, "lifestyles", &lifestyle.id);
        Offer {
            note: nuyen(month),
            affordable: Some(i64::from(month) <= left),
            about: [
                (tr!("A month"), nuyen(month)),
                (
                    tr!("Starting nuyen"),
                    starting_dice_text(&lifestyle.starting_nuyen),
                ),
            ]
            .into_iter()
            .chain(
                advanced(character)
                    .then(|| advanced_lines(lifestyle))
                    .into_iter()
                    .flatten(),
            )
            .chain(rule_lines(
                notes(rules, "lifestyles", &lifestyle.id).to_vec(),
            ))
            .chain(source)
            .collect(),
            ..Offer::new(lifestyle_name(rules, &lifestyle.id), Pick::Add(add))
        }
    });
    offers.collect()
}

/// Whether the character's books have levels, points and entertainments (Run Faster p.216).
pub(super) fn advanced(character: &Character) -> bool {
    character.rules.allows(RUN_FASTER)
}

/// The levels and points of a lifestyle.
fn advanced_lines(lifestyle: &Lifestyle) -> Vec<(&'static str, String)> {
    let levels = lifestyle.levels.iter();
    let levels = levels.map(|(category, LevelRange(level, max))| {
        (category.name(), tr!("{level}, at most {max}", level, max))
    });
    let rolled = if lifestyle.rolls_points {
        tr!(" + 1D6")
    } else {
        ""
    };
    let points = format!("{}{rolled}", lifestyle.points);
    levels.chain([(tr!("Lifestyle points"), points)]).collect()
}

/// Notes as lines of a details pane, the first one labelled.
fn rule_lines(notes: impl IntoIterator<Item = String>) -> Vec<(&'static str, String)> {
    let labels = std::iter::once(tr!("Rules")).chain(std::iter::repeat(""));
    labels.zip(notes).collect()
}

/// Edits the home at `i`.
fn edit_home(
    i: usize,
    f: impl Fn(&mut LifestylePick) + 'static,
) -> impl Fn(&Rules, &mut Character) + 'static {
    move |_, c| {
        if let Some(pick) = c.lifestyles.get_mut(i) {
            f(pick)
        }
    }
}

fn lifestyle_row(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
    cost: &LifestyleCost,
    cx: &mut Context<Persona>,
) -> Div {
    let label = lifestyle_label(rules, pick);
    let primary = pick.lifestyle(rules).filter(|_| i == 0);
    let primary = primary.map(|l| {
        let mark = if character.lifestyles.len() > 1 {
            tr!("Primary · ")
        } else {
            ""
        };
        format!(
            "{mark}{}",
            tr!(
                "Starting nuyen {roll}",
                roll = starting_dice_text(&l.starting_nuyen)
            )
        )
    });
    let month = Breakdown::lifestyle(rules, tr!("{label} a month", label), cost);
    let month = month.button(format!("lifestyle-{i}-cost"), cx);
    let month = div().h_flex().flex_none().gap_1().child(month);
    let month = month.child(muted(tr!("a month"), cx));
    let title = div()
        .h_flex()
        .gap_2()
        .child(name_cell(label.clone(), primary.unwrap_or_default(), false, cx).font_semibold())
        .child(month)
        .child(edit_menu(rules, i, pick, cx))
        .child(remove_button(
            format!("lifestyle-{i}-remove"),
            cx,
            move |this, window, cx| {
                let remove = rules_action(move |_, c| drop(c.lifestyles.remove(i)));
                remove(this, window, cx)
            },
        ));

    let kinds = listed(rules, character).map(|l| (lifestyle_name(rules, &l.id), l.id.clone()));
    let kind = select(
        format!("lifestyle-{i}-kind"),
        lifestyle_name(rules, &pick.id),
        kinds.collect(),
        cx,
        move |r, c, id| set_lifestyle(r, c, i, id),
    );
    let set = |f: fn(&mut LifestylePick, u8)| {
        move |_: &Rules, c: &mut Character, n: u8| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                f(pick, n)
            }
        }
    };
    let least = pick
        .lifestyle(rules)
        .map_or(1, |l| u8::from(!l.unused_is_free));
    let months = (!pick.permanent).then(|| {
        // For as much as this many it is permanent.
        let max = (PERMANENT_MONTHS - 1).max(pick.months);
        let id = format!("lifestyle-{i}-months");
        let months = asking_stepper(id, pick.months, least..=max, cx, set(|p, n| p.months = n));
        labelled(tr!("Months"), months, cx)
    });
    let permanent = checkbox(
        format!("lifestyle-{i}-permanent"),
        pick.permanent,
        cx,
        move |_, c, on| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                pick.permanent = on;
            }
        },
    );
    let permanent = with_tooltip(
        format!("lifestyle-{i}-permanent-about"),
        tr!("Costs {months} months at once", months = PERMANENT_MONTHS),
        permanent.label(capitalized(tr!("permanent"))),
    );
    let people = stepper(
        format!("lifestyle-{i}-people"),
        pick.people,
        near(pick.people, [1, u8::MAX]),
        cx,
        set(|p, n| p.people = n),
    );
    let people = with_tooltip(
        format!("lifestyle-{i}-people-about"),
        if advanced(character) && character.rules.allows(HARD_TARGETS) {
            tr!(
                "Everyone who lives there, this character included. They split the cost, and each after the first adds a lifestyle point."
            )
        } else {
            tr!("Everyone who lives there, this character included. They split the cost.")
        },
        labelled(tr!("People"), people, cx),
    );
    let rolls = advanced(character) && pick.lifestyle(rules).is_some_and(|l| l.rolls_points);
    let rolled = rolls.then(|| {
        let id = format!("lifestyle-{i}-rolled");
        let rolled = stepper(id, pick.rolled, 1..=6, cx, set(|p, n| p.rolled = n));
        with_tooltip(
            format!("lifestyle-{i}-rolled-about"),
            tr!("Lifestyle points rolled for this month"),
            labelled(tr!("1D6 roll"), rolled, cx),
        )
    });
    let terms = div()
        .h_flex()
        .flex_wrap()
        .gap_x_5()
        .gap_y_2()
        .child(kind)
        .child(people)
        .children(rolled)
        .children(months)
        .child(permanent);

    // Without the book, raised levels can still be lowered.
    let shown = advanced(character) || !pick.raised.is_empty();
    let levels = shown.then(|| levels(rules, character, i, pick, cx));
    let extras = extra_rows(rules, character, i, pick, cx);
    let add = extra_offers(rules, character, i, pick);
    let label = match advanced(character) {
        true => tr!("Add option or entertainment"),
        false => tr!("Add option"),
    };
    let add = picker(format!("lifestyle-{i}-add"), label, add, cx);
    div()
        .v_flex()
        .gap_3()
        .py_3()
        .border_b_1()
        .border_color(cx.theme().border)
        .child(title)
        .child(terms)
        .children(debt(character, Some(i), cx))
        .children(levels)
        .child(div().v_flex().children(extras))
        .children(add.map(|add| div().h_flex().child(add)))
}

/// What the player calls the home, and which one is the primary.
fn edit_menu(
    rules: &Rules,
    i: usize,
    pick: &LifestylePick,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let set_name = move |this: &mut Persona, cx: &mut Context<Persona>, name: String| {
        this.edit(cx, |c| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                pick.name = name;
            }
        })
    };
    let title = tr!("Name of {home}", home = lifestyle_label(rules, pick));
    let present = pick.name.clone();
    let rename: MenuAction = Rc::new(move |_, window, cx| {
        let set = move |this: &mut Persona, _: &mut Window, cx: &mut Context<Persona>, name| {
            set_name(this, cx, name)
        };
        ask_in(
            title.clone(),
            &present,
            tr!("Rename"),
            |_| None,
            window,
            cx,
            set,
        )
    });
    let mut items = vec![(tr!("Rename…").to_owned(), rename)];
    if !pick.name.is_empty() {
        let unname: MenuAction = Rc::new(move |this, _, cx| set_name(this, cx, String::new()));
        items.push((tr!("Remove name").into(), unname));
    }
    if i > 0 {
        let primary = rules_action(move |_, c| set_primary_lifestyle(c, i));
        items.push((tr!("Make primary").into(), primary));
    }
    menu(format!("lifestyle-{i}-edit"), tr!("Edit").into(), items, cx)
}

/// A control with its label before it.
fn labelled(label: &'static str, control: impl IntoElement, cx: &App) -> Div {
    div()
        .h_flex()
        .gap_2()
        .child(muted(label, cx))
        .child(control)
}

/// The categories with their levels and what those mean, and the lifestyle points.
fn levels(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
    cx: &mut Context<Persona>,
) -> Div {
    let LifestylePoints { spent, available } = character.lifestyle_points(rules, pick);
    let [spent, available] = [spent, available].map(i64::from);
    let (number, about) = left_of(available - spent, available.to_string(), |n| n.to_string());
    let points = gauge(tr!("Lifestyle points"), number, about, spent, available, cx);
    let categories = LifestyleCategory::ALL.map(|category| {
        let (text, about) = category_text(rules, character, pick, category);
        with_tooltip(
            format!("lifestyle-{i}-{category:?}-about"),
            about,
            level(rules, i, pick, category, text, cx),
        )
        .into_any_element()
    });
    let categories = div()
        .h_flex()
        .flex_1()
        .min_w_0()
        .flex_wrap()
        .items_start()
        .gap_4()
        .children(categories);
    div()
        .h_flex()
        .items_start()
        .gap_8()
        .child(points.flex_none().w(px(170.0)))
        .child(categories)
}

/// One category: its name, a stepper, a box for each level up to the maximum and what the
/// level means.
fn level(
    rules: &Rules,
    i: usize,
    pick: &LifestylePick,
    category: LifestyleCategory,
    text: String,
    cx: &mut Context<Persona>,
) -> Div {
    let CategoryLevel { level, max } = pick.level(rules, category);
    let raised = pick.raised.get(&category).copied().unwrap_or(0);
    let [level, max] = [level, max].map(|n| u8::try_from(n).unwrap_or(0));
    let unraised = level.saturating_sub(raised);
    let id = format!("lifestyle-{i}-{category:?}");
    // One above its maximum can still be lowered.
    let steps = stepper(id, level, unraised..=max.max(level), cx, move |_, c, to| {
        if let Some(pick) = c.lifestyles.get_mut(i) {
            set_raised(pick, category, (raised + to).saturating_sub(level));
        }
    });
    let theme = cx.theme();
    let boxes = (1..=max.max(level)).map(|n| {
        let square = div().size_2p5().border_1();
        match n {
            n if n > level => square.border_color(theme.muted_foreground),
            n if n > max => square.border_color(theme.danger).bg(theme.danger),
            _ => square.border_color(theme.primary).bg(theme.primary),
        }
    });
    let boxes = div().h_flex().gap_1().children(boxes);
    // Two fit beside the points in the narrowest window.
    cell(200.0)
        .v_flex()
        .gap_1()
        .child(heading(category.name(), cx))
        .child(div().h_flex().gap_3().child(steps).child(boxes))
        .child(muted(text, cx).text_xs())
}

/// What the level of a category means, in short and in full.
pub(super) fn category_text(
    rules: &Rules,
    character: &Character,
    pick: &LifestylePick,
    category: LifestyleCategory,
) -> (String, String) {
    match category {
        LifestyleCategory::Comforts => {
            let fatigue = character.fatigue(rules, pick);
            let mut more = match fatigue.from_allergies() {
                0 => String::new(),
                n => tr!(", up to +{n} for allergies", n),
            };
            if pick.comforts_change != 0 {
                let change = format!("{:+}", pick.comforts_change);
                more += &tr!(" · {change} this month", change);
            }
            let mut about = tr!("Damage to resist at the start of a session").to_owned();
            for (source, more) in &fatigue.allergies {
                let source = source_label(rules, *source);
                about.push('\n');
                about += &tr!(
                    "+{more} for {source} if food or surroundings have the allergen",
                    more,
                    source
                );
            }
            (
                tr!("Fatigue {damage}S{more}", damage = fatigue.damage, more),
                about,
            )
        }
        LifestyleCategory::Security => {
            let level = pick.level(rules, category).level.max(0);
            let level = 2 * level;
            let about = [
                tr!("Opposes the Sneaking + Agility of burglars while you are away").to_owned(),
                tr!("Items above Availability {level} draw thieves", level),
            ];
            (
                tr!("{level} dice against burglars", level),
                about.join("\n"),
            )
        }
        LifestyleCategory::Neighborhood => {
            let response = pick.response_time(rules);
            (
                tr!(
                    "{zone} zone, {time}",
                    zone = response.zone,
                    time = response.in_words()
                ),
                tr!("How long security, fire and medical services take to come").into(),
            )
        }
    }
}

/// "+1 point", "2 points"; nothing for none.
fn points_text(points: impl Into<i32>, sign: bool) -> String {
    match points.into() {
        0 => String::new(),
        n => {
            let points = if n.abs() == 1 {
                tr!("point")
            } else {
                tr!("points")
            };
            if sign {
                format!("{n:+} {points}")
            } else {
                format!("{n} {points}")
            }
        }
    }
}

fn kind_title(kind: EntertainmentKind) -> &'static str {
    match kind {
        EntertainmentKind::Asset => tr!("Asset"),
        EntertainmentKind::Service => tr!("Service"),
        EntertainmentKind::Outing => tr!("Outing"),
    }
}

/// What an option adds to the cost: "-10%", "+1,000¥".
fn option_cost(option: &LifestyleOption) -> String {
    match (option.percent, option.cost) {
        (0, 0) => String::new(),
        (0, cost) => signed_nuyen(cost.into()),
        (percent, _) => format!("{percent:+}%"),
    }
}

/// What an entry does and says, for a details pane or a tooltip.
fn rules_of(rules: &Rules, category: &'static str, id: &str, effects: &[Effect]) -> Vec<String> {
    let source = Source::entry(category, id);
    let effects = effect_lines(rules, effects, source, &[]).into_iter();
    let effects = effects.map(|(label, by)| format!("{label}: {by}"));
    effects.chain(notes(rules, category, id).to_vec()).collect()
}

/// The options and entertainments the home has, each with what it costs and Remove.
fn extra_rows(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
    cx: &mut Context<Persona>,
) -> Vec<AnyElement> {
    let points = |text: String| {
        if advanced(character) {
            text
        } else {
            String::new()
        }
    };
    let mut rows = Vec::new();
    for (n, id) in pick.options.iter().enumerate() {
        let remove = edit_home(i, move |pick| {
            pick.options.remove(n);
        });
        let key = format!("lifestyle-{i}-option-{n}");
        rows.push(option_row(rules, key, id, &points, false, cx, remove));
    }
    for (n, chosen) in pick.entertainments.iter().enumerate() {
        let key = format!("lifestyle-{i}-entertainment-{n}");
        rows.push(entertainment_row(
            rules,
            character,
            [i, n],
            pick,
            chosen,
            cx,
        ));
        for (k, id) in chosen.options.iter().enumerate() {
            let remove = edit_home(i, move |pick| {
                if let Some(e) = pick.entertainments.get_mut(n) {
                    e.options.remove(k);
                }
            });
            rows.push(option_row(
                rules,
                format!("{key}-{k}"),
                id,
                &points,
                true,
                cx,
                remove,
            ));
        }
    }
    rows
}

fn option_row(
    rules: &Rules,
    key: String,
    id: &str,
    points: &dyn Fn(String) -> String,
    of_asset: bool,
    cx: &mut Context<Persona>,
    remove: impl Fn(&Rules, &mut Character) + 'static,
) -> AnyElement {
    let option = lifestyle_option(rules, id);
    let name = display_name(rules, "lifestyle-options", id);
    let given = option.map_or(String::new(), |o| points(points_text(o.points, true)));
    let about = option.map_or(Vec::new(), |o| {
        rules_of(rules, "lifestyle-options", id, &o.effects)
    });
    let cost = option.map_or(String::new(), option_cost);
    let name = name_cell(name, joined([tr!("Option").into(), given]), false, cx);
    let row = ruled_row(cx)
        .gap_3()
        .when(of_asset, |row| row.pl_6())
        .child(name)
        .child(cell(COST).text_right().child(cost))
        .child(removes(format!("{key}-remove"), cx, remove));
    explained(key, about, row)
}

/// The width of the cost column.
const COST: f32 = 90.0;

fn removes(
    id: String,
    cx: &mut Context<Persona>,
    remove: impl Fn(&Rules, &mut Character) + 'static,
) -> Button {
    let remove = rules_action(remove);
    remove_button(id, cx, move |this, window, cx| remove(this, window, cx))
}

/// The row with its rules in a tooltip, if it has any.
fn explained(key: String, about: Vec<String>, row: Div) -> AnyElement {
    if about.is_empty() {
        row.into_any_element()
    } else {
        with_tooltip(format!("{key}-about"), about.join("\n"), row).into_any_element()
    }
}

/// What is not empty, with a dot between.
fn joined(texts: impl IntoIterator<Item = String>) -> String {
    let texts = texts.into_iter().filter(|t| !t.is_empty());
    texts.collect::<Vec<_>>().join(" · ")
}

fn entertainment_row(
    rules: &Rules,
    character: &Character,
    [i, n]: [usize; 2],
    pick: &LifestylePick,
    chosen: &EntertainmentPick,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let key = format!("lifestyle-{i}-entertainment-{n}");
    let label = entertainment_label(rules, chosen);
    let remove = removes(
        format!("{key}-remove"),
        cx,
        edit_home(i, move |pick| {
            pick.entertainments.remove(n);
        }),
    );
    let Some(entertainment) = chosen.entertainment(rules) else {
        let row = ruled_row(cx).gap_3();
        let row = row.child(name_cell(label, String::new(), false, cx));
        return row.child(remove).into_any_element();
    };
    let points = match pick.provides(rules, entertainment) {
        true => tr!("comes with the place").into(),
        false => points_text(pick.points_for(rules, chosen), false),
    };
    let kind = kind_title(entertainment.kind).to_owned();
    let steps = entertainment.max_points.map(|max| {
        let least = entertainment.points;
        let id = format!("{key}-points");
        let points = chosen.points.unwrap_or(least);
        stepper(id, points, least..=max, cx, move |_, c, to| {
            let pick = c.lifestyles.get_mut(i);
            if let Some(e) = pick.and_then(|p| p.entertainments.get_mut(n)) {
                e.points = (to > least).then_some(to);
            }
        })
    });
    let sold = character.buys_without_points(rules, pick, entertainment);
    let without_points = (sold || chosen.without_points).then(|| {
        let id = format!("{key}-without-points");
        let bought = checkbox(id.clone(), chosen.without_points, cx, move |_, c, on| {
            let pick = c.lifestyles.get_mut(i);
            if let Some(e) = pick.and_then(|p| p.entertainments.get_mut(n)) {
                e.without_points = on;
            }
        });
        with_tooltip(
            format!("{id}-about"),
            tr!("Costs its full price in nuyen instead of lifestyle points"),
            bought.label(tr!("No points")),
        )
    });
    let offers = rules.lifestyle_options.iter().filter(|o| {
        let new = o.repeatable || !chosen.options.contains(&o.id);
        new && o.on != OptionOn::Home && character.has_home_entry(rules, "lifestyle-options", &o.id)
    });
    let offers = offers.filter_map(|o| {
        let problem = character.option_problem(rules, pick, Some(chosen), o);
        // Those for another kind of asset or lifestyle are not worth a line.
        let other = o.on == OptionOn::Workplace && !entertainment.workplace
            || o.on == OptionOn::SmallAsset && problem.is_some();
        (!other).then(|| {
            option_offer(rules, character, o, problem, move |c, id| {
                let pick = c.lifestyles.get_mut(i);
                if let Some(e) = pick.and_then(|p| p.entertainments.get_mut(n)) {
                    e.options.push(id);
                }
            })
        })
    });
    let options = picker(
        format!("{key}-options"),
        tr!("Options"),
        offers.collect(),
        cx,
    );
    let cost = pick.entertainment_cost(rules, chosen);
    let cost = match cost {
        0 => tr!("included").to_owned(),
        cost => nuyen(cost),
    };
    let row = ruled_row(cx)
        .gap_3()
        .child(name_cell(label, joined([kind, points]), false, cx))
        .children(steps)
        .children(without_points)
        .children(options)
        .child(cell(COST).text_right().child(cost))
        .child(remove);
    let about = rules_of(rules, "entertainments", &chosen.id, &entertainment.effects);
    explained(key, about, row)
}

/// What the home can still get, in groups.
fn extra_offers(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
) -> Vec<Offer> {
    let options = rules.lifestyle_options.iter().filter(|o| {
        let new = !pick.options.contains(&o.id);
        new && o.on == OptionOn::Home && character.has_home_entry(rules, "lifestyle-options", &o.id)
    });
    let options = options.map(|o| {
        let problem = character.option_problem(rules, pick, None, o);
        let offer = option_offer(rules, character, o, problem, move |c, id| {
            if let Some(pick) = c.lifestyles.get_mut(i) {
                pick.options.push(id);
            }
        });
        Offer {
            group: Some(tr!("Option").into()),
            ..offer
        }
    });
    let has = |e: &Entertainment| character.has_home_entry(rules, "entertainments", &e.id);
    let entertainments = rules.entertainments.iter().filter(|e| {
        let new = e.repeatable || pick.entertainments.iter().all(|other| other.id != e.id);
        let mut newer = rules.entertainments.iter();
        new && has(e) && !newer.any(|other| other.replaces.as_ref() == Some(&e.id) && has(other))
    });
    let entertainments = entertainments.map(|e| entertainment_offer(rules, character, i, pick, e));
    options.chain(entertainments).collect()
}

fn option_offer(
    rules: &Rules,
    character: &Character,
    option: &LifestyleOption,
    problem: Option<String>,
    add: impl Fn(&mut Character, String) + 'static,
) -> Offer {
    let id = option.id.clone();
    let name = display_name(rules, "lifestyle-options", &id);
    let cost = option_cost(option);
    let points = match advanced(character) {
        true => points_text(option.points, true),
        false => String::new(),
    };
    let lines = [
        (tr!("A month"), cost.clone()),
        (tr!("Lifestyle points"), points.clone()),
    ];
    let levels = option.levels.iter();
    let levels = levels.map(|(c, by)| (c.name(), tr!("level {by}", by = format!("{by:+}"))));
    let maximums = option.maximums.iter();
    let maximums = maximums.map(|(c, by)| (c.name(), tr!("maximum {by}", by = format!("{by:+}"))));
    let about = lines.into_iter().filter(|(_, value)| !value.is_empty());
    let about = about.chain(levels).chain(maximums);
    let about = about.chain(rule_lines(rules_of(
        rules,
        "lifestyle-options",
        &id,
        &option.effects,
    )));
    let source = source_text(rules, "lifestyle-options", &id);
    Offer {
        note: joined([points, cost]),
        problem: problem.map(|p| capitalized(&with_names(rules, &p))),
        about: about.chain(source).collect(),
        ..Offer::new(
            name,
            Pick::Add(rules_action(move |_, c| add(c, id.clone()))),
        )
    }
}

fn entertainment_offer(
    rules: &Rules,
    character: &Character,
    i: usize,
    pick: &LifestylePick,
    entertainment: &Entertainment,
) -> Offer {
    let id = entertainment.id.clone();
    let LifestylePoints { spent, available } = character.lifestyle_points(rules, pick);
    let fits =
        |new: &EntertainmentPick| spent + u32::from(pick.points_for(rules, new)) <= available;
    let new = new_entertainment(rules, character, pick, entertainment);
    let (cost, points) = (
        pick.entertainment_cost(rules, &new),
        pick.points_for(rules, &new),
    );
    let pays = i64::from(cost) <= nuyen_left(rules, character);
    let affordable = pays && fits(&new);
    let month = match (cost, &entertainment.free_from) {
        (0, _) => tr!("included").to_owned(),
        (cost, None) => nuyen(cost),
        (cost, _) if new.without_points => nuyen(cost),
        (cost, Some(from)) => {
            tr!(
                "{cost}, included with {lifestyle}",
                cost = nuyen(cost),
                lifestyle = lifestyle_name(rules, from)
            )
        }
    };
    let cost = match cost {
        0 => String::new(),
        cost => nuyen(cost),
    };
    let spends = match entertainment.max_points {
        Some(max) if points > 0 => tr!("{points} to {max} points", points, max),
        _ if new.without_points => tr!("no points").into(),
        _ => points_text(points, false),
    };
    let name = display_name(rules, "entertainments", &id);
    let push = move |c: &mut Character, detail: String| {
        if let Some(pick) = c.lifestyles.get_mut(i) {
            pick.entertainments.push(EntertainmentPick {
                detail,
                ..new.clone()
            });
        }
    };
    let add = if entertainment.named {
        Pick::Name(
            tr!("Name").into(),
            Rc::new(move |this, cx, detail| this.edit(cx, |c| push(c, detail))),
        )
    } else {
        Pick::Add(rules_action(move |_, c| push(c, String::new())))
    };
    let about = [
        (tr!("A month"), month),
        (tr!("Lifestyle points"), spends.clone()),
    ];
    let about = about.into_iter().filter(|(_, value)| !value.is_empty());
    let about = about.chain(rule_lines(rules_of(
        rules,
        "entertainments",
        &entertainment.id,
        &entertainment.effects,
    )));
    let source = source_text(rules, "entertainments", &entertainment.id);
    let problem = character.entertainment_problem(rules, pick, entertainment);
    Offer {
        note: joined([spends, cost]),
        group: Some(kind_title(entertainment.kind).into()),
        affordable: Some(affordable),
        problem: problem.map(|p| capitalized(&with_names(rules, &p))),
        about: about.chain(source).collect(),
        ..Offer::new(name, add)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hard_targets_changes_what_is_offered() {
        let (rules, mut c) = rules_and_human();
        c.gear_karma = 100;
        c.rules.allow_book("book/rf", true);
        let mut home = LifestylePick::new("lifestyle/middle".into());
        // All four points are spent.
        let picks = ["entertainment/gym", "entertainment/zen-den"];
        home.entertainments = picks.map(|id| EntertainmentPick::new(id.into())).into();
        c.lifestyles = vec![home];
        let offer = |c: &Character, name: &str| {
            let mut offers = extra_offers(&rules, c, 0, &c.lifestyles[0]).into_iter();
            let offer = offers.find(|o| o.label == name);
            offer.map(|o| (o.note, o.affordable))
        };
        let pool = |c: &Character| offer(c, "Swimming Pool").unwrap();
        assert_eq!(pool(&c), ("1 point".into(), Some(false)));
        assert!(offer(&c, "Grid Subscription").is_some());

        c.rules.allow_book("book/ht", true);
        assert_eq!(pool(&c), ("no points · 100¥".into(), Some(true)));
        // Below High it still takes points.
        let armory = offer(&c, "Armory").unwrap();
        assert_eq!(armory, ("2 points · 1,000¥".into(), Some(false)));
        assert!(offer(&c, "Grid Subscription").is_none());
        assert!(offer(&c, "Grid Subscription: Local Grid").is_some());

        // Its additions build on Run Faster.
        c.rules.allow_book("book/rf", false);
        assert!(offer(&c, "Lax Security").is_none());
        assert!(offer(&c, "Cramped").is_some());
    }
}
