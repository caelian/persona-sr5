use super::*;

const CATEGORIES: [(GearCategory, &str); 20] = [
    (GearCategory::Clothing, "Clothing"),
    (GearCategory::Armor, "Armor"),
    (GearCategory::HelmetsAndShields, "Helmets and shields"),
    (GearCategory::ProtectiveGear, "Protective gear"),
    (GearCategory::Commlinks, "Commlinks"),
    (GearCategory::Cyberdecks, "Cyberdecks"),
    (GearCategory::RiggerConsoles, "Rigger consoles"),
    (GearCategory::Accessories, "Accessories"),
    (GearCategory::RfidTags, "RFID tags"),
    (GearCategory::Communications, "Communications"),
    (GearCategory::Optics, "Optics"),
    (GearCategory::Audio, "Audio"),
    (GearCategory::Sensors, "Sensors"),
    (GearCategory::Programs, "Programs"),
    (GearCategory::Software, "Software"),
    (GearCategory::Identification, "Identification"),
    (GearCategory::Tools, "Tools"),
    (GearCategory::Headware, "Headware"),
    (GearCategory::Eyeware, "Eyeware"),
    (GearCategory::Earware, "Earware"),
];

/// A view of the Gear tab with a list and an Add button of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) enum GearArea {
    #[default]
    Electronics,
    Software,
    Armor,
    Augmentations,
    General,
}

impl GearArea {
    const ALL: [GearArea; 5] = [
        GearArea::Electronics,
        GearArea::Software,
        GearArea::Armor,
        GearArea::Augmentations,
        GearArea::General,
    ];

    fn of(category: GearCategory) -> Self {
        match category {
            GearCategory::Clothing
            | GearCategory::Armor
            | GearCategory::HelmetsAndShields
            | GearCategory::ProtectiveGear => GearArea::Armor,
            GearCategory::Commlinks
            | GearCategory::Cyberdecks
            | GearCategory::RiggerConsoles
            | GearCategory::Accessories
            | GearCategory::RfidTags
            | GearCategory::Communications
            | GearCategory::Optics
            | GearCategory::Audio
            | GearCategory::Sensors => GearArea::Electronics,
            GearCategory::Programs | GearCategory::Software => GearArea::Software,
            GearCategory::Headware | GearCategory::Eyeware | GearCategory::Earware => {
                GearArea::Augmentations
            }
            GearCategory::Identification | GearCategory::Tools => GearArea::General,
        }
    }

    /// Where the pick is listed. Unknown items are too, so they can be removed.
    fn lists(rules: &Rules, pick: &GearPick) -> Self {
        let gear = pick.gear(rules);
        gear.map_or(GearArea::General, |g| GearArea::of(g.category))
    }
}

/// The area of the item a problem names, e.g. "gear `helmet`: ...", or of the Essence.
pub(super) fn gear_named_in(rules: &Rules, problem: &str) -> Option<GearArea> {
    if problem.starts_with("Essence") {
        return Some(GearArea::Augmentations);
    }
    let (_, named) = problem.split_once("gear `")?;
    let (id, _) = named.split_once('`')?;
    let gear = rules.gear.iter().find(|g| g.id == id);
    Some(gear.map_or(GearArea::General, |g| GearArea::of(g.category)))
}

/// A pick's place in the list, then for a part its place in that pick, and so on.
type Place = Vec<usize>;

const WORN: f32 = 36.0;
const PRICE: f32 = 80.0;

