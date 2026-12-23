use super::*;

const CATEGORIES: [(GearCategory, &str); 10] = [
    (GearCategory::Commlinks, "Commlinks"),
    (GearCategory::Cyberdecks, "Cyberdecks"),
    (GearCategory::RiggerConsoles, "Rigger consoles"),
    (GearCategory::Accessories, "Accessories"),
    (GearCategory::RfidTags, "RFID tags"),
    (GearCategory::Communications, "Communications"),
    (GearCategory::Programs, "Programs"),
    (GearCategory::Software, "Software"),
    (GearCategory::Identification, "Identification"),
    (GearCategory::Tools, "Tools"),
];

/// A pick's place in the list, and for a part its place in that pick.
type Place = (usize, Option<usize>);

/// The nuyen left and what was bought, by category.
pub(super) fn gear(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let (spent, budget) = (character.nuyen_spent(rules), character.nuyen(rules));
    let left = i64::from(budget) - i64::from(spent);
    let sign = if left < 0 { "-" } else { "" };
    let number = format!("{sign}{}", nuyen(left.unsigned_abs() as u32));
    let about = format!("left of {}", nuyen(budget));
    let gauge = gauge("Nuyen", number, about, spent.into(), budget.into(), cx);
    let add = picker("gear-add", "Add gear", offers(rules, character, left), cx);
    let about = format!("{} spent", nuyen(spent));
    let head = list_head("Gear", about, add.into_iter().collect(), cx);
    let mut list = div().v_flex().child(head);
    if character.gear.is_empty() {
        list = list.child(muted("Nothing bought", cx).py_2());
    }
    // Unknown items are listed too, so they can be removed.
    let titles = CATEGORIES.map(|(category, title)| (Some(category), title));
    for (category, title) in [(None, "Unknown")].into_iter().chain(titles) {
        let of = |pick: &GearPick| pick.gear(rules).map(|g| g.category) == category;
        let picks: Vec<_> = (0..character.gear.len())
            .filter(|&i| of(&character.gear[i]))
            .collect();
        if picks.is_empty() {
            continue;
        }
        list = list.child(head_row(cx).mt_2().child(title));
        for i in picks {
            let pick = &character.gear[i];
            list = list
                .child(row(rules, character, (i, None), cx))
                .children(included_rows(rules, pick, cx).map(|r| r.pl_6()));
            for (part, with) in pick.with.iter().enumerate() {
                list = list
                    .child(row(rules, character, (i, Some(part)), cx))
                    .children(included_rows(rules, with, cx).map(|r| r.pl_12()));
            }
        }
    }
    div()
        .v_flex()
        .gap_6()
        .w(px(820.0))
        .text_sm()
        .child(gauge.w(px(300.0)))
        .child(list)
}