/// The nuyen left and what was bought in `area`, by category.
pub(super) fn gear(
    rules: &Rules,
    character: &Character,
    area: GearArea,
    cx: &mut Context<Persona>,
) -> Div {
    let (spent, budget) = (character.nuyen_spent(rules), character.nuyen(rules));
    let left = i64::from(budget) - i64::from(spent);
    let sign = if left < 0 { "-" } else { "" };
    let number = format!("{sign}{}", nuyen(left.unsigned_abs() as u32));
    let about = format!("left of {}", nuyen(budget));
    let gauge = gauge("Nuyen", number, about, spent.into(), budget.into(), cx);
    let essence = (area == GearArea::Augmentations).then(|| essence_gauge(rules, character, cx));
    let cost_in = |area| {
        let listed = character.gear.iter();
        let listed = listed.filter(|p| GearArea::lists(rules, p) == area);
        listed.fold(0, |cost: u32, p| cost.saturating_add(p.cost(rules)))
    };
    let areas = GearArea::ALL.map(|area| {
        let item = TabItem::new().label(format!("{area:?}"));
        match cost_in(area) {
            0 => item,
            // Closer to its name than the tab's own padding, which ends before it.
            cost => item.suffix(note(nuyen(cost), cx).ml(px(-6.0)).mr_3()),
        }
    });
    let current = GearArea::ALL.iter().position(|a| *a == area).unwrap_or(0);
    let switch = view_switch("gear-area", areas, current, cx, |this, i| {
        this.gear_area = GearArea::ALL[i]
    });
    let offers = offers(rules, character, area, left);
    // An id for each area, as the open list keeps its search and group.
    let (id, add) = match area {
        GearArea::Electronics => ("gear-add-electronics", "Add electronics"),
        GearArea::Software => ("gear-add-software", "Add software"),
        GearArea::Armor => ("gear-add-armor", "Add armor"),
        GearArea::Augmentations => ("gear-add-augmentations", "Add augmentation"),
        GearArea::General => ("gear-add-general", "Add gear"),
    };
    let add = picker(id, add, offers, cx);
    let about = match area {
        GearArea::Armor => worn_note(rules, character),
        _ => String::new(),
    };
    let head = list_head(format!("{area:?}"), about, add.into_iter().collect(), cx);
    let mut list = div().v_flex().child(head);
    let titles = CATEGORIES.map(|(category, title)| (Some(category), title));
    let mut empty = true;
    for (category, title) in [(None, "Unknown")].into_iter().chain(titles) {
        let of = |pick: &GearPick| pick.gear(rules).map(|g| g.category) == category;
        let here = |pick: &GearPick| of(pick) && GearArea::lists(rules, pick) == area;
        let picks: Vec<_> = (0..character.gear.len())
            .filter(|&i| here(&character.gear[i]))
            .collect();
        if picks.is_empty() {
            continue;
        }
        let mut head = head_row(cx).mt_2().gap_2().child(title);
        // Titled once, above the first of the lists.
        if empty && has_worn(rules, character, area) {
            let worn = cell(WORN).flex_none().text_center().child("Worn");
            let rest = [PRICE, REMOVE].map(|width| cell(width).flex_none());
            head = head.child(div().flex_1()).child(worn).children(rest);
        }
        empty = false;
        list = list.child(head);
        for i in picks {
            list = list.children(rows(rules, character, vec![i], cx));
        }
    }
    if empty {
        list = list.child(muted("Nothing bought", cx).py_2());
    }
    div()
        .v_flex()
        .gap_6()
        .w(px(820.0))
        .text_sm()
        .child(
            div()
                .h_flex()
                .gap_8()
                .child(gauge.w(px(300.0)))
                .children(essence.map(|gauge| gauge.w(px(300.0)))),
        )
        .child(div().h_flex().child(switch))
        .child(list)
}

/// The Essence left and what its loss takes from Magic or Resonance.
fn essence_gauge(rules: &Rules, character: &Character, cx: &App) -> Div {
    let essence = character.essence(rules);
    let mut about = format!("left of {ESSENCE_MAX}");
    let loss = character.essence_loss(rules);
    if let Some(attribute) = character.type_attribute(rules).filter(|_| loss > 0) {
        about += &format!(" · {attribute:?} -{loss}");
    }
    let hundredths = |e: Essence| (e.as_f64() * 100.0).round() as i64;
    let budget = hundredths(ESSENCE_MAX);
    // At 0 the character is dead, so that is over the budget already.
    let dead = i64::from(essence <= Essence::default());
    let spent = budget - hundredths(essence) + dead;
    gauge("Essence", essence.to_string(), about, spent, budget, cx)
}

/// Whether the area has something to put on, and so a column for it.
fn has_worn(rules: &Rules, character: &Character, area: GearArea) -> bool {
    let picks = character.gear.iter();
    let mut here = picks.filter(|p| GearArea::lists(rules, p) == area);
    here.any(|p| p.gear(rules).is_some_and(Gear::wearable))
}

/// "Armor 19 worn: 15 + 4 of 9, Strength 4", and the penalty for more than that.
fn worn_note(rules: &Rules, character: &Character) -> String {
    let worn = character.worn_armor(rules);
    if (worn.rating, worn.accessories) == (0, 0) {
        return String::new();
    }
    let total = u32::from(worn.rating) + u32::from(worn.bonus);
    let mut text = format!("Armor {total} worn");
    if worn.accessories > 0 {
        text += &format!(": {} + {}", worn.rating, worn.bonus);
    }
    if worn.accessories > worn.bonus {
        let strength = character.attribute(rules, Attribute::Strength);
        text += &format!(" of {}, Strength {strength}", worn.accessories);
    }
    if worn.penalty > 0 {
        text += &format!(" · Agility and Reaction -{}", worn.penalty);
    }
    text
}

/// The item's row, what is built in, and the same for its parts, each indented more.
fn rows(rules: &Rules, character: &Character, place: Place, cx: &mut Context<Persona>) -> Vec<Div> {
    let Some(pick) = pick_at(&character.gear, &place) else {
        return Vec::new();
    };
    let indent = |depth: usize| px(24.0 * depth as f32);
    let depth = place.len();
    let mut rows = vec![row(rules, character, pick, &place, cx).pl(indent(depth - 1))];
    let below = effects_row(rules, pick, cx)
        .into_iter()
        .chain(included_rows(rules, pick, cx));
    rows.extend(below.map(|r| r.pl(indent(depth))));
    for part in 0..pick.with.len() {
        rows.extend(self::rows(rules, character, inside(&place, part), cx));
    }
    rows
}

fn inside(place: &Place, part: usize) -> Place {
    place.iter().copied().chain([part]).collect()
}

/// The ticks of the item's Capacity, one each, those its parts use filled.
fn capacity_gauge(used: u32, capacity: u32, cx: &App) -> Div {
    let theme = cx.theme();
    let (on, off) = (theme.primary, theme.border);
    let ticks = (0..capacity).map(|i| {
        let color = if i < used { on } else { off };
        div().w(px(3.0)).h(px(10.0)).bg(color)
    });
    let mut number = note(format!("{used}/{capacity}"), cx);
    if used > capacity {
        number = number.text_color(theme.danger);
    }
    div()
        .h_flex()
        .flex_none()
        .gap_2()
        .child(div().h_flex().gap(px(2.0)).children(ticks))
        .child(number)
}