/// Name, what limits it, its choices, price and Remove.
fn row(rules: &Rules, character: &Character, place: Place, cx: &mut Context<Persona>) -> Div {
    let (i, part) = place;
    let host = &character.gear[i];
    let pick = part.map_or(host, |part| &host.with[part]);
    let id = format!("gear-{i}-{part:?}");
    let gear = pick.gear(rules);
    let excess = character.gear_excess(rules, pick);
    let bad = excess.is_some();
    let about = excess.unwrap_or_else(|| about(rules, pick));
    let mut about = note(about, cx);
    if bad {
        about = about.text_color(cx.theme().danger);
    }
    let mut row = ruled_row(cx).gap_2();
    if part.is_some() {
        row = row.pl_6();
    }
    row = row
        .child(div().min_w_0().child(gear_label(rules, pick)))
        .child(about)
        .child(div().flex_1());
    if let Some(detail) = &pick.detail {
        let set = move |c: &mut Character, text| edit_at(c, place, |p| p.detail = Some(text));
        let button = format!("{id}-detail");
        row = row.child(match suggestions(rules, &pick.id, set) {
            Some(nodes) => tree_menu(button, detail.clone(), nodes, cx),
            None => {
                let rename = ask_detail(rules, &pick.id, set);
                Button::new(SharedString::from(button))
                    .label(detail.clone())
                    .small()
                    .compact()
                    .on_click(cx.listener(move |this, _, window, cx| rename(this, window, cx)))
                    .into_any_element()
            }
        });
    }
    if let Some(gear) = gear {
        if part.is_none() {
            row = row.children(add_part(rules, gear, pick, i, cx));
        }
        if let Some([min, max]) = gear.ratings {
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, place, |p| set_rating(rules, p, n));
            };
            let rating = pick.rating.unwrap_or(0);
            row = row.child(note("Rating".into(), cx));
            let steps = stepper(format!("{id}-rating"), rating, min..=max, cx, set);
            row = row.child(steps);
        }
    }
    if part.is_none() {
        let set = move |_: &Rules, c: &mut Character, n| edit_at(c, place, |p| p.quantity = n);
        row = row.child(note("Quantity".into(), cx));
        // A narrow range keeps the stepper to two buttons.
        let max = pick.quantity.saturating_add(1);
        let steps = stepper(
            format!("{id}-quantity"),
            pick.quantity,
            max.saturating_sub(25).max(1)..=max,
            cx,
            set,
        );
        row = row.child(steps);
    }
    // The parts have prices of their own.
    let alone = GearPick {
        with: Vec::new(),
        ..pick.clone()
    };
    let price = nuyen(alone.cost(rules));
    row.child(cell(80.0).flex_none().text_right().child(price))
        .child(remove_button(
            format!("{id}-remove"),
            cx,
            move |this, window, cx| rules_action(move |_, c| remove(c, place))(this, window, cx),
        ))
}

/// What is built into the item, first what is sold by itself too; it can't be removed and costs nothing.
fn included_rows(rules: &Rules, pick: &GearPick, cx: &App) -> impl Iterator<Item = Div> {
    let gear = pick.gear(rules);
    let items = gear.map_or(&[][..], |g| &g.includes);
    let rows = items.iter().map(move |id| {
        ruled_row(cx)
            .gap_2()
            .child(display_name(rules, "gear", id))
            .child(note("Included".into(), cx))
    });
    let features = gear.map_or(&[][..], |g| &g.features);
    let features = features
        .iter()
        .map(|id| display_name(rules, "gear-features", id));
    let features = features.collect::<Vec<_>>().join(" · ");
    let line = (!features.is_empty()).then(|| {
        let text = note(format!("Built in: {features}"), cx);
        ruled_row(cx).py_2().child(text.flex_1().min_w_0())
    });
    rows.chain(line)
}

/// The item's name with the skill it is for.
pub(super) fn gear_label(rules: &Rules, pick: &GearPick) -> String {
    let mut label = display_name(rules, "gear", &pick.id);
    if let Some(skill) = &pick.skill {
        label += &format!(" ({})", display_name(rules, "skills", skill));
    }
    label
}

/// "Device 3 · Avail 6R", as far as the item has them.
fn about(rules: &Rules, pick: &GearPick) -> String {
    let mut parts = Vec::new();
    if let Some(gear) = pick.gear(rules) {
        if gear.pack > 1 {
            parts.push(format!("Packs of {}", gear.pack));
        }
        if let Some(rating) = gear.device_rating {
            parts.push(format!("Device {rating}"));
        }
    }
    let avail = pick.availability(rules);
    if avail.number > 0 {
        let letter = match avail.legality {
            None => "",
            Some(Legality::Restricted) => "R",
            Some(Legality::Forbidden) => "F",
        };
        parts.push(format!("Avail {}{letter}", avail.number));
    }
    parts.join(" · ")
}

/// One of the item at its lowest rating.
fn new_pick(gear: &Gear) -> GearPick {
    GearPick {
        id: gear.id.clone(),
        rating: gear.ratings.map(|[min, _]| min),
        quantity: 1,
        skill: None,
        detail: None,
        with: Vec::new(),
    }
}

/// Whether the part is worth its host's Rating: a weak licence gives a good fake SIN away.
fn shares_rating(part: &Gear) -> bool {
    part.ratings.is_some() && matches!(part.fits, Some(Fits::Item(_)))
}

/// One of the part for `host`, at the host's Rating where the two belong together.
fn new_part(gear: &Gear, host: &GearPick) -> GearPick {
    let mut part = new_pick(gear);
    if let (true, Some([min, max]), Some(rating)) = (shares_rating(gear), gear.ratings, host.rating)
    {
        part.rating = Some(rating.clamp(min, max));
    }
    part
}

/// Sets the Rating, also of the parts that share it and had the same one.
fn set_rating(rules: &Rules, pick: &mut GearPick, rating: u8) {
    let before = pick.rating.replace(rating);
    for part in &mut pick.with {
        if part.rating == before && part.gear(rules).is_some_and(shares_rating) {
            part.rating = Some(rating);
        }
    }
}

/// "from 2,500¥" where the price goes by rating.
fn lowest_price(rules: &Rules, gear: &Gear) -> String {
    let from = if gear.ratings.is_some() { "from " } else { "" };
    format!("{from}{}", nuyen(new_pick(gear).cost(rules)))
}

/// What the picker lists: everything sold on its own by the allowed books.
fn offers(rules: &Rules, character: &Character, left: i64) -> Vec<Offer> {
    let (limit, _) = character.gear_limits(rules);
    let sold = |g: &&Gear| g.fits.is_none() && allowed(rules, character, "gear", &g.id);
    rules
        .gear
        .iter()
        .filter(sold)
        .map(|gear| {
            let pick = new_pick(gear);
            let cost = pick.cost(rules);
            let price = lowest_price(rules, gear);
            let about = about(rules, &pick);
            let note = if about.is_empty() {
                price
            } else {
                format!("{about} · {price}")
            };
            let category = CATEGORIES.iter().find(|(c, _)| *c == gear.category);
            Offer {
                note,
                group: category.map(|(_, title)| title.to_string()),
                affordable: Some(i64::from(cost) <= left),
                avail: Some((pick.availability(rules).number, limit)),
                ..Offer::new(
                    display_name(rules, "gear", &gear.id),
                    buy(rules, character, gear, pick),
                )
            }
        })
        .collect()
}

/// Buys the pick, after asking for what its purchase has to name.
fn buy(rules: &Rules, character: &Character, gear: &Gear, pick: GearPick) -> Pick {
    let add = |pick: GearPick| {
        Pick::Add(Rc::new(move |this, _, cx| {
            let pick = pick.clone();
            this.edit(cx, |c| c.gear.push(pick))
        }))
    };
    match gear.choice {
        None => add(pick),
        Some(GearChoice::Detail) => Pick::Ask(ask_detail(rules, &gear.id, move |c, text| {
            c.gear.push(with_detail(&pick, text))
        })),
        Some(GearChoice::Skill) => {
            let skills = rules.skills.iter();
            let skills = skills.filter(|s| allowed(rules, character, "skills", &s.id));
            let mut choices: Vec<_> = skills
                .map(|s| {
                    let skill = Some(s.id.clone());
                    let pick = GearPick {
                        skill,
                        ..pick.clone()
                    };
                    Offer::new(display_name(rules, "skills", &s.id), add(pick))
                })
                .collect();
            choices.sort_by_cached_key(|o| o.label.to_lowercase());
            Pick::Choose(choices)
        }
    }
}

fn with_detail(pick: &GearPick, text: String) -> GearPick {
    GearPick {
        detail: Some(text),
        ..pick.clone()
    }
}

/// Asks for the detail of the item `id` and hands it to `set`.
fn ask_detail(
    rules: &Rules,
    id: &str,
    set: impl Fn(&mut Character, String) + 'static,
) -> MenuAction {
    let title = format!("{}: name", display_name(rules, "gear", id));
    ask_action(title, move |_, c, text| set(c, text))
}