/// Name, what limits it, its choices, price and Remove.
fn row(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    place: &Place,
    cx: &mut Context<Persona>,
) -> Div {
    let host = pick_at(&character.gear, &place[..place.len() - 1]);
    // Parts have the grade of what they are in.
    let pick = &pick.in_grade(character.gear[place[0]].grade);
    let id = format!("gear-{place:?}");
    let at = || place.clone();
    let gear = pick.gear(rules);
    let excess = character.gear_excess(rules, pick);
    let bad = excess.is_some();
    let about = excess.unwrap_or_else(|| about(rules, character, pick, host.is_some()));
    let mut about = note(about, cx);
    if bad {
        about = about.text_color(cx.theme().danger);
    }
    let capacity = gear.and_then(|g| g.capacity_at(pick.rating));
    let capacity = capacity.map(|c| capacity_gauge(pick.capacity_used(rules), c, cx));
    let sensor = gear.is_some_and(Gear::is_sensor);
    let used_by = if sensor {
        "Functions"
    } else {
        "Capacity used by parts"
    };
    let gauge = capacity.map(|gauge| with_tooltip(format!("{id}-capacity"), used_by, gauge));
    let mut row = ruled_row(cx)
        .gap_2()
        .child(div().min_w_0().child(gear_label(rules, pick)))
        .child(about)
        .children(gauge)
        .child(div().flex_1());
    if let Some(detail) = &pick.detail {
        let place = at();
        let set = move |c: &mut Character, text| edit_at(c, &place, |p| p.detail = Some(text));
        let button = format!("{id}-detail");
        row = row.child(match suggestions(rules, &pick.id, set.clone()) {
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
        row = row.children(add_part(rules, gear, pick, host, at(), cx));
        if gear.is_implant() && host.is_none() {
            row = row.child(grade_menu(rules, character, pick, at(), cx));
        }
        if let Some([min, max]) = gear.ratings.filter(|_| !gear.host_rated) {
            let place = at();
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, &place, |p| set_rating(rules, p, n));
            };
            // No higher than fits, but never below what it has.
            let fitting = |&n: &u8| {
                let more = gear
                    .slots_at(Some(n))
                    .saturating_sub(gear.slots_at(pick.rating));
                let taken = host.and_then(|h| h.gear(rules));
                let taken = taken.is_none_or(|h| h.takes_rating(gear, Some(n)));
                let room = host.and_then(|h| room(rules, h));
                taken && room.is_none_or(|room| more <= room)
            };
            let max = (min..=max).rev().find(fitting).unwrap_or(max);
            let rating = pick.rating.unwrap_or(0);
            // The books sell such devices by their Capacity.
            let by_capacity = matches!(
                gear.capacity,
                Some(persona_sr5_core::rules::Formula::PerRating { per_rating: 1, .. })
            );
            let title = if by_capacity { "Capacity" } else { "Rating" };
            row = row.child(note(title.into(), cx));
            let steps = stepper(format!("{id}-rating"), rating, min..=max, cx, set);
            row = row.child(steps);
        }
    }
    // Several of what is worn are rare, and its row is full.
    let one_worn = pick.quantity == 1 && gear.is_some_and(Gear::wearable);
    // Most implants are of no use twice; the others can be added again.
    let one_implant = pick.quantity == 1 && gear.is_some_and(Gear::is_implant);
    if host.is_none() && !one_worn && !one_implant {
        let place = at();
        let set = move |_: &Rules, c: &mut Character, n| edit_at(c, &place, |p| p.quantity = n);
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
    // A column of its own, so that it stays in place beside a Rating or without one.
    let area = GearArea::lists(rules, &character.gear[place[0]]);
    if has_worn(rules, character, area) {
        let worn = gear.filter(|g| g.wearable()).map(|_| {
            let place = at();
            let on = checkbox(format!("{id}-worn"), !pick.stowed, cx, move |_, c, on| {
                edit_at(c, &place, |p| p.stowed = !on)
            });
            with_tooltip(format!("{id}-worn-about"), "Worn", on)
        });
        let worn = cell(WORN)
            .flex_none()
            .h_flex()
            .justify_center()
            .children(worn);
        row = row.child(worn);
    }
    // The parts have prices of their own.
    let alone = GearPick {
        with: Vec::new(),
        ..pick.clone()
    };
    let price = nuyen(alone.cost(rules));
    let mut paid = cell(PRICE).flex_none().h_flex().justify_end();
    paid = if let Some((gear, max)) = gear.and_then(|g| Some((g, g.max_cost?))) {
        let place = at();
        let range = [gear.cost_at(pick.rating), max].map(nuyen).join(" to ");
        let title = format!("{}: price for one, {range}", gear_label(rules, pick));
        let button = Button::new(SharedString::from(format!("{id}-price")));
        let button = button.label(price).small().compact();
        paid.child(button.on_click(cx.listener(move |_, _, window, cx| {
            let place = place.clone();
            ask_nuyen(title.clone(), window, cx, move |r, c, price| {
                set_price(r, c, &place, price)
            })
        })))
    } else {
        paid.child(price)
    };
    let place = at();
    let remove = rules_action(move |_, c| remove(c, &place));
    let remove = remove_button(format!("{id}-remove"), cx, move |this, window, cx| {
        remove(this, window, cx)
    });
    row.child(paid)
        .child(cell(REMOVE).flex_none().child(remove))
}

/// The implant's grade; the menu says what each makes of the price and the rest.
fn grade_menu(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    place: Place,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let options = Grade::ALL.map(|grade| {
        let graded = pick.in_grade(grade);
        let about = about(rules, character, &graded, false);
        let price = nuyen(graded.cost(rules));
        (format!("{grade:?}: {about} · {price}"), grade)
    });
    let id = format!("gear-{place:?}-grade");
    let label = format!("{:?}", pick.grade);
    select(id, label, options.to_vec(), cx, move |_, c, grade| {
        edit_at(c, &place, |p| p.grade = grade)
    })
}

/// The Capacity left in the item; `None` when its parts need none.
fn room(rules: &Rules, host: &GearPick) -> Option<u32> {
    let capacity = host.gear(rules)?.capacity_at(host.rating)?;
    Some(capacity.saturating_sub(host.capacity_used(rules)))
}

/// Sets the price for one, within what the item can cost.
fn set_price(rules: &Rules, c: &mut Character, place: &Place, price: u32) {
    edit_at(c, place, |p| {
        if let Some(gear) = p.gear(rules)
            && let Some(max) = gear.max_cost
        {
            let min = gear.cost_at(p.rating);
            let price = price.clamp(min, max);
            p.price = Some(price).filter(|n| *n != min);
        }
    });
}

/// "+2 limit Noticing by sight · +2 dice Noticing by sight, WiFi on": what the item does at
/// its Rating; `None` when it changes no test.
fn effects_row(rules: &Rules, pick: &GearPick, cx: &App) -> Option<Div> {
    let parts = &BTreeMap::new();
    let effects = pick.gear(rules)?.effects.iter();
    let texts = effects.filter_map(|effect| {
        let (kind, pool, by, when) = match effect {
            Effect::Dice { pool, by, when } => (BonusKind::Dice, pool.as_ref(), by, when),
            Effect::Limit { pool, by, when } => (BonusKind::Limit, Some(pool), by, when),
            Effect::Threshold { pool, by, when } => (BonusKind::Threshold, Some(pool), by, when),
            _ => return None,
        };
        // Without a condition it is for a skill.
        let to = match (when, pool) {
            (Some(condition), _) => display_name(rules, "conditions", condition),
            (None, Some(PoolTarget::Skill(SkillRef::Id(id)))) => display_name(rules, "skills", id),
            _ => return None,
        };
        Some(format!("{} {to}", by_text(kind, by.at(pick.rating, parts))))
    });
    let text = texts.collect::<Vec<_>>().join(" · ");
    (!text.is_empty()).then(|| note_row(text, cx))
}

/// A muted line about the item above it.
fn note_row(text: String, cx: &App) -> Div {
    let text = note(text, cx);
    ruled_row(cx).py_2().child(text.flex_1().min_w_0())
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
    let line = (!features.is_empty()).then(|| note_row(format!("Built in: {features}"), cx));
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

/// "Armor 12 · Device 3 · Avail 6R", as far as the item has them. A part costs no Essence.
fn about(rules: &Rules, character: &Character, pick: &GearPick, part: bool) -> String {
    let mut parts = Vec::new();
    if let Some(gear) = pick.gear(rules) {
        if gear.essence.is_some() && !part {
            let essence = character.essence_cost(rules, pick);
            parts.push(format!("Essence {essence}"));
        }
        if let Some(armor) = gear.armor.filter(|n| *n > 0) {
            parts.push(format!("Armor {armor}"));
        }
        if let Some(bonus) = gear.armor_bonus {
            parts.push(format!("Armor +{bonus}"));
        }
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
        // Added to its host's.
        let plus = pick.gear(rules).is_some_and(|g| g.adds_avail);
        let plus = if plus { "+" } else { "" };
        parts.push(format!("Avail {plus}{}{letter}", avail.number));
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
        price: None,
        grade: Grade::Standard,
        stowed: false,
        with: Vec::new(),
    }
}

/// Whether the part has its host's Rating, or is worth it: a weak licence gives a good
/// fake SIN away.
fn shares_rating(part: &Gear) -> bool {
    part.host_rated || part.ratings.is_some() && matches!(part.fits, Some(Fits::Item(_)))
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

/// "from 2,500¥" where the price goes by rating or is up to the buyer.
fn lowest_price(rules: &Rules, gear: &Gear, grade: Grade) -> String {
    let open = gear.ratings.is_some() || gear.max_cost.is_some();
    let from = if open { "from " } else { "" };
    format!(
        "{from}{}",
        nuyen(new_pick(gear).in_grade(grade).cost(rules))
    )
}

/// What the area's picker lists: everything sold on its own by the allowed books.
fn offers(rules: &Rules, character: &Character, area: GearArea, left: i64) -> Vec<Offer> {
    let (limit, _) = character.gear_limits(rules);
    // With cybereyes, what modifies the eyes is a part of them.
    let replaced = |g: &Gear| {
        let mut gear = character.gear.iter().filter_map(|p| p.gear(rules));
        g.is_implant() && gear.any(|has| has.is_organ() && has.category == g.category)
    };
    let sold = |g: &&Gear| {
        let here = g.sold_alone() && GearArea::of(g.category) == area && !replaced(g);
        here && allowed(rules, character, "gear", &g.id)
    };
    rules
        .gear
        .iter()
        .filter(sold)
        .map(|gear| {
            let pick = new_pick(gear);
            let cost = pick.cost(rules);
            let price = lowest_price(rules, gear, Grade::Standard);
            let about = about(rules, character, &pick, false);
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

/// Menu of the parts that go into the item at `place`; `None` when none do.
fn add_part(
    rules: &Rules,
    host: &Gear,
    pick: &GearPick,
    outer: Option<&GearPick>,
    place: Place,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let id = format!("gear-{place:?}-part");
    let room = room(rules, pick);
    if host.around.is_some() && !pick.with.is_empty() {
        return None;
    }
    let built_in = |id: &String| {
        // An implanted commlink brings the sim module of the commlink in it.
        let mut picks = std::iter::once(pick).chain(outer).chain(&pick.with);
        picks.any(|p| p.gear(rules).is_some_and(|g| g.includes.contains(id)))
    };
    let parts: Vec<_> = rules
        .gear
        .iter()
        .filter(|g| g.goes_into(host) && !built_in(&g.id))
        // Only what names something, or has functions of its own, is of use twice.
        .filter(|g| {
            let again = g.choice.is_some() || g.is_sensor();
            again || pick.with.iter().all(|p| p.id != g.id)
        })
        .map(|gear| {
            let part = new_part(gear, pick);
            let cost = part.in_grade(pick.grade).cost(rules);
            let price = if shares_rating(gear) {
                nuyen(cost)
            } else {
                lowest_price(rules, gear, pick.grade)
            };
            let mut label = display_name(rules, "gear", &gear.id);
            if cost > 0 {
                label += &format!(" ({price})");
            }
            let slots = gear.slots_at(part.rating);
            if room.is_some_and(|room| slots > room) {
                return Node::Disabled(format!("{label}, needs {slots} Capacity"));
            }
            let missing = |id: &&String| pick.with.iter().all(|p| p.id != **id);
            if let Some(needs) = gear.needs.as_ref().filter(missing) {
                label += &format!(", needs {}", display_name(rules, "gear", needs));
                return Node::Disabled(label);
            }
            let includes = gear.includes.clone();
            let place = place.clone();
            let add =
                move |c: &mut Character, part| edit_at(c, &place, |p| fit_part(p, part, &includes));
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
    (!parts.is_empty()).then(|| tree_menu(id, "Add part".into(), parts, cx))
}

/// Adds the part in place of those it includes, which would be paid twice.
fn fit_part(host: &mut GearPick, part: GearPick, includes: &[String]) {
    host.with.retain(|p| !includes.contains(&p.id));
    host.with.push(part);
}

fn pick_at<'a>(gear: &'a [GearPick], place: &[usize]) -> Option<&'a GearPick> {
    let (&i, inner) = place.split_first()?;
    let pick = gear.get(i)?;
    if inner.is_empty() {
        Some(pick)
    } else {
        pick_at(&pick.with, inner)
    }
}

/// The list the place is in, and where in it.
fn list_at<'a>(
    gear: &'a mut Vec<GearPick>,
    place: &[usize],
) -> Option<(&'a mut Vec<GearPick>, usize)> {
    let (&i, inner) = place.split_first()?;
    if inner.is_empty() {
        (i < gear.len()).then_some((gear, i))
    } else {
        list_at(&mut gear.get_mut(i)?.with, inner)
    }
}

fn edit_at(c: &mut Character, place: &Place, change: impl FnOnce(&mut GearPick)) {
    if let Some((list, i)) = list_at(&mut c.gear, place) {
        change(&mut list[i]);
    }
}

fn remove(c: &mut Character, place: &Place) {
    if let Some((list, i)) = list_at(&mut c.gear, place) {
        list.remove(i);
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
        let offers = GearArea::ALL.map(|area| offers(&rules, &c, area, 2000));
        assert_eq!(offers.each_ref().map(Vec::len), [68, 31, 16, 31, 9]);
        let offers = offers.concat();
        let offer = |label: &str| offers.iter().find(|o| o.label == label).unwrap();
        let link = offer("Renraku Sensei");
        assert_eq!(link.note, "Device 3 · Avail 6 · 1,000¥");
        assert_eq!((link.affordable, link.avail), (Some(true), Some((6, 12))));
        let sin = offer("Fake SIN");
        assert_eq!(sin.note, "Avail 3F · from 2,500¥");
        assert_eq!(sin.affordable, Some(false));
        assert!(matches!(sin.pick, Pick::Ask(_)));
        assert!(matches!(offer("Tool kit").pick, Pick::Choose(_)));
        let jack = offer("Datajack");
        assert_eq!(jack.note, "Essence 0.1 · Avail 2 · 1,000¥");
        // Parts are bought on the item they go into.
        assert!(!offers.iter().any(|o| o.label == "Sim module"));
        assert!(offers.iter().all(|o| o.group.is_some()));
        // With cybereyes nothing more goes into the natural ones.
        c.gear = vec![pick(&rules, "cybereyes")];
        let offers = self::offers(&rules, &c, GearArea::Augmentations, 2000);
        let eyes = |o: &&Offer| o.group.as_deref() == Some("Eyeware");
        assert_eq!(offers.iter().filter(eyes).count(), 0);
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
    fn sensor_functions_keep_to_the_rating_of_their_sensor() {
        let (rules, _) = rules_and_human();
        let function = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
        let mut sensor = pick(&rules, "single-sensor");
        sensor.with = vec![new_part(function("function-camera"), &sensor)];
        assert_eq!(sensor.with[0].rating, Some(2));
        set_rating(&rules, &mut sensor, 4);
        assert_eq!(sensor.with[0].rating, Some(4));
        assert_eq!(
            new_part(function("function-ultrasound"), &sensor).rating,
            None
        );
    }

    #[test]
    fn removing_an_item_names_its_parts() {
        let (rules, mut c) = rules_and_human();
        let mut link = pick(&rules, "meta-link");
        link.with.push(pick(&rules, "sim-module"));
        c.gear = vec![link.clone(), link];
        let lost = |place| {
            let mut after = c.clone();
            remove(&mut after, &place);
            losses(&rules, &c, &after)
        };
        assert_eq!(lost(vec![0]), ["Sim module"]);
        assert!(lost(vec![1, 0]).is_empty());

        let mut helmet = pick(&rules, "full-helmet");
        helmet.with.push(pick(&rules, "trodes"));
        let mut suit = pick(&rules, "full-body-armor");
        suit.with = vec![pick(&rules, "insulation"), helmet];
        c.gear.push(suit);
        let lost = |place| {
            let mut after = c.clone();
            remove(&mut after, &place);
            losses(&rules, &c, &after)
        };
        assert_eq!(lost(vec![2]), ["Insulation", "Full helmet", "Trodes"]);
        assert_eq!(lost(vec![2, 1]), ["Trodes"]);
        assert!(lost(vec![2, 1, 0]).is_empty());
    }

    #[test]
    fn prices_stay_within_what_the_item_costs() {
        let (rules, mut c) = rules_and_human();
        c.gear = vec![pick(&rules, "clothing")];
        for (typed, price) in [(1500, Some(1500)), (999_999, Some(100_000)), (5, None)] {
            set_price(&rules, &mut c, &vec![0], typed);
            assert_eq!(c.gear[0].price, price, "{typed}");
        }
    }

    #[test]
    fn problems_open_the_area_of_their_item() {
        let (rules, _) = rules_and_human();
        let area = |text| gear_named_in(&rules, text);
        assert_eq!(area("gear `helmet`: is not worn"), Some(GearArea::Armor));
        assert_eq!(area("unknown gear `x`"), Some(GearArea::General));
        assert_eq!(area("gear: 5 nuyen spent, 0 available"), None);
        let essence = area("Essence: 0 left, must stay above 0");
        assert_eq!(essence, Some(GearArea::Augmentations));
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
        remove(&mut after, &vec![0]);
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