/// The usual details to choose from, then a prompt for any other; `None` without any.
fn suggestions(
    rules: &Rules,
    id: &str,
    set: impl Fn(&mut Character, String) + Clone + 'static,
) -> Option<Vec<Node>> {
    let gear = rules.gear.iter().find(|g| g.id == id)?;
    let names = &rules.text("en", "gear", id)?.choices;
    let usual = gear.suggestions.iter().filter_map(|s| names.get(s));
    let mut nodes: Vec<_> = usual
        .map(|name| {
            let (set, text) = (set.clone(), name.clone());
            let action = rules_action(move |_, c| set(c, text.clone()));
            Node::Item(name.clone(), action)
        })
        .collect();
    if nodes.is_empty() {
        return None;
    }
    nodes.push(Node::Item("Custom...".into(), ask_detail(rules, id, set)));
    Some(nodes)
}

/// Menu of the parts that go into the item at `i`; `None` when none do.
fn add_part(
    rules: &Rules,
    host: &Gear,
    pick: &GearPick,
    i: usize,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let built_in = |id: &String| {
        let mut picks = std::iter::once(pick).chain(&pick.with);
        picks.any(|p| p.gear(rules).is_some_and(|g| g.includes.contains(id)))
    };
    let parts: Vec<_> = rules
        .gear
        .iter()
        .filter(|g| g.goes_into(host) && !built_in(&g.id))
        // Only what names something is of use twice.
        .filter(|g| g.choice.is_some() || pick.with.iter().all(|p| p.id != g.id))
        .map(|gear| {
            let part = new_part(gear, pick);
            let price = if shares_rating(gear) {
                nuyen(part.cost(rules))
            } else {
                lowest_price(rules, gear)
            };
            let label = format!("{} ({price})", display_name(rules, "gear", &gear.id));
            let includes = gear.includes.clone();
            let add = move |c: &mut Character, part| {
                edit_at(c, (i, None), |p| fit_part(p, part, &includes))
            };
            if gear.choice != Some(GearChoice::Detail) {
                return Node::Item(label, rules_action(move |_, c| add(c, part.clone())));
            }
            let set = move |c: &mut Character, text| add(c, with_detail(&part, text));
            match suggestions(rules, &gear.id, set.clone()) {
                Some(nodes) => Node::Sub(label, nodes),
                None => Node::Item(label, ask_detail(rules, &gear.id, set)),
            }
        })
        .collect();
    (!parts.is_empty()).then(|| tree_menu(format!("gear-{i}-part"), "Add part".into(), parts, cx))
}

/// Adds the part in place of those it includes, which would be paid twice.
fn fit_part(host: &mut GearPick, part: GearPick, includes: &[String]) {
    host.with.retain(|p| !includes.contains(&p.id));
    host.with.push(part);
}

fn edit_at(c: &mut Character, (i, part): Place, change: impl FnOnce(&mut GearPick)) {
    let pick = c.gear.get_mut(i);
    let pick = pick.and_then(|p| match part {
        None => Some(p),
        Some(part) => p.with.get_mut(part),
    });
    if let Some(pick) = pick {
        change(pick);
    }
}

fn remove(c: &mut Character, (i, part): Place) {
    match part {
        None if i < c.gear.len() => drop(c.gear.remove(i)),
        Some(part) if c.gear.get(i).is_some_and(|p| part < p.with.len()) => {
            c.gear[i].with.remove(part);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(rules: &Rules, id: &str) -> GearPick {
        new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
    }

    #[test]
    fn offers_name_price_and_availability() {
        let (rules, mut c) = rules_and_human();
        c.gear_karma = 1;
        let offers = offers(&rules, &c, 2000);
        let offer = |label: &str| offers.iter().find(|o| o.label == label).unwrap();
        let link = offer("Renraku Sensei");
        assert_eq!(link.note, "Device 3 · Avail 6 · 1,000¥");
        assert_eq!((link.affordable, link.avail), (Some(true), Some((6, 12))));
        let sin = offer("Fake SIN");
        assert_eq!(sin.note, "Avail 3F · from 2,500¥");
        assert_eq!(sin.affordable, Some(false));
        assert!(matches!(sin.pick, Pick::Ask(_)));
        assert!(matches!(offer("Tool kit").pick, Pick::Choose(_)));
        // Parts are bought on the item they go into.
        assert!(!offers.iter().any(|o| o.label == "Sim module"));
        assert!(offers.iter().all(|o| o.group.is_some()));
    }

    #[test]
    fn usual_licences_are_listed_before_custom() {
        let (rules, _) = rules_and_human();
        let labels = |id| {
            let nodes = suggestions(&rules, id, |_, _| {})?;
            let label = |n| match n {
                Node::Item(label, _) => label,
                _ => unreachable!(),
            };
            Some(nodes.into_iter().map(label).collect::<Vec<_>>())
        };
        let licences = labels("fake-license").unwrap();
        assert_eq!(licences.first().unwrap(), "Possession of firearms");
        assert_eq!(licences.last().unwrap(), "Custom...");
        assert_eq!(licences.len(), 18);
        assert!(labels("fake-sin").is_none());
    }

    #[test]
    fn licences_keep_to_the_rating_of_their_sin() {
        let (rules, _) = rules_and_human();
        let licence = rules.gear.iter().find(|g| g.id == "fake-license").unwrap();
        let mut sin = pick(&rules, "fake-sin");
        sin.rating = Some(4);
        sin.with = vec![new_part(licence, &sin), pick(&rules, "fake-license")];
        let ratings = |sin: &GearPick| [sin.rating, sin.with[0].rating, sin.with[1].rating];
        assert_eq!(ratings(&sin), [Some(4), Some(4), Some(1)]);
        set_rating(&rules, &mut sin, 3);
        assert_eq!(ratings(&sin), [Some(3), Some(3), Some(1)]);
    }

    #[test]
    fn removing_an_item_names_its_parts() {
        let (rules, mut c) = rules_and_human();
        let mut link = pick(&rules, "meta-link");
        link.with.push(pick(&rules, "sim-module"));
        c.gear = vec![link.clone(), link];
        let lost = |place| {
            let mut after = c.clone();
            remove(&mut after, place);
            losses(&rules, &c, &after)
        };
        assert_eq!(lost((0, None)), ["Sim module"]);
        assert!(lost((1, Some(0))).is_empty());
    }

    #[test]
    fn included_items_are_free_and_go_unasked() {
        let (rules, mut c) = rules_and_human();
        let hot_sim = |g: &&Gear| g.includes == ["hot-sim-module"];
        let with_hot_sim = rules.gear.iter().filter(hot_sim).map(|g| g.category);
        let (decks, consoles): (Vec<_>, Vec<_>) =
            with_hot_sim.partition(|c| *c == GearCategory::Cyberdecks);
        assert_eq!((decks.len(), consoles.len()), (9, 11));
        let deck = pick(&rules, "erika-mcd-1");
        assert_eq!(deck.gear(&rules).unwrap().includes, ["hot-sim-module"]);
        assert_eq!(
            (deck.cost(&rules), deck.availability(&rules).number),
            (49_500, 3)
        );
        assert!(!deck.gear(&rules).unwrap().features.is_empty());
        c.gear = vec![deck];
        let mut after = c.clone();
        remove(&mut after, (0, None));
        assert!(losses(&rules, &c, &after).is_empty());

        let mut link = pick(&rules, "meta-link");
        link.with.push(pick(&rules, "sim-module"));
        let hot = pick(&rules, "hot-sim-module");
        let includes = &hot.gear(&rules).unwrap().includes;
        fit_part(&mut link, hot.clone(), includes);
        assert_eq!(link.with, [hot]);
        assert_eq!(link.cost(&rules), 350);
    }

    #[test]
    fn point_buy_pays_the_gear_with_karma() {
        let (rules, mut c) = rules_and_human();
        set_method(&rules, &mut c, CreationMethod::Priority);
        c.gear = vec![pick(&rules, "erika-mcd-1")];
        set_method(&rules, &mut c, CreationMethod::PointBuy);
        assert_eq!((c.gear_karma, c.nuyen(&rules)), (25, 50_000));
    }
}
