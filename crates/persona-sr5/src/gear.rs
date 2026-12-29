use super::*;

use super::drugs::{drug_lines, habit_text, phase_title, phases};
use super::magic::{all_power_choices, lowest_power, names_menu, power_names};
use persona_sr5_core::character::WeaponModification;
use persona_sr5_core::edit::gear::*;
use persona_sr5_core::names::counted as count_of;
use persona_sr5_core::rules::Mount;

/// A view of the Gear tab with a list and an Add button of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) enum GearArea {
    #[default]
    Electronics,
    Software,
    Weapons,
    Armor,
    Implants,
    Magical,
    Vehicles,
    General,
}

impl GearArea {
    const ALL: [GearArea; 8] = [
        GearArea::Electronics,
        GearArea::Software,
        GearArea::Weapons,
        GearArea::Armor,
        GearArea::Implants,
        GearArea::Magical,
        GearArea::Vehicles,
        GearArea::General,
    ];

    pub(super) fn of(category: GearCategory) -> Self {
        match category {
            GearCategory::Blades
            | GearCategory::Clubs
            | GearCategory::OtherMelee
            | GearCategory::Bows
            | GearCategory::Crossbows
            | GearCategory::ThrowingWeapons
            | GearCategory::Tasers
            | GearCategory::HoldOuts
            | GearCategory::LightPistols
            | GearCategory::HeavyPistols
            | GearCategory::MachinePistols
            | GearCategory::SubmachineGuns
            | GearCategory::AssaultRifles
            | GearCategory::SniperRifles
            | GearCategory::Shotguns
            | GearCategory::SpecialWeapons
            | GearCategory::MachineGuns
            | GearCategory::CannonsAndLaunchers
            | GearCategory::WeaponAccessories
            | GearCategory::Ammunition
            | GearCategory::Grenades
            | GearCategory::RocketsAndMissiles
            | GearCategory::Explosives => GearArea::Weapons,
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
            GearCategory::Programs
            | GearCategory::Software
            | GearCategory::Skillsofts
            | GearCategory::Autosofts => GearArea::Software,
            GearCategory::Headware
            | GearCategory::Eyeware
            | GearCategory::Earware
            | GearCategory::Bodyware
            | GearCategory::Cyberlimbs
            | GearCategory::ImplantWeapons
            | GearCategory::Bioware
            | GearCategory::CulturedBioware => GearArea::Implants,
            GearCategory::Foci | GearCategory::MagicalGoods => GearArea::Magical,
            GearCategory::Motorcycles
            | GearCategory::Cars
            | GearCategory::TrucksAndVans
            | GearCategory::Boats
            | GearCategory::Submarines
            | GearCategory::FixedWingAircraft
            | GearCategory::Rotorcraft
            | GearCategory::VectoredThrustAircraft
            | GearCategory::Microdrones
            | GearCategory::Minidrones
            | GearCategory::SmallDrones
            | GearCategory::MediumDrones
            | GearCategory::LargeDrones
            | GearCategory::VehicleModifications => GearArea::Vehicles,
            GearCategory::Identification
            | GearCategory::Tools
            | GearCategory::SecurityDevices
            | GearCategory::BurglaryTools
            | GearCategory::IndustrialChemicals
            | GearCategory::SurvivalGear
            | GearCategory::Medical
            | GearCategory::Toxins
            | GearCategory::Drugs
            | GearCategory::Btls => GearArea::General,
        }
    }

    fn name(self) -> &'static str {
        match self {
            GearArea::Electronics => tr!("Electronics"),
            GearArea::Software => tr!("Software"),
            GearArea::Weapons => tr!("Weapons"),
            GearArea::Armor => tr!("Armor"),
            GearArea::Implants => tr!("Implants"),
            GearArea::Magical => tr!("Magical"),
            GearArea::Vehicles => tr!("Vehicles"),
            GearArea::General => tr!("General"),
        }
    }

    /// What the switch of its items says.
    fn switch_title(self) -> &'static str {
        match self {
            GearArea::Armor => tr!("Worn"),
            _ => tr!("In use"),
        }
    }

    /// Where the pick is listed. Unknown items are too, so they can be removed.
    fn lists(rules: &Rules, pick: &GearPick) -> Self {
        let gear = pick.gear(rules);
        gear.map_or(GearArea::General, |g| GearArea::of(g.category))
    }
}

/// The area to open for a problem, if it is about one.
pub(super) fn gear_area_of(rules: &Rules, problem: &Area) -> Option<GearArea> {
    match problem {
        Area::Essence => Some(GearArea::Implants),
        Area::Foci => Some(GearArea::Magical),
        Area::Item(id) => {
            let gear = rules.gear.iter().find(|g| g.id == *id);
            Some(gear.map_or(GearArea::General, |g| GearArea::of(g.category)))
        }
        _ => None,
    }
}

/// What a cyberlimb has values of its own for.
pub(super) const LIMB_ATTRIBUTES: [Attribute; 2] = [Attribute::Strength, Attribute::Agility];

/// Beside a Rating the books call Capacity or Force.
const RATING_NOTE: f32 = 52.0;
const WORN: f32 = 54.0;
const PRICE: f32 = 80.0;

/// The nuyen left and what was bought in `area`, by category.
pub(super) fn gear(
    rules: &Rules,
    character: &Character,
    area: GearArea,
    cx: &mut Context<Persona>,
) -> Div {
    let left = nuyen_left(rules, character);
    let weapon_foci = character.gear.iter().any(|p| {
        let mut parts = p.with.iter().filter_map(|part| part.gear(rules));
        parts.any(Gear::is_focus)
    });
    let second = match area {
        GearArea::Implants => Some(essence_gauge(rules, character, cx)),
        GearArea::Software => skillsoft_gauge(rules, character, cx),
        GearArea::Magical => foci_gauge(rules, character, cx),
        GearArea::Weapons if weapon_foci => foci_gauge(rules, character, cx),
        _ => None,
    };
    let cost_in = |area| {
        let listed = character.gear.iter();
        let listed = listed.filter(|p| GearArea::lists(rules, p) == area);
        listed.fold(0, |cost: u32, p| {
            cost.saturating_add(character.cost_of(rules, p, None))
        })
    };
    let costs = GearArea::ALL.map(|area| (area.name().to_owned(), cost_in(area)));
    let lifestyle = (
        tr!("Lifestyle").to_owned(),
        character.lifestyle_nuyen(rules),
    );
    let costs = costs.into_iter().chain([lifestyle]);
    let costs = costs.chain(upkeep(rules, character));
    let costs = costs.filter(|(_, cost)| *cost > 0);
    let costs = costs.map(|(area, cost)| line(area, nuyen(cost), false, cx));
    let costs: Vec<_> = costs.collect();
    let costs = (!costs.is_empty()).then(|| {
        let title = heading(costs_title(character), cx);
        div().v_flex().flex_1().child(title).children(costs)
    });
    let areas = GearArea::ALL.map(|area| TabItem::new().label(area.name()));
    let current = GearArea::ALL.iter().position(|a| *a == area).unwrap_or(0);
    let switch = view_switch("gear-area", areas, current, cx, |this, i| {
        this.gear_area = GearArea::ALL[i]
    });
    // The usual size is too wide for the narrowest window.
    let switch = switch.small();
    let offers = offers(rules, character, area, left);
    // An id for each area, as the open list keeps its search and group.
    let (id, add) = match area {
        GearArea::Electronics => ("gear-add-electronics", tr!("Add electronics")),
        GearArea::Software => ("gear-add-software", tr!("Add software")),
        GearArea::Weapons => ("gear-add-weapons", tr!("Add weapon")),
        GearArea::Armor => ("gear-add-armor", tr!("Add armor")),
        GearArea::Implants => ("gear-add-implants", tr!("Add implant")),
        GearArea::Magical => ("gear-add-magical", tr!("Add magical gear")),
        GearArea::Vehicles => ("gear-add-vehicles", tr!("Add vehicle or drone")),
        GearArea::General => ("gear-add-general", tr!("Add gear")),
    };
    let add = picker(id, add, offers, cx);
    let about = match area {
        GearArea::Armor => worn_note(rules, character),
        GearArea::Magical => foci_note(rules, character),
        GearArea::Weapons => {
            let foci = weapon_foci.then(|| foci_note(rules, character));
            let mut notes: Vec<_> = foci.into_iter().collect();
            notes.push(hiding_note(rules, character));
            notes.retain(|n| !n.is_empty());
            notes.join(" · ")
        }
        _ => String::new(),
    };
    let head = list_head(area.name(), about, add.into_iter().collect(), cx);
    let mut list = div().v_flex().child(head);
    let titles = GearCategory::ALL.map(|c| (Some(c), c.title()));
    let columns = Columns::of(rules, character, area);
    let mut empty = true;
    for (category, title) in [(None, tr!("Unknown"))].into_iter().chain(titles) {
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
        if empty {
            let blank = |width| cell(width).flex_none();
            head = head.child(div().flex_1());
            if columns.rating {
                head = head
                    .child(blank(RATING_NOTE))
                    .child(blank(STEPPER).child(tr!("Rating")));
            }
            if columns.quantity {
                head = head.child(blank(STEPPER).child(tr!("Quantity")));
            }
            if columns.worn {
                head = head.child(blank(WORN).text_center().child(area.switch_title()));
            }
            if columns.wifi {
                head = head.child(blank(WORN).text_center().child(tr!("WiFi")));
            }
            head = head.children([PRICE, REMOVE].map(blank));
        }
        empty = false;
        list = list.child(head);
        for i in picks {
            list = list.children(rows(rules, character, columns, vec![i], cx));
        }
    }
    if empty {
        list = list.child(muted(tr!("Nothing bought"), cx).py_2());
    }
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
                        .children(gear_karma(rules, character, cx))
                        .children(second),
                )
                .children(costs),
        )
        .child(div().h_flex().child(switch))
        .child(list)
}

/// In play what goods cost by the list is not what was spent.
pub(super) fn costs_title(character: &Character) -> &'static str {
    match character.career {
        Some(_) => tr!("List price"),
        None => tr!("Spent"),
    }
}

/// What is left of the nuyen, for gear and lifestyles alike.
pub(super) fn nuyen_gauge(rules: &Rules, character: &Character, cx: &App) -> Div {
    let (spent, budget) = (character.nuyen_spent(rules), character.nuyen(rules));
    let left = nuyen_left(rules, character);
    let (number, about) = left_of(left, nuyen(budget), |n| nuyen(n as u32));
    gauge(tr!("Nuyen"), number, about, spent.into(), budget.into(), cx)
}

/// The Karma turned into nuyen, which only creation does.
pub(super) fn gear_karma(
    rules: &Rules,
    character: &Character,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    if character.career.is_some() {
        return None;
    }
    let max = character.gear_karma_max(rules);
    let set = |rules: &Rules, c: &mut Character, karma: u8| {
        c.gear_karma = karma.min(c.gear_karma_max(rules));
    };
    let steps = stepper("gear-karma".into(), character.gear_karma, 0..=max, cx, set);
    Some(field(tr!("Karma to nuyen"), steps, cx))
}

pub(super) fn nuyen_left(rules: &Rules, character: &Character) -> i64 {
    i64::from(character.nuyen(rules)) - i64::from(character.nuyen_spent(rules))
}

pub(super) fn signed_nuyen(amount: i64) -> String {
    let sign = if amount < 0 { "-" } else { "" };
    format!("{sign}{}", nuyen(amount.unsigned_abs() as u32))
}

/// The Essence left and what its loss takes from Magic or Resonance.
fn essence_gauge(rules: &Rules, character: &Character, cx: &App) -> Div {
    let essence = character.essence(rules);
    let mut about = tr!("left of {budget}", budget = ESSENCE_MAX);
    let loss = character.essence_loss(rules);
    if let Some(attribute) = character.type_attribute(rules).filter(|_| loss > 0) {
        about += &format!(" · {} -{loss}", attribute_name(attribute));
    }
    let hole = character.essence_hole(rules);
    if hole > Essence::default() {
        about += &tr!(" · hole {hole}", hole);
    }
    let hundredths = |e: Essence| (e.as_f64() * 100.0).round() as i64;
    let budget = hundredths(ESSENCE_MAX);
    // At 0 the character is dead, so that is over the budget already.
    let dead = i64::from(essence <= Essence::default());
    let spent = budget - hundredths(essence) + dead;
    gauge(
        tr!("Essence"),
        essence.to_string(),
        about,
        spent,
        budget,
        cx,
    )
}

/// The Ratings the skilljack in use can still run.
fn skillsoft_gauge(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let (used, max) = character.skillsoft_load(rules)?;
    let [used, max] = [used, max].map(i64::from);
    let (number, about) = left_of(max - used, max.to_string(), |n| n.to_string());
    Some(gauge(tr!("Skilljack"), number, about, used, max, cx))
}

/// The Force of foci that can still be bonded; `None` for characters who can't.
fn foci_gauge(rules: &Rules, character: &Character, cx: &App) -> Option<Div> {
    let foci = character.foci(rules);
    if foci.magic == 0 {
        return None;
    }
    let [force, max] = [foci.force, foci.force_max].map(i64::from);
    let (number, about) = left_of(max - force, tr!("{max} Force", max), |n| n.to_string());
    let about = tr!(
        "{about} · {count} of {magic} foci bonded",
        about,
        count = foci.count,
        magic = foci.magic
    );
    Some(gauge(tr!("Foci"), number, about, force, max, cx))
}

/// The risk of more active Force than Magic.
fn foci_note(rules: &Rules, character: &Character) -> String {
    let foci = character.foci(rules);
    let (force, safe) = (foci.active_force, foci.safe_force);
    if !character.risks_focus_addiction(rules) {
        return String::new();
    }
    let magic = match safe - foci.magic {
        0 => tr!("Magic {safe}", safe),
        more => tr!("Magic {magic} + {more}", magic = foci.magic, more),
    };
    let habit = rules.addictions.iter().find(|a| a.foci);
    let habit = habit.and_then(|a| habit_text(&character.habit(rules, &a.id)));
    let habit = habit.map_or(String::new(), |text| format!(" ({text})"));
    tr!(
        "Force {force} in use, above {magic}: risk of focus addiction{habit}",
        force,
        magic,
        habit
    )
}

/// "Concealability -1 for up to 3 hidden items"
fn hiding_note(rules: &Rules, character: &Character) -> String {
    let hiding = character.hiding(rules);
    hiding.map_or(String::new(), |(by, items)| {
        let items = count_of(items.into(), tr!("hidden item"), tr!("hidden items"));
        tr!(
            "Concealability {by} for up to {items}",
            by = format!("{by:+}"),
            items
        )
    })
}

/// The columns an area shows: those something in it has a control for.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Columns {
    rating: bool,
    quantity: bool,
    worn: bool,
    wifi: bool,
}

impl Columns {
    fn of(rules: &Rules, character: &Character, area: GearArea) -> Self {
        let any = |has: &dyn Fn(&GearPick) -> bool| {
            let mut picks = character.gear.iter();
            picks.any(|p| GearArea::lists(rules, p) == area && has(p))
        };
        Columns {
            rating: any(&|p| any_rated(rules, p)),
            quantity: any(&|p| {
                let reload = |p: &&GearPick| p.gear(rules).is_some_and(Gear::is_reload);
                shows_quantity(p.gear(rules), p) || p.all().iter().any(reload)
            }),
            worn: any(&|p| {
                let mut all = p.all().into_iter();
                offers_console(rules, character, p) || all.any(|p| switched(rules, p))
            }),
            wifi: any(&|p| {
                let mut all = p.all().into_iter();
                all.any(|p| p.gear(rules).is_some_and(Gear::has_wifi_switch))
            }),
        }
    }
}

/// Whether the item has a switch now: a focus only once it is bonded.
fn switched(rules: &Rules, pick: &GearPick) -> bool {
    pick.gear(rules).is_some_and(Gear::has_switch) && !pick.is_dormant(rules)
}

/// Whether it is one of several consoles, of which one is in use.
fn offers_console(rules: &Rules, character: &Character, pick: &GearPick) -> bool {
    let console = |p: &&GearPick| p.gear(rules).is_some_and(Gear::is_console);
    console(&pick) && character.gear.iter().filter(console).count() > 1
}

/// The lowest and highest Rating to choose from; `None` for a part rated by its host and for a
/// qi focus, whose Force follows from its power.
fn own_ratings(gear: &Gear) -> Option<[u8; 2]> {
    let set = gear.host_rated || gear.choice == Some(GearChoice::Power);
    gear.ratings.filter(|_| !set)
}

/// The levels of the power in a qi focus and the one it has; `None` for one without levels.
fn power_levels(rules: &Rules, pick: &GearPick) -> Option<(u8, [u8; 2])> {
    let held = pick.power.as_ref()?;
    let power = held.power(rules)?;
    Some((held.level?, [1, power.level_cap().unwrap_or(u8::MAX)]))
}

fn set_power_level(rules: &Rules, pick: &mut GearPick, level: u8) {
    if let Some(power) = pick.power.clone() {
        let level = Some(level);
        set_power(rules, pick, PowerPick { level, ..power });
    }
}

/// Whether the item or something in it has a Rating to choose.
fn any_rated(rules: &Rules, pick: &GearPick) -> bool {
    pick.gear(rules).and_then(own_ratings).is_some()
        || power_levels(rules, pick).is_some()
        || pick.with.iter().any(|p| any_rated(rules, p))
}

fn shows_quantity(gear: Option<&Gear>, pick: &GearPick) -> bool {
    pick.quantity != 1 || !gear.is_some_and(bought_singly)
}

/// "Armor 19 worn: 15 + 4 of 9, Strength 4", and the penalty for more than that.
fn worn_note(rules: &Rules, character: &Character) -> String {
    let worn = character.worn_armor(rules);
    if (worn.rating, worn.accessories) == (0, 0) {
        return String::new();
    }
    let total = u32::from(worn.rating) + u32::from(worn.bonus);
    let mut text = tr!("Armor {total} worn", total);
    if worn.accessories > 0 {
        text += &format!(": {} + {}", worn.rating, worn.bonus);
    }
    if worn.accessories > worn.bonus {
        let strength = character.attribute(rules, Attribute::Strength);
        text += &tr!(
            " of {accessories}, Strength {strength}",
            accessories = worn.accessories,
            strength
        );
    }
    if worn.penalty > 0 {
        text += &tr!(" · Agility and Reaction -{penalty}", penalty = worn.penalty);
    }
    text
}

/// The item's row, what is built in, and the same for its parts, each indented more.
fn rows(
    rules: &Rules,
    character: &Character,
    columns: Columns,
    place: Place,
    cx: &mut Context<Persona>,
) -> Vec<Div> {
    let Some(pick) = pick_at(&character.gear, &place) else {
        return Vec::new();
    };
    let indent = |depth: usize| px(24.0 * depth as f32);
    let depth = place.len();
    let mut rows = vec![row(rules, character, columns, pick, &place, cx).pl(indent(depth - 1))];
    let limb = limb_row(rules, character, pick, &place, cx);
    rows.extend(limb.map(|r| r.pl(indent(depth))));
    // The list is wide enough for all values on one line.
    let host = pick_at(&character.gear, &place[..depth - 1]);
    let values = value_texts(rules, character, pick, host);
    let values = values.enumerate().map(|(i, mut text)| {
        text.lines = vec![text.lines.join(" · ")];
        ruled_row(cx).py_2().child(attack_row(
            rules,
            format!("gear-{place:?}-attack-{i}"),
            text,
            cx,
        ))
    });
    let below = values
        .chain(effects_rows(rules, character, pick, cx))
        .chain(included_rows(rules, pick, cx));
    rows.extend(below.map(|r| r.pl(indent(depth))));
    for part in 0..pick.with.len() {
        rows.extend(self::rows(
            rules,
            character,
            columns,
            inside(&place, part),
            cx,
        ));
    }
    rows
}

/// A cyberlimb's own Strength and Agility, and what enhancements make of them.
fn limb_row(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    place: &Place,
    cx: &mut Context<Persona>,
) -> Option<Div> {
    pick.gear(rules)?.limb?;
    let mut row = ruled_row(cx).flex_wrap().gap_x_6().gap_y_1().py_1();
    for attribute in LIMB_ATTRIBUTES {
        let base = pick.limb_base(attribute)?;
        let at = place.clone();
        let steps = asking_stepper(
            format!("gear-{place:?}-{attribute:?}"),
            base,
            limb_range(rules, character, attribute),
            cx,
            move |_, c, n| edit_at(c, &at, |p| customize_limb(p, attribute, n)),
        );
        let total = pick.limb_attribute(rules, attribute);
        let total = total.filter(|n| *n != base);
        let total = total.map(|n| note(tr!("{n} with enhancement", n), cx));
        let name = note(attribute_name(attribute).to_owned(), cx);
        let pair = div().h_flex().gap_2().child(name).child(steps);
        row = row.child(pair.children(total));
    }
    Some(row)
}

fn inside(place: &Place, part: usize) -> Place {
    place.iter().copied().chain([part]).collect()
}

/// The ticks of the item's Capacity, one each, those its parts use filled.
pub(super) fn capacity_gauge(used: u32, capacity: u32, cx: &App) -> Div {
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

/// Whether its Capacity is that of a camera on or in a weapon, not room for accessories.
fn has_weapon_camera(gear: &Gear) -> bool {
    let for_weapons = GearArea::of(gear.category) == GearArea::Weapons || !gear.mounts.is_empty();
    gear.capacity.is_some() && for_weapons
}

fn mount_title(mount: Mount) -> &'static str {
    match mount {
        Mount::Top => tr!("Top"),
        Mount::Barrel => tr!("Barrel"),
        Mount::Under => tr!("Under"),
    }
}

fn mount_titles(mounts: &[Mount], between: &str) -> String {
    let titles: Vec<_> = mounts.iter().map(|m| mount_title(*m)).collect();
    titles.join(between)
}

/// A box for each mount of the weapon, filled when an accessory is on it.
fn mount_boxes(rules: &Rules, id: &str, gear: &Gear, pick: &GearPick, cx: &App) -> Option<Div> {
    if gear.weapons.is_empty() || gear.mounts.is_empty() {
        return None;
    }
    let theme = cx.theme();
    let on = pick.mounts(rules);
    let boxes = gear.mounts.iter().enumerate().map(|(i, mount)| {
        let title = mount_title(*mount);
        let (color, about) = match &on {
            None => (
                Some(theme.danger),
                tr!("more accessories than mounts").into(),
            ),
            Some(on) => match on[i].1 {
                Some(part) => (Some(theme.primary), gear_label(rules, part)),
                None => (None, tr!("free").into()),
            },
        };
        let square = div().size_2p5().border_1();
        let square = match color {
            Some(color) => square.border_color(color).bg(color),
            None => square.border_color(theme.muted_foreground),
        };
        let mount = div().h_flex().gap_1().child(square);
        let mount = mount.child(note(title.into(), cx));
        with_tooltip(
            format!("{id}-mount-{i}"),
            tr!("{title} mount: {about}", title, about),
            mount,
        )
    });
    Some(div().h_flex().flex_none().gap_2().children(boxes))
}

/// Name, what limits it, its choices, price and Remove.
fn row(
    rules: &Rules,
    character: &Character,
    columns: Columns,
    pick: &GearPick,
    place: &Place,
    cx: &mut Context<Persona>,
) -> Div {
    let host_place = &place[..place.len() - 1];
    let host = pick_at(&character.gear, host_place);
    let room = room(rules, &character.gear, host_place);
    // Parts have the grade of what they are in.
    let pick = &pick.in_grade(character.gear[place[0]].grade);
    // The parts have prices, and may have Essence, of their own.
    let alone = GearPick {
        with: Vec::new(),
        ..pick.clone()
    };
    let id = format!("gear-{place:?}");
    let at = || place.clone();
    let gear = pick.gear(rules);
    let excess = character.gear_excess(rules, pick);
    let bad = excess.is_some();
    let essence = room
        .is_none()
        .then(|| character.essence_cost(rules, &alone));
    let about = excess.unwrap_or_else(|| about(rules, pick, essence));
    let mut about = note(about, cx);
    if bad {
        about = about.text_color(cx.theme().danger);
    }
    let capacity = gear.and_then(|g| g.capacity_at(pick.rating));
    let capacity = capacity.map(|c| capacity_gauge(pick.capacity_used(rules), c, cx));
    let camera = gear.is_some_and(has_weapon_camera);
    let used_by = if gear.is_some_and(Gear::is_sensor) {
        tr!("Functions")
    } else if camera {
        tr!("Capacity of its camera. Accessories of a weapon use mounts instead.")
    } else {
        tr!("Capacity used by parts")
    };
    let gauge = capacity.map(|gauge| {
        let title = camera.then(|| note(tr!("Camera").into(), cx));
        let gauge = div().h_flex().gap_2().children(title).child(gauge);
        with_tooltip(format!("{id}-capacity"), used_by, gauge)
    });
    let mounts = gear.and_then(|g| mount_boxes(rules, &id, g, pick, cx));
    let weapon_mounts = pick.weapon_mounts(rules).filter(|(_, max)| *max > 0);
    let titled = |key: &str, title: &str, about: &'static str, (used, max)| {
        let gauge = capacity_gauge(used, max, cx);
        let title = note(title.to_owned(), cx);
        let gauge = div().h_flex().gap_2().child(title).child(gauge);
        with_tooltip(format!("{id}-{key}"), about, gauge)
    };
    let weapon_mounts = weapon_mounts.map(|slots| {
        let about = tr!("Weapon mounts. A heavy one counts as two.");
        titled("weapon-mounts", tr!("Mounts"), about, slots)
    });
    let modified = (!pick.modifications.is_empty()).then(|| {
        let slots = (
            pick.modification_points(),
            character.modification_points(rules),
        );
        let about = tr!("Points for special modifications. Damage counts as two.");
        titled("modified", tr!("Modified"), about, slots)
    });
    let sharing = pick.sharing(rules).map(|slots| {
        let about =
            tr!("Autosofts the slaves of the console use, unless they run anything of their own");
        titled("sharing", tr!("Sharing"), about, slots)
    });
    let programs = pick.program_slots(rules).map(|slots| {
        let about = match gear.is_some_and(|g| g.is_console() || g.has_pilot()) {
            true => tr!("Programs that run at the same time, autosofts too"),
            false => tr!("Programs that run at the same time"),
        };
        titled("programs", tr!("Programs"), about, slots)
    });
    let mut choices = div().h_flex().flex_wrap().ml_auto().gap_2();
    if pick.names_detail(rules) {
        let detail = gear_detail(rules, pick).unwrap_or(tr!("Choose…").into());
        let place = at();
        let set = move |c: &mut Character, text| edit_at(c, &place, |p| p.detail = Some(text));
        let button = format!("{id}-detail");
        choices = choices.child(match suggestions(rules, character, &pick.id, set.clone()) {
            Some(items) => menu(button, detail, items, cx),
            None => {
                let rename = ask_detail(rules, &pick.id, set);
                Button::new(SharedString::from(button))
                    .label(detail)
                    .small()
                    .compact()
                    .on_click(cx.listener(move |this, _, window, cx| rename(this, window, cx)))
                    .into_any_element()
            }
        });
    }
    if let Some(gear) = gear {
        if let Some(limb) = gear.limb.filter(|l| l.place.is_sided()) {
            let i = place[0];
            let set = move |r: &Rules, c: &mut Character, side| set_side(r, c, i, side);
            let button = format!("{id}-side");
            let title = pick.side.map_or(tr!("Choose…").into(), side_title);
            choices = choices.child(select(
                button,
                title,
                sides(character, rules, limb.place),
                cx,
                set,
            ));
        }
        // What a vehicle carries is fired with Gunnery.
        let by_vehicle = character.carrier(rules, pick, host).is_some();
        let exotic = exotic_skills(rules, character, gear);
        if !by_vehicle && !exotic.is_empty() {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, detail| {
                edit_at(c, &place, |p| p.detail = Some(detail))
            };
            let title = exotic_title(rules, character, pick);
            choices = choices.child(select(format!("{id}-exotic"), title, exotic, cx, set));
        }
        let grips = character.grips(rules, gear, host.and_then(|h| h.gear(rules)));
        if !grips.is_empty() {
            let place = at();
            let set = move |r: &Rules, c: &mut Character, hand| set_hand(r, c, &place, hand);
            let hand = character.grip(rules, pick, gear);
            let options = grips.iter().map(|g| (grip_title(*g).to_owned(), *g));
            let button = format!("{id}-hand");
            let title = grip_title(hand).to_owned();
            choices = choices.child(select(button, title, options.collect(), cx, set));
        }
        for (way, weapon) in gear.weapons.iter().enumerate() {
            let ammo = character.ammo_for(rules, weapon);
            // Ways that fire the same share what is loaded.
            let shown = gear.weapons[..way].iter().any(|w| w.fires == weapon.fires);
            if ammo.is_empty() || shown {
                continue;
            }
            let place = at();
            let set = move |r: &Rules, c: &mut Character, ammo| set_loaded(r, c, &place, way, ammo);
            let name = |a: &GearPick| ammo_label(rules, a);
            let loaded = character.loaded(rules, pick, weapon);
            let title = loaded.map_or(tr!("Load…").to_owned(), name);
            let kinds = ammo.iter().map(|a| (name(a), Some(Loaded::with(rules, a))));
            let options = std::iter::once((tr!("Nothing loaded").to_owned(), None)).chain(kinds);
            let button = format!("{id}-load-{way}");
            choices = choices.child(select(button, title, options.collect(), cx, set));
        }
        if let Some(drug) = &gear.drug {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, taken| set_taken(c, &place, taken);
            let title = phase_title(pick.taken).to_owned();
            choices = choices.child(select(format!("{id}-taken"), title, phases(drug), cx, set));
        }
        choices = choices.children(modify_menu(rules, character, pick, at(), cx));
        if !gear.classes.is_empty() {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, class| {
                edit_at(c, &place, |p| p.class = Some(class))
            };
            let title = pick.class.map_or(tr!("Choose…"), GearCategory::title);
            let button = format!("{id}-class");
            choices = choices.child(select(button, title.into(), classes(gear), cx, set));
        }
        if gear.choice == Some(GearChoice::SpellCategory) {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, spells| {
                edit_at(c, &place, |p| p.spells = Some(spells))
            };
            let title = pick.spells.map_or(tr!("Choose…").into(), spells_title);
            let button = format!("{id}-spells");
            choices = choices.child(select(button, title, spell_categories(), cx, set));
        }
        if gear.choice == Some(GearChoice::Spirit) {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, spirit| {
                edit_at(c, &place, |p| p.spirit = Some(spirit))
            };
            let title = spirit_title(rules, pick);
            let button = format!("{id}-spirit");
            let spirits = spirits(rules, character);
            choices = choices.child(select(button, title, spirits, cx, set));
        }
        if !pick.factory && asks_model(gear, host.and_then(|h| h.gear(rules))) {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, model| {
                edit_at(c, &place, |p| p.model = Some(model))
            };
            let title = model_title(rules, pick);
            let models = models(rules, character, gear);
            choices = choices.child(select(format!("{id}-model"), title, models, cx, set));
        }
        // Also without a console, so that it can be cleared.
        // The Matrix tab has the rest of the devices.
        let master = character.possible_master(rules, pick);
        if gear.vehicle.is_some() && host.is_none() && (pick.slaved || master.is_some()) {
            let i = place[0];
            let stopped = slaving_stopped_by(rules, character, i);
            let on = checkbox(format!("{id}-slaved"), pick.slaved, cx, move |_, c, on| {
                c.gear[i].slaved = on;
            });
            let on = on
                .label(capitalized(tr!("Slaved")))
                .disabled(stopped.is_some());
            let master = master.and_then(|m| m.gear(rules)).map(master_title);
            let about = slave_text(master.unwrap_or(tr!("rigger console")));
            let about = stopped.map_or(about, |why| capitalized(&why));
            choices = choices.child(with_tooltip(format!("{id}-slaved-about"), about, on));
        }
        // Shown while bonded too, so that a problem can be cleared.
        if gear.is_focus() && (pick.bonded || character.foci(rules).magic > 0) {
            let place = at();
            let title = tr!(
                "Bonded · {karma} Karma",
                karma = character.bonding_karma(rules, pick)
            );
            let id = format!("{id}-bonded");
            let on = toggle(id, pick.bonded, cx, move |this, window, cx, on| {
                let place = place.clone();
                let bond = move |_: &Rules, c: &mut Character| {
                    edit_at(c, &place, |p| p.bonded = on);
                };
                played_action(!on, bond)(this, window, cx)
            });
            choices = choices.child(on.label(title));
        }
        if gear.is_implant() && host.is_none() {
            choices = choices.child(grade_menu(rules, character, pick, at(), cx));
        }
        choices = choices.children(add_part(rules, character, gear, pick, host, at(), cx));
    }
    // These have their own buttons.
    let asks = gear.is_some_and(|g| asks_model(g, host.and_then(|h| h.gear(rules))));
    let label = gear_label(
        rules,
        &GearPick {
            model: pick.model.clone().filter(|_| pick.factory || !asks),
            side: None,
            class: None,
            spells: None,
            spirit: None,
            ..pick.clone()
        },
    );
    let name = div()
        .h_flex()
        .flex_wrap()
        .min_w_0()
        .gap_x_2()
        .child(div().min_w_0().child(label))
        .child(about.flex_initial().min_w_0())
        .children(mounts)
        .children(weapon_mounts)
        .children(modified)
        .children(sharing)
        .children(programs)
        .children(gauge);
    // In a narrow window the choices go below the name.
    let left = div()
        .h_flex()
        .flex_wrap()
        .flex_1()
        .min_w_0()
        .gap_x_2()
        .gap_y_1()
        .child(name)
        .child(choices);
    let mut row = ruled_row(cx).gap_2().py_1().child(left);
    // Columns of their own from here on, so that they stay in place in a row without one.
    if columns.rating {
        let mut title = cell(RATING_NOTE).flex_none().h_flex().justify_end();
        let mut steps = cell(STEPPER).flex_none();
        let rated = gear.filter(|_| !pick.factory);
        if let Some((gear, [min, max])) = rated.and_then(|g| Some((g, own_ratings(g)?))) {
            let place = at();
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, &place, |p| set_rating(rules, p, n));
            };
            // Never below what it has.
            let held = gear.slots_at(pick.rating);
            let max = rating_max(rules, gear, [min, max], host, room, held);
            let rating = pick.rating.unwrap_or(0);
            // The column title says "Rating".
            let own = rating_title(gear);
            if own != tr!("Rating") {
                title = title.child(note(own.into(), cx));
            }
            let range = near(rating, [min, max]);
            steps = steps.child(asking_stepper(
                format!("{id}-rating"),
                rating,
                range,
                cx,
                set,
            ));
        } else if let Some((level, range)) = power_levels(rules, pick) {
            let place = at();
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, &place, |p| set_power_level(rules, p, n));
            };
            title = title.child(note(tr!("Level").into(), cx));
            let range = near(level, range);
            steps = steps.child(asking_stepper(format!("{id}-level"), level, range, cx, set));
        }
        if let Some(rating) = pick.rating.filter(|_| pick.factory) {
            steps = steps.h_flex().justify_center().child(rating.to_string());
        }
        row = row.child(title).child(steps);
    }
    if columns.quantity {
        let mut steps = cell(STEPPER).flex_none();
        // More than one can always be lowered.
        let several = pick.quantity != 1 || takes_quantity(rules, pick, host);
        if several && shows_quantity(gear, pick) {
            let place = at();
            let set = move |_: &Rules, c: &mut Character, n| edit_at(c, &place, |p| p.quantity = n);
            let range = near(pick.quantity, [1, u8::MAX]);
            steps = steps.child(asking_stepper(
                format!("{id}-quantity"),
                pick.quantity,
                range,
                cx,
                set,
            ));
        }
        row = row.child(steps);
    }
    if columns.worn {
        let worn = gear.filter(|_| switched(rules, pick));
        // By itself it runs on nothing.
        let worn = worn.filter(|g| host.is_some() || !g.runs_in_host());
        let worn = worn.map(|gear| {
            let place = at();
            let stopped = stopped_by(rules, character, &place);
            let on = checkbox(format!("{id}-worn"), !pick.stowed, cx, move |r, c, on| {
                switch(r, c, &place, on)
            })
            .disabled(stopped.is_some());
            let title = GearArea::of(gear.category).switch_title();
            let title = stopped.map_or(title.to_owned(), |why| capitalized(&why));
            with_tooltip(format!("{id}-worn-about"), title, on)
        });
        let console = offers_console(rules, character, pick).then(|| {
            let i = place[0];
            let used = character.console(rules);
            let used = used.is_some_and(|used| std::ptr::eq(used, &character.gear[i]));
            let on = checkbox(format!("{id}-console"), used, cx, move |_, c, _| {
                use_console(c, i);
            });
            let about = match used {
                true => tr!("In use. Choose another console to use that instead."),
                false => tr!("Slaves and what they share go by the console in use"),
            };
            with_tooltip(
                format!("{id}-console-about"),
                about.to_owned(),
                on.disabled(used),
            )
        });
        row = row.child(switch_cell(worn.or(console)));
    }
    if columns.wifi {
        let wifi = gear.filter(|g| g.has_wifi_switch()).map(|_| {
            let place = at();
            let on = checkbox(format!("{id}-wifi"), !pick.offline, cx, move |r, c, on| {
                switch_wifi(r, c, &place, on)
            });
            with_tooltip(format!("{id}-wifi-about"), tr!("WiFi"), on)
        });
        row = row.child(switch_cell(wifi));
    }
    let price = nuyen(character.cost_of(rules, &alone, host));
    let mut paid = cell(PRICE).flex_none().h_flex().justify_end();
    paid = if let Some((gear, max)) = gear.and_then(|g| Some((g, g.max_cost?))) {
        let place = at();
        let range = [gear.cost_at(pick.rating), max]
            .map(nuyen)
            .join(tr!(" to "));
        let title = tr!(
            "{item}: price for one, {range}",
            item = gear_label(rules, pick),
            range
        );
        let button = Button::new(SharedString::from(format!("{id}-price")));
        let button = button.label(price).small().compact();
        paid.child(button.on_click(cx.listener(move |_, _, window, cx| {
            let place = place.clone();
            ask_nuyen(title.clone(), window, cx, move |r, c, price| {
                set_price(r, c, &place, price)
            })
        })))
    } else if pick.factory {
        paid.child(note(tr!("Included").into(), cx))
    } else {
        paid.child(price)
    };
    let remove = (!pick.factory).then(|| {
        let place = at();
        let remove = rules_action(move |_, c| remove(c, &place));
        remove_button(format!("{id}-remove"), cx, move |this, window, cx| {
            remove(this, window, cx)
        })
    });
    row.child(paid)
        .child(cell(REMOVE).flex_none().children(remove))
}

/// Adds and removes the special modifications of the weapon at `place`; `None` where it can't
/// have any.
fn modify_menu(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    place: Place,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let own = &pick.modifications;
    let gear = pick.gear(rules)?;
    let all = WeaponModification::ALL.into_iter();
    let item = |title: String, wanted: Vec<WeaponModification>| {
        let place = place.clone();
        let set = move |_: &Rules, c: &mut Character| set_modifications(c, &place, wanted.clone());
        Node::Item(title, rules_action(set))
    };
    let mut nodes = Vec::new();
    let mut fits = false;
    for what in all.clone().filter(|m| m.goes_on(gear)) {
        let wanted: Vec<_> = own.iter().copied().chain([what]).collect();
        let points = count_of(what.points(), tr!("point"), tr!("points"));
        let title = format!("{} · {points}", modification_text(what, 1));
        let stopped = modifications_stopped_by(rules, character, &place, &wanted).is_some();
        fits |= !stopped;
        nodes.push(match stopped {
            true => Node::Disabled(title),
            false => item(title, wanted),
        });
    }
    let removed = all.filter(|m| own.contains(m)).map(|what| {
        let mut left = own.clone();
        left.remove(left.iter().position(|m| *m == what).unwrap_or(0));
        item(modification_text(what, 1), left)
    });
    let removed: Vec<_> = removed.collect();
    if !removed.is_empty() {
        nodes.push(Node::Group(tr!("Remove").into(), removed));
    } else if !fits {
        return None;
    }
    let id = format!("gear-{place:?}-modify");
    Some(node_menu(id, tr!("Modify").into(), nodes, cx))
}

fn switch_cell(switch: Option<impl IntoElement>) -> Div {
    cell(WORN)
        .flex_none()
        .h_flex()
        .justify_center()
        .children(switch)
}

/// The books sell some devices by their Capacity, which stands in for a Rating.
fn by_capacity(gear: &Gear) -> bool {
    matches!(
        gear.capacity,
        Some(persona_sr5_core::rules::Formula::PerRating { per_rating: 1, .. })
    )
}

/// What the item's Rating is called.
fn rating_title(gear: &Gear) -> &'static str {
    if by_capacity(gear) {
        tr!("Capacity")
    } else if GearArea::of(gear.category) == GearArea::Magical {
        tr!("Force")
    } else {
        tr!("Rating")
    }
}

/// Several of what is worn are rare, and its row is full. Most implants are of no use
/// twice; the others can be added again.
fn bought_singly(gear: &Gear) -> bool {
    gear.has_switch() || gear.is_implant()
}

/// The highest Rating that fits into `host` with `room` left, where the item already uses
/// `held` Capacity; the item's own highest when none does.
fn rating_max(
    rules: &Rules,
    gear: &Gear,
    [min, max]: [u8; 2],
    host: Option<&GearPick>,
    room: Option<u32>,
    held: u32,
) -> u8 {
    let taker = host.and_then(|h| h.gear(rules));
    let fitting = |&n: &u8| {
        let more = gear.slots_at(Some(n)).saturating_sub(held);
        taker.is_none_or(|h| h.takes_rating(gear, Some(n))) && room.is_none_or(|room| more <= room)
    };
    (min..=max).rev().find(fitting).unwrap_or(max)
}

/// The part of `min` to `max` around the `value`, to keep its stepper to two buttons.
pub(super) fn near(value: u8, [min, max]: [u8; 2]) -> std::ops::RangeInclusive<u8> {
    let max = value.saturating_add(1).min(max);
    max.saturating_sub(25).max(min)..=max
}

fn grip_title(grip: Grip) -> &'static str {
    match grip {
        Grip::Left => tr!("Left hand"),
        Grip::Right => tr!("Right hand"),
        Grip::Both => tr!("Both hands"),
        Grip::SecondLeft => tr!("Second left hand"),
        Grip::SecondRight => tr!("Second right hand"),
        Grip::SecondBoth => tr!("Both second hands"),
    }
}

pub(super) fn side_title(side: Side) -> String {
    capitalized(side.name())
}

fn classes(gear: &Gear) -> Vec<(String, GearCategory)> {
    let classes = gear.classes.iter();
    classes.map(|c| (c.title().to_owned(), *c)).collect()
}

fn spells_title(category: SpellCategory) -> String {
    spells_name(category).to_owned()
}

fn spell_categories() -> Vec<(String, SpellCategory)> {
    SpellCategory::ALL.map(|c| (spells_title(c), c)).to_vec()
}

fn spirit_title(rules: &Rules, pick: &GearPick) -> String {
    let spirit = pick.spirit.as_ref();
    spirit.map_or(tr!("Choose…").into(), |id| {
        display_name(rules, "spirits", id)
    })
}

/// The types of the allowed books.
fn spirits(rules: &Rules, character: &Character) -> Vec<(String, String)> {
    let spirits = rules.spirits.iter();
    let spirits = spirits.filter(|s| allowed(rules, character, "spirits", &s.id));
    spirits
        .map(|s| (display_name(rules, "spirits", &s.id), s.id.clone()))
        .collect()
}

fn model_title(rules: &Rules, pick: &GearPick) -> String {
    let model = pick.model.as_ref();
    model.map_or(tr!("Choose…").into(), |id| {
        display_name(rules, "gear", id)
    })
}

/// What the autosoft can be made for, first what the character has.
fn models(rules: &Rules, character: &Character, gear: &Gear) -> Vec<(String, String)> {
    let owned: Vec<_> = character.gear.iter().flat_map(GearPick::all).collect();
    let owned = |id: &str| owned.iter().any(|p| p.id == id);
    let models = rules.gear.iter().filter(|g| gear.allows_model(g));
    let models = models.filter(|g| owned(&g.id) || allowed(rules, character, "gear", &g.id));
    let mut models: Vec<_> = models
        .map(|g| (display_name(rules, "gear", &g.id), g.id.clone()))
        .collect();
    models.sort_by_cached_key(|(name, id)| (!owned(id), sort_key(name)));
    models
}

pub(super) fn sides(character: &Character, rules: &Rules, place: LimbPlace) -> Vec<(String, Side)> {
    let sides = character.sides(rules, place).iter();
    sides.map(|side| (side_title(*side), *side)).collect()
}

pub(super) fn grade_title(grade: Grade) -> String {
    capitalized(match grade {
        Grade::Standard => tr!("Standard"),
        Grade::Alphaware => tr!("Alphaware"),
        Grade::Used => tr!("Used"),
    })
}

/// The implant's grade.
fn grade_menu(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    place: Place,
    cx: &mut Context<Persona>,
) -> AnyElement {
    let options = grades(rules, character, pick);
    let id = format!("gear-{place:?}-grade");
    let label = grade_title(pick.grade);
    select(id, label, options, cx, move |_, c, grade| {
        edit_at(c, &place, |p| p.grade = grade)
    })
}

/// The grades, each with what it makes of the implant's price and the rest.
fn grades(rules: &Rules, character: &Character, pick: &GearPick) -> Vec<(String, Grade)> {
    let grades = Grade::ALL.map(|grade| {
        let graded = pick.in_grade(grade);
        let essence = character.essence_cost(rules, &graded);
        let about = about(rules, &graded, Some(essence));
        let price = nuyen(graded.cost(rules));
        (format!("{}: {about} · {price}", grade_title(grade)), grade)
    });
    grades.to_vec()
}

/// What it does as a weapon and as a vehicle.
fn value_texts<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &'a GearPick,
    host: Option<&GearPick>,
) -> impl Iterator<Item = AttackText<'a>> {
    let weapons = weapon_texts(rules, character, pick, host);
    let vehicle = vehicle_text(rules, character, pick);
    let defense = driver_defense_text(rules, character, pick);
    vehicle.into_iter().chain(defense).chain(weapons)
}

/// The values of a weapon or vehicle for the narrow details pane.
fn value_rows(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    host: Option<&GearPick>,
    cx: &App,
) -> Vec<Div> {
    let texts = value_texts(rules, character, pick, host);
    let rows = texts.enumerate().map(|(i, text)| {
        let row = attack_row(rules, format!("draft-attack-{i}"), text, cx);
        ruled_row(cx).py_2().child(row)
    });
    rows.collect()
}

/// The lines, which wrap between two values and never inside one, beside the dice.
pub(super) fn attack_row(rules: &Rules, id: String, text: AttackText, cx: &App) -> Div {
    let dice = text.pool.map(|pool| {
        let of = Breakdown::pool_beside(rules, text.title, &pool, text.counted);
        let dice = div().h_flex().flex_none().gap_3();
        dice.child(note(tr!("Dice").into(), cx))
            .child(of.button(id, cx))
    });
    let lines = text.lines.into_iter().map(|line| {
        let values = line.split_inclusive(" ·");
        let values = values.map(|v| note(v.trim_start().to_string(), cx));
        div().h_flex().flex_wrap().gap_x_1().children(values)
    });
    let lines = div().v_flex().flex_1().min_w_0().children(lines);
    div()
        .h_flex()
        .items_start()
        .w_full()
        .gap_4()
        .child(lines)
        .children(dice)
}

/// "+2 limit Noticing by sight": what the item does at its Rating, and what does not work
/// while it is in use, after what it does by itself; then what it does with WiFi.
fn effects_rows(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    cx: &App,
) -> impl Iterator<Item = Div> {
    let console = console_text(rules, character, pick);
    let own = [effects_text(rules, pick), wifi_text(rules, pick)];
    let texts = autopilot_texts(rules, character, pick).into_iter();
    let texts = texts.chain(console).chain(own);
    let texts = texts.chain(drug_lines(rules, character, pick));
    let texts = texts.filter(|t| !t.is_empty());
    texts.map(|text| note_row(text, cx))
}

/// "Needs WiFi: +2 dice Noticing by sight", or that it is off.
fn wifi_text(rules: &Rules, pick: &GearPick) -> String {
    let Some(gear) = pick.gear(rules) else {
        return String::new();
    };
    let together = gear.wifi_with.iter();
    let together = together.map(|id| {
        let other = display_name(rules, "gear", id);
        tr!("Works with {other}, together beyond +4", other)
    });
    let features = feature_names(rules, &gear.wifi_features);
    let bonuses = bonus_texts(rules, &pick.wifi_bonuses(rules));
    let pair = gear
        .both_legs
        .then(|| tr!("WiFi on in both legs").to_owned());
    let texts = bonuses
        .into_iter()
        .chain(pair)
        .chain(together)
        .chain(features);
    let text = texts.collect::<Vec<_>>().join(" · ");
    match (text.is_empty(), pick.offline) {
        (true, _) => text,
        (_, false) => tr!("Needs WiFi: {text}", text),
        (_, true) => tr!("Off without WiFi: {text}", text),
    }
}

pub(super) fn bonus_texts(rules: &Rules, bonuses: &[SourceBonus]) -> Vec<String> {
    let texts = bonuses.iter().map(|bonus| {
        let (to, by) = bonus_text(rules, bonus);
        format!("{by} {to}").trim_start().to_owned()
    });
    texts.collect()
}

pub(super) fn effects_text(rules: &Rules, pick: &GearPick) -> String {
    let Some(gear) = pick.gear(rules) else {
        return String::new();
    };
    let granted = gear.effects.iter().filter_map(|e| match e {
        Effect::Grant { quality, .. } => Some(display_name(rules, "qualities", quality)),
        _ => None,
    });
    let focus = focus_text(rules, pick);
    // The text tells those of a focus itself, not those of the power in it.
    let told = gear.is_focus() && pick.power.is_none();
    let bonuses = if told {
        Vec::new()
    } else {
        pick.bonuses(rules)
    };
    let bonuses = bonus_texts(rules, &bonuses);
    let alone = gear.conflicts.contains(&gear.id);
    let alone = alone.then(|| tr!("Only one works at a time").to_owned());
    let conflicts = gear.conflicts.iter().filter(|id| **id != gear.id);
    let conflicts = conflicts.map(|id| display_name(rules, "gear", id));
    let conflicts = conflicts.collect::<Vec<_>>().join(", ");
    let conflicts =
        (!conflicts.is_empty()).then(|| tr!("Doesn't work with {conflicts}", conflicts));
    let mut texts: Vec<_> = focus
        .into_iter()
        .chain(granted)
        .chain(bonuses)
        .chain(alone)
        .chain(conflicts)
        .collect();
    // One condition may cover several skills.
    texts.dedup();
    texts.join(" · ")
}

/// A muted line about the item above it.
fn note_row(text: String, cx: &App) -> Div {
    let text = note(text, cx);
    ruled_row(cx).py_2().child(text.flex_1().min_w_0())
}

/// What is built into the item, first what is sold by itself too; it can't be removed and costs nothing.
fn included_rows(rules: &Rules, pick: &GearPick, cx: &App) -> impl Iterator<Item = Div> {
    let gear = pick.gear(rules);
    // Once bought they are parts of their own.
    let sold = gear.filter(|_| pick.with.iter().all(|p| !p.factory));
    let sold = sold.into_iter().flat_map(Gear::factory_parts);
    let sold = sold.map(|part| {
        let rating = part.rating.map(|n| format!(" {n}")).unwrap_or_default();
        display_name(rules, "gear", part.id) + &rating
    });
    let items = gear.map_or(&[][..], |g| &g.includes);
    let items = items.iter().map(|id| display_name(rules, "gear", id));
    let rows = sold.chain(items).map(move |name| {
        ruled_row(cx)
            .gap_2()
            .child(name)
            .child(note(tr!("Included").into(), cx))
    });
    let features = gear.map_or(&[][..], |g| &g.features);
    let features = feature_names(rules, features)
        .collect::<Vec<_>>()
        .join(" · ");
    // Those of weapons are mostly rules, not things in them.
    let rules_only = gear.is_some_and(|g| {
        GearArea::of(g.category) == GearArea::Weapons
            || g.category == GearCategory::ImplantWeapons
            || g.is_substance()
            || g.addiction.is_some()
            || g.is_program()
    });
    let title = if rules_only { "" } else { tr!("Built in: ") };
    let line = (!features.is_empty()).then(|| note_row(format!("{title}{features}"), cx));
    rows.chain(line)
}

/// "Armor 12 · Device 3 · Avail 6R", as far as the item has them; `essence` unless it uses
/// Capacity instead.
fn about(rules: &Rules, pick: &GearPick, essence: Option<Essence>) -> String {
    let mut parts = Vec::new();
    if let Some(gear) = pick.gear(rules) {
        if let Some(essence) = essence.filter(|_| gear.essence.is_some()) {
            parts.push(tr!("Essence {essence}", essence));
        }
        if let Some(armor) = gear.armor.filter(|n| *n > 0) {
            parts.push(tr!("Armor {armor}", armor));
        }
        if let Some(bonus) = gear.armor_bonus {
            parts.push(tr!("Armor +{bonus}", bonus));
        }
        parts.extend(concealability_text(rules, pick));
        parts.extend(modifications_text(pick));
        if gear.pack > 1 {
            parts.push(tr!("Packs of {pack}", pack = gear.pack));
        }
        if let Some(rating) = gear.device_rating {
            parts.push(tr!("Device {rating}", rating));
        }
        if let Some(array) = gear.attribute_array {
            parts.push(tr!(
                "Matrix {list}",
                list = array.map(|n| n.to_string()).join("/")
            ));
        }
        if let (Some(processing), Some(firewall)) = (gear.data_processing, gear.firewall) {
            parts.push(tr!(
                "Data Processing {processing}, Firewall {firewall}",
                processing,
                firewall
            ));
        }
        if let Some(force) = pick.rating.filter(|_| pick.power.is_some()) {
            parts.push(tr!("Force {force}", force));
        }
    }
    let avail = pick.availability(rules);
    if avail.number > 0 {
        // Added to its host's.
        let plus = pick.gear(rules).is_some_and(|g| g.adds_avail);
        let plus = if plus { "+" } else { "" };
        let number = format!("{plus}{}", avail.number);
        let avail = match avail.legality {
            None => number,
            Some(Legality::Restricted) => tr!("{number}R", number),
            Some(Legality::Forbidden) => tr!("{number}F", number),
        };
        parts.push(tr!("Avail {avail}", avail));
    }
    parts.join(" · ")
}

/// "from 2,500¥" where the price goes by rating or is up to the buyer.
fn lowest_price(gear: &Gear, cost: u32) -> String {
    let open = gear.ratings.is_some() || gear.max_cost.is_some();
    let from = if open { tr!("from ") } else { "" };
    format!("{from}{}", nuyen(cost))
}

/// What the area's picker lists: everything sold on its own by the allowed books.
fn offers(rules: &Rules, character: &Character, area: GearArea, left: i64) -> Vec<Offer> {
    // With cybereyes, what modifies the eyes is a part of them.
    let replaced = |g: &Gear| {
        let mut gear = character.gear.iter().filter_map(|p| p.gear(rules));
        g.is_implant() && gear.any(|has| has.is_organ() && has.category == g.category)
    };
    let sold = |g: &&Gear| {
        let here = g.sold_alone() && GearArea::of(g.category) == area && !replaced(g);
        here && allowed(rules, character, "gear", &g.id)
    };
    let offers = rules.gear.iter().filter(sold).map(|gear| {
        let price = lowest_price(gear, character.cost_of(rules, &new_pick(gear), None));
        let pick = GearPick {
            side: character.side_for(rules, gear),
            ..new_pick(gear)
        };
        Offer {
            group: Some(gear.category.title().to_string()),
            ..gear_offer(rules, character, pick, price, left, Vec::new())
        }
    });
    without_limit(character, offers.collect())
}

/// In play the filter starts with everything, as no availability is too high.
fn without_limit(character: &Character, mut offers: Vec<Offer>) -> Vec<Offer> {
    if character.career.is_some() {
        let avails = offers.iter_mut().filter_map(|o| o.avail.as_mut());
        let mut avails: Vec<_> = avails.collect();
        let highest = avails.iter().map(|(avail, _)| *avail).max().unwrap_or(0);
        for (_, limit) in &mut avails {
            *limit = highest;
        }
    }
    offers
}

/// The picker entry of the item for `place`, see `buy`.
fn gear_offer(
    rules: &Rules,
    character: &Character,
    pick: GearPick,
    price: String,
    left: i64,
    place: Place,
) -> Offer {
    let essence = room(rules, &character.gear, &place).is_none();
    let essence = essence.then(|| character.essence_cost(rules, &pick));
    let about = about(rules, &pick, essence);
    let note = [about, price].into_iter().filter(|s| !s.is_empty());
    let (limit, _) = character.gear_limits(rules);
    let cost = character.cost_of(rules, &pick, pick_at(&character.gear, &place));
    Offer {
        note: note.collect::<Vec<_>>().join(" · "),
        affordable: Some(i64::from(cost) <= left),
        avail: Some((pick.availability(rules).number, limit)),
        ..Offer::new(
            display_name(rules, "gear", &pick.id),
            Pick::Show {
                select: Rc::new(move |this, _, _| this.gear_draft = Some(pick.clone())),
                details: Rc::new(move |this, text, cx| draft_details(this, &place, text, cx)),
            },
        )
    }
}

/// The pick with the `text` typed for it, or what is still missing.
fn finished(
    rules: &Rules,
    gear: &Gear,
    host: Option<&GearPick>,
    pick: &GearPick,
    text: &str,
) -> Result<GearPick, String> {
    let text = text.trim();
    if pick.model.is_none() && asks_model(gear, host.and_then(|h| h.gear(rules))) {
        return Err(not_chosen(tr!("Model")));
    }
    if gear.names_skill() && pick.skill.is_none() {
        return Err(not_chosen(tr!("Skill")));
    }
    if !gear.classes.is_empty() && pick.class.is_none() {
        return Err(not_chosen(tr!("Weapon class")));
    }
    if gear.choice == Some(GearChoice::SpellCategory) && pick.spells.is_none() {
        return Err(not_chosen(tr!("Spells")));
    }
    if gear.choice == Some(GearChoice::Spirit) && pick.spirit.is_none() {
        return Err(not_chosen(tr!("Spirit")));
    }
    if gear.choice == Some(GearChoice::Power) {
        return with_typed_power(rules, pick, text);
    }
    if pick.names_detail(rules) {
        return match text {
            "" => Err(not_typed(tr!("Name"))),
            _ => Ok(with_detail(pick, text.into())),
        };
    }
    let mut pick = pick.clone();
    if let Some(max) = gear.max_cost.filter(|_| !text.is_empty()) {
        let min = gear.cost_at(pick.rating);
        let price = parse_nuyen(text).ok_or(whole_nuyen())?;
        if !(min..=max).contains(&price) {
            return Err(tr!(
                "Costs {range}",
                range = [min, max].map(nuyen).join(tr!(" to "))
            ));
        }
        pick.price = Some(price).filter(|n| *n != min);
    }
    Ok(pick)
}

/// The qi focus with what is typed for its power, or what is still missing.
fn with_typed_power(rules: &Rules, pick: &GearPick, text: &str) -> Result<GearPick, String> {
    let power = pick.power.as_ref();
    let held = power.and_then(|p| p.power(rules));
    let (Some(power), Some(held)) = (power, held) else {
        return Err(not_chosen(tr!("Power")));
    };
    let mut pick = pick.clone();
    match held.choice {
        None => {}
        Some(PowerChoice::Detail) if text.is_empty() => return Err(not_typed(tr!("Name"))),
        Some(PowerChoice::Detail) => {
            let detail = Some(power_detail(rules, held, text));
            pick.power = Some(PowerPick {
                detail,
                ..power.clone()
            });
        }
        Some(choice) if power.same_choice(&lowest_power(held)) => {
            return Err(not_chosen(choice_title(choice)));
        }
        Some(_) => {}
    }
    Ok(pick)
}

/// The selected item's values and choices, and the button that buys it for `place`.
fn draft_details(
    this: &Persona,
    place: &Place,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Option<Details> {
    let rules = this.rules.as_ref().ok()?;
    let character = this.character.as_ref()?;
    let pick = this.gear_draft.as_ref()?;
    let gear = pick.gear(rules)?;
    let host = pick_at(&character.gear, place);
    let finished = finished(rules, gear, host, pick, &text.read(cx).value());
    let shown = finished.as_ref().unwrap_or(pick);
    let cost = character.cost_of(rules, shown, host);
    let mut bought = character.clone();
    let into = |c: &mut Character| buy(rules, c, place, shown.clone());
    bought.change_in_play(rules, InPlay::Bought, into);
    let after = nuyen_left(rules, &bought);
    // A part may push the item it goes into beyond the limit.
    let excess = character.gear_excess(rules, shown).or_else(|| {
        let host = pick_at(&bought.gear, place)?;
        character.gear_excess(rules, &host.in_grade(pick.grade))
    });

    let room = room(rules, &character.gear, place);
    let essence = room.is_none().then(|| character.essence_cost(rules, shown));
    let about = about(rules, shown, essence);
    let title = div()
        .font_semibold()
        .child(display_name(rules, "gear", &gear.id));
    let mut body = div()
        .v_flex()
        .child(title)
        .child(note(gear.category.title().to_string(), cx))
        .children((!about.is_empty()).then(|| muted(about, cx).py_1()));
    if let Some(excess) = excess {
        let excess = tr!("Beyond the creation limit: {excess}", excess);
        body = body.child(div().text_color(cx.theme().danger).child(excess));
    }
    let bought_into = match host {
        Some(_) => pick_at(&bought.gear, place).map_or(&[][..], |h| &h.with),
        None => &bought.gear[..],
    };
    if bought_into.last().is_some_and(|p| p.stowed) {
        let why = match host {
            Some(host) => host.soft_stopped_by(rules, gear),
            None => character.skillsoft_stopped_by(rules, shown),
        };
        let why = why.map_or(tr!("Goes in switched off").into(), |why| {
            tr!("Not running yet: {why}", why)
        });
        body = body.child(note_row(why, cx));
    }
    let capacity = gear.capacity_at(pick.rating).filter(|n| *n > 0);
    // Where the Rating is the Capacity, its stepper says so.
    if let Some(capacity) = capacity.filter(|_| !by_capacity(gear)) {
        let title = if has_weapon_camera(gear) {
            tr!("Room in its camera")
        } else {
            tr!("Room for parts")
        };
        body = body.child(line(
            title.into(),
            tr!("{capacity} Capacity", capacity),
            false,
            cx,
        ));
    }
    let slots = gear.slots_at(pick.rating);
    if let Some(room) = room.filter(|_| slots > 0) {
        let needed = tr!("{slots} of {room} Capacity left", slots, room);
        body = body.child(line(tr!("Takes up").into(), needed, slots > room, cx));
    }
    if let Some(doses) = host.map(|h| shown.doses_in(rules, h)).filter(|n| *n > 1) {
        let doses = tr!("{doses}, one in each", doses);
        body = body.child(line(tr!("Doses").into(), doses, false, cx));
    }
    if let Some((used, max)) = pick.weapon_mounts(rules) {
        let free = tr!("{free} of {max} free", free = max.saturating_sub(used), max);
        body = body.child(line(tr!("Weapon mounts").into(), free, false, cx));
    }
    let sensors = [host, pick_at(&bought.gear, place)].map(|p| p?.sensor(rules));
    if let [Some(now), Some(then)] = sensors
        && now != then
    {
        body = body.child(line(
            tr!("Sensor").into(),
            format!("{now} → {then}"),
            false,
            cx,
        ));
    }
    let on = host.and_then(|h| h.weapon_mounts(rules));
    if let (Some(mount), Some((used, max))) = (gear.weapon_mount, on) {
        let (slots, left) = (u32::from(mount.slots()), max.saturating_sub(used));
        let needed = tr!("{slots} of {left} weapon mounts left", slots, left);
        body = body.child(line(tr!("Takes up").into(), needed, slots > left, cx));
    }
    if !gear.mounts.is_empty() {
        let (title, between) = match gear.weapons.is_empty() {
            true => (tr!("Goes on mount"), tr!(" or ")),
            false => (tr!("Mounts"), ", "),
        };
        let full = host.is_some_and(|h| !h.has_mount_for(rules, gear));
        let mounts = mount_titles(&gear.mounts, between);
        body = body.child(line(title.into(), mounts, full, cx));
    }
    body = body
        .children(value_rows(rules, character, pick, host, cx))
        .children(effects_rows(rules, character, pick, cx))
        .children(included_rows(rules, pick, cx))
        .children(draft_choices(rules, character, place, gear, pick, text, cx))
        .child(line(tr!("Price").into(), nuyen(cost), false, cx))
        .child(line(
            tr!("Nuyen left after").into(),
            signed_nuyen(after),
            after < 0,
            cx,
        ));
    let source = source_text(rules, "gear", &gear.id);
    body = body.children(source.map(|(label, s)| line(label.into(), s, false, cx)));
    let misfit = match host {
        Some(_) => misfit(rules, character, place, gear, pick.rating),
        None => barred(rules, character, shown),
    };
    let place = place.clone();
    let action = misfit
        .map_or(finished, Err)
        .map(|pick| -> MenuAction { rules_action(move |r, c| buy(r, c, &place, pick.clone())) });
    Some(Details {
        body: body.into_any_element(),
        button: tr!("Buy"),
        action,
    })
}

/// A line for each thing to choose before buying the item.
fn draft_choices(
    rules: &Rules,
    character: &Character,
    place: &Place,
    gear: &Gear,
    pick: &GearPick,
    text: &Entity<InputState>,
    cx: &mut Context<Persona>,
) -> Vec<Div> {
    let host = pick_at(&character.gear, place);
    let mut lines = Vec::new();
    if let Some([min, max]) = own_ratings(gear) {
        let rating = pick.rating.unwrap_or(min);
        let room = room(rules, &character.gear, place);
        let max = rating_max(rules, gear, [min, max], host, room, 0);
        let steps = steps(
            "draft-rating".into(),
            rating,
            near(rating, [min, max]),
            cx,
            |this, _, cx, n| edit_draft(this, cx, |p| p.rating = Some(n)),
        );
        lines.push(line(rating_title(gear).into(), steps, false, cx));
    }
    if asks_model(gear, host.and_then(|h| h.gear(rules))) {
        let models = models(rules, character, gear)
            .into_iter()
            .map(|(label, id)| {
                let set = draft_action(move |p| p.model = Some(id.clone()));
                (label, set)
            });
        let models = menu(
            "draft-model",
            model_title(rules, pick),
            models.collect(),
            cx,
        );
        lines.push(line(tr!("Model").into(), models, false, cx));
    }
    if gear.is_implant() && host.is_none() {
        let grades = grades(rules, character, pick).into_iter();
        let grades = grades.map(|(label, grade)| (label, draft_action(move |p| p.grade = grade)));
        let grade = grade_title(pick.grade);
        let grades = menu("draft-grade", grade, grades.collect(), cx);
        lines.push(line(tr!("Grade").into(), grades, false, cx));
    }
    if let (Some(side), Some(limb)) = (pick.side, gear.limb) {
        let sides = sides(character, rules, limb.place).into_iter();
        let sides = sides.map(|(label, side)| (label, draft_action(move |p| p.side = Some(side))));
        let sides = menu("draft-side", side_title(side), sides.collect(), cx);
        lines.push(line(tr!("Side").into(), sides, false, cx));
    }
    if gear.limb.is_some() {
        for attribute in LIMB_ATTRIBUTES {
            let steps = steps(
                format!("draft-{attribute:?}"),
                pick.limb_base(attribute).unwrap_or(0),
                limb_range(rules, character, attribute),
                cx,
                move |this, _, cx, n| edit_draft(this, cx, |p| customize_limb(p, attribute, n)),
            );
            lines.push(line(attribute_name(attribute).to_owned(), steps, false, cx));
        }
    }
    if !gear.classes.is_empty() {
        let classes = classes(gear).into_iter().map(|(label, class)| {
            let set = draft_action(move |p| p.class = Some(class));
            (label, set)
        });
        let class = pick.class.map_or(tr!("Choose…"), GearCategory::title);
        let classes = menu("draft-class", class.into(), classes.collect(), cx);
        lines.push(line(tr!("Weapon class").into(), classes, false, cx));
    }
    let exotic = exotic_skills(rules, character, gear);
    if !exotic.is_empty() && host.is_none() {
        let exotic = exotic.into_iter().map(|(label, detail)| {
            let set = draft_action(move |p| p.detail = Some(detail.clone()));
            (label, set)
        });
        let title = exotic_title(rules, character, pick);
        let exotic = menu("draft-exotic", title, exotic.collect(), cx);
        lines.push(line(tr!("Skill").into(), exotic, false, cx));
    }
    if gear.choice == Some(GearChoice::SpellCategory) {
        let categories = spell_categories().into_iter().map(|(label, category)| {
            let set = draft_action(move |p| p.spells = Some(category));
            (label, set)
        });
        let title = pick.spells.map_or(tr!("Choose…").into(), spells_title);
        let categories = menu("draft-spells", title, categories.collect(), cx);
        lines.push(line(tr!("Spells").into(), categories, false, cx));
    }
    if gear.choice == Some(GearChoice::Spirit) {
        let spirits = spirits(rules, character).into_iter().map(|(label, id)| {
            let set = draft_action(move |p| p.spirit = Some(id.clone()));
            (label, set)
        });
        let title = spirit_title(rules, pick);
        let spirits = menu("draft-spirit", title, spirits.collect(), cx);
        lines.push(line(tr!("Spirit").into(), spirits, false, cx));
    }
    if gear.choice == Some(GearChoice::Power) {
        lines.extend(draft_power(rules, character, pick, cx));
    }
    if gear.is_focus() {
        let karma = character.bonding_karma(rules, pick);
        lines.push(line(
            tr!("To bond it").into(),
            tr!("{karma} Karma", karma),
            false,
            cx,
        ));
    }
    if gear.names_skill() {
        let skills = rules.skills.iter().filter(|s| gear.allows_skill(s));
        let skills = skills.filter(|s| {
            allowed(rules, character, "skills", &s.id)
                && (!gear.is_skillsoft() || character.skill_available(rules, s))
        });
        let mut skills: Vec<_> = skills
            .map(|s| {
                let id = s.id.clone();
                let set = draft_action(move |p| p.skill = Some(id.clone()));
                (display_name(rules, "skills", &s.id), set)
            })
            .collect();
        skills.sort_by_cached_key(|(name, _)| sort_key(name));
        let skill = pick.skill.as_ref();
        let skill = skill.map_or(tr!("Choose…").into(), |id| {
            display_name(rules, "skills", id)
        });
        let skills = menu("draft-skill", skill, skills, cx);
        lines.push(line(tr!("Skill").into(), skills, false, cx));
    }
    let held = pick.power.as_ref();
    let held = held.and_then(|p| p.power(rules));
    let names_power = held.is_some_and(|p| p.choice == Some(PowerChoice::Detail));
    let typed = if names_power || pick.names_detail(rules) {
        Some(tr!("Name").to_string())
    } else {
        let range = |max| {
            [gear.cost_at(pick.rating), max]
                .map(nuyen)
                .join(tr!(" to "))
        };
        gear.max_cost
            .map(|max| tr!("Price for one, {range}", range = range(max)))
    };
    if let Some(label) = typed {
        lines.push(text_line(label, text, cx));
    }
    lines.extend(held.and_then(|p| power_names(rules, p, text, cx)));
    let usual = usual_names(rules, character, gear);
    if !usual.is_empty() {
        let usual = names_menu(usual, text, cx);
        let title = match gear.choice {
            Some(GearChoice::Spell(_)) => tr!("Spells"),
            _ => tr!("Usual names"),
        };
        lines.push(line(title.into(), usual, false, cx));
    }
    if takes_quantity(rules, pick, host) && !bought_singly(gear) {
        let range = near(pick.quantity, [1, u8::MAX]);
        let steps = steps(
            "draft-quantity".into(),
            pick.quantity,
            range,
            cx,
            |this, _, cx, n| edit_draft(this, cx, |p| p.quantity = n),
        );
        lines.push(line(tr!("Quantity").into(), steps, false, cx));
    }
    lines
}

/// The lines to choose the power of a qi focus, its choice and its level.
fn draft_power(
    rules: &Rules,
    character: &Character,
    pick: &GearPick,
    cx: &mut Context<Persona>,
) -> Vec<Div> {
    let powers = rules.adept_powers.iter();
    let powers = powers.filter(|p| allowed(rules, character, "adept-powers", &p.id));
    let mut powers: Vec<_> = powers
        .map(|p| (display_name(rules, "adept-powers", &p.id), lowest_power(p)))
        .collect();
    powers.sort_by_cached_key(|(name, _)| sort_key(name));
    let held = pick.power.as_ref();
    let title = held.map_or(tr!("Choose…").into(), |p| {
        display_name(rules, "adept-powers", &p.id)
    });
    let powers = powers.into_iter().map(draft_power_item).collect();
    let powers = menu("draft-power", title, powers, cx);
    let mut lines = vec![line(tr!("Power").into(), powers, false, cx)];
    let Some(held) = held else {
        return lines;
    };
    let Some(power) = held.power(rules) else {
        return lines;
    };
    if let Some(choice) = power.choice.filter(|c| *c != PowerChoice::Detail) {
        let choices = all_power_choices(rules, character, power, held);
        let chosen = choices.iter().find(|(_, p)| p.same_choice(held));
        let title = chosen.map_or(tr!("Choose…").into(), |(label, _)| label.clone());
        let items = choices.into_iter().map(draft_power_item).collect();
        let choices = menu("draft-choice", title, items, cx);
        lines.push(line(choice_title(choice).into(), choices, false, cx));
    }
    if let Some((level, range)) = power_levels(rules, pick) {
        let range = near(level, range);
        let steps = steps("draft-level".into(), level, range, cx, |this, _, cx, n| {
            edit_draft_power(this, cx, |r, p| set_power_level(r, p, n))
        });
        lines.push(line(tr!("Level").into(), steps, false, cx));
    }
    if !character.meets_requires(rules, power.requires.as_ref()) {
        let text = tr!("Requirements not met: does nothing until they are");
        lines.push(note_row(text.into(), cx));
    }
    lines.extend(notes_or_flag(
        rules,
        "adept-powers",
        &power.id,
        power.unmodelled,
        cx,
    ));
    lines
}

fn draft_power_item((label, power): (String, PowerPick)) -> (String, MenuAction) {
    let set: MenuAction = Rc::new(move |this, _, cx| {
        edit_draft_power(this, cx, |r, p| set_power(r, p, power.clone()))
    });
    (label, set)
}

fn edit_draft_power(
    this: &mut Persona,
    cx: &mut Context<Persona>,
    change: impl FnOnce(&Rules, &mut GearPick),
) {
    if let (Ok(rules), Some(pick)) = (&this.rules, &mut this.gear_draft) {
        change(rules, pick);
        cx.notify();
    }
}

fn draft_action(change: impl Fn(&mut GearPick) + 'static) -> MenuAction {
    Rc::new(move |this, _, cx| edit_draft(this, cx, &change))
}

fn edit_draft(this: &mut Persona, cx: &mut Context<Persona>, change: impl FnOnce(&mut GearPick)) {
    if let Some(pick) = &mut this.gear_draft {
        change(pick);
        cx.notify();
    }
}

/// What the character has the exotic skill of the weapon for.
fn exotic_skills(rules: &Rules, character: &Character, gear: &Gear) -> Vec<(String, String)> {
    let skill = gear.exotic_skill(rules);
    let known = skill.map_or(Vec::new(), |s| character.skill_details(rules, s));
    let known = known.into_iter().flatten();
    // Mostly the weapon's own name.
    known
        .map(|detail| (display_name(rules, "gear", &detail), detail))
        .collect()
}

/// The one of them the weapon is used with.
fn exotic_title(rules: &Rules, character: &Character, pick: &GearPick) -> String {
    let used = character.exotic_detail(rules, pick);
    used.map_or(tr!("Untrained").into(), |detail| {
        display_name(rules, "gear", &detail)
    })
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
    let title = tr!("{item}: name", item = display_name(rules, "gear", id));
    ask_action(title, move |_, c, text| set(c, text))
}

fn usual_names(rules: &Rules, character: &Character, gear: &Gear) -> Vec<String> {
    let skills = |languages: bool| {
        let listed = rules.knowledge_skills.iter();
        let listed = listed.filter(|k| (k.kind == KnowledgeKind::Language) == languages);
        let names = listed.map(|k| display_name(rules, "knowledge-skills", &k.id));
        names.collect()
    };
    let mut names: Vec<_> = match gear.choice {
        Some(GearChoice::Knowledge) => skills(false),
        Some(GearChoice::Language) => skills(true),
        Some(GearChoice::Spell(category)) => {
            let spells = rules.spells.iter().filter(|s| s.category == category);
            let spells = spells.filter(|s| allowed(rules, character, "spells", &s.id));
            spells
                .map(|s| display_name(rules, "spells", &s.id))
                .collect()
        }
        _ => {
            let text = rules.text("gear", &gear.id);
            let names = gear.suggestions.iter();
            let names = names.filter_map(|s| text?.choices.get(s).cloned());
            return names.collect();
        }
    };
    names.sort_by_cached_key(|name| sort_key(name));
    names
}

/// The usual details to choose from and a prompt for any other; `None` without any.
fn suggestions(
    rules: &Rules,
    character: &Character,
    id: &str,
    set: impl Fn(&mut Character, String) + Clone + 'static,
) -> Option<Vec<(String, MenuAction)>> {
    let gear = rules.gear.iter().find(|g| g.id == id)?;
    let mut items: Vec<_> = usual_names(rules, character, gear)
        .iter()
        .map(|name| {
            let (set, text) = (set.clone(), name.clone());
            let action = rules_action(move |_, c| set(c, text.clone()));
            (name.clone(), action)
        })
        .collect();
    if items.is_empty() {
        return None;
    }
    // At the end of a long list nobody would see it.
    let end = if items.len() < SEARCH_FROM {
        items.len()
    } else {
        0
    };
    items.insert(end, (tr!("Custom…").into(), ask_detail(rules, id, set)));
    Some(items)
}

/// Only what names something, or has functions of its own; in a cyberlimb Capacity is the
/// limit, e.g. for compartments.
fn of_use_twice(part: &Gear, host: &Gear) -> bool {
    let in_limb = host.limb.is_some() && !part.goes_in_once();
    // A vehicle runs only the autosofts for itself.
    let named = part.choice.is_some() && !(host.vehicle.is_some() && part.names_own_vehicle());
    named || part.is_sensor() || part.weapon_mount.is_some() || in_limb
}

/// Picker of the parts that go into the item at `place`; `None` when none do.
fn add_part(
    rules: &Rules,
    character: &Character,
    host: &Gear,
    pick: &GearPick,
    outer: Option<&GearPick>,
    place: Place,
    cx: &mut Context<Persona>,
) -> Option<AnyElement> {
    let id = format!("gear-{place:?}-part");
    let left = nuyen_left(rules, character);
    let single = host.around.is_some() || !host.doses.is_empty();
    if single && !pick.with.is_empty() {
        return None;
    }
    let outer_gear = outer.and_then(|o| o.gear(rules));
    let built_in = |id: &str| {
        // An implanted commlink brings the sim module of the commlink in it.
        let mut picks = std::iter::once(pick).chain(outer).chain(&pick.with);
        picks.any(|p| p.gear(rules).is_some_and(|g| g.has_built_in(rules, id)))
    };
    let parts: Vec<_> = rules
        .gear
        .iter()
        .filter(|g| g.goes_into(host) && !built_in(&g.id))
        .filter(|g| outer_gear.is_none_or(|o| pick.refuses(o, g).is_none()))
        .filter(|g| g.size.is_none() || pick.armed_with(rules) == 0)
        .filter(|g| of_use_twice(g, host) || pick.with.iter().all(|p| p.id != g.id))
        .map(|gear| {
            let part = new_part(rules, gear, pick).in_grade(pick.grade);
            let price = if shares_rating(gear) {
                nuyen(part.cost(rules))
            } else {
                lowest_price(
                    gear,
                    new_pick(gear)
                        .in_grade(pick.grade)
                        .cost_in(rules, Some(pick)),
                )
            };
            let price = misfit(rules, character, &place, gear, part.rating).unwrap_or(price);
            // The weapons for a mount are too many for one list.
            let group = host.weapon_mount.map(|_| gear.category.title().to_string());
            Offer {
                group,
                ..gear_offer(rules, character, part, price, left, place.clone())
            }
        })
        .collect();
    let parts = without_limit(character, parts);
    picker(id, tr!("Add part"), parts, cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(rules: &Rules, id: &str) -> GearPick {
        new_pick(rules.gear.iter().find(|g| g.id == id).unwrap())
    }

    #[test]
    fn areas_have_the_columns_their_items_need() {
        let (rules, mut c) = rules_and_human();
        let columns = |c: &Character, area| {
            let of = Columns::of(&rules, c, area);
            (of.rating, of.quantity, of.worn)
        };
        let wifi = |c: &Character| Columns::of(&rules, c, GearArea::Electronics).wifi;
        assert_eq!(columns(&c, GearArea::Electronics), (false, false, false));
        // Glasses are worn, so bought singly, and sold by their Capacity.
        c.gear.push(pick(&rules, "vision/glasses"));
        assert_eq!(columns(&c, GearArea::Electronics), (true, false, true));
        // A scope has no Rating of its own, but its part does.
        c.gear = vec![pick(&rules, "vision/imaging-scope")];
        assert_eq!(columns(&c, GearArea::Electronics), (false, true, false));
        assert!(!wifi(&c));
        c.gear[0].with.push(pick(&rules, "vision/enhancement"));
        assert_eq!(columns(&c, GearArea::Electronics), (true, true, false));
        assert!(wifi(&c));
        assert_eq!(columns(&c, GearArea::Armor), (false, false, false));
        // Implants are bought singly, the clips in the port of a cybergun are not.
        let mut gun = pick(&rules, "cyber/hold-out");
        gun.with.push(pick(&rules, "cyber/external-clip-port"));
        c.gear = vec![gun];
        assert_eq!(columns(&c, GearArea::Implants), (false, false, false));
        c.gear[0].with[0]
            .with
            .push(pick(&rules, "accessory/spare-clip"));
        assert_eq!(columns(&c, GearArea::Implants), (false, true, false));
    }

    #[test]
    fn offers_name_price_and_availability() {
        let (rules, mut c) = rules_and_human();
        c.gear_karma = 1;
        let offers = GearArea::ALL.map(|area| offers(&rules, &c, area, 2000));
        assert_eq!(
            offers.each_ref().map(Vec::len),
            [68, 34, 115, 17, 93, 29, 41, 78]
        );
        let offers = offers.concat();
        let offer = |label: &str| offers.iter().find(|o| o.label == label).unwrap();
        let link = offer("Renraku Sensei");
        assert_eq!(link.note, "Device 3 · Avail 6 · 1,000¥");
        assert_eq!((link.affordable, link.avail), (Some(true), Some((6, 12))));
        let sin = offer("Fake SIN");
        assert_eq!(sin.note, "Avail 3F · from 2,500¥");
        assert_eq!(sin.affordable, Some(false));
        let jack = offer("Datajack");
        assert_eq!(jack.note, "Essence 0.1 · Avail 2 · 1,000¥");
        // Parts are bought on the item they go into.
        assert!(!offers.iter().any(|o| o.label == "Sim module"));
        assert!(offers.iter().all(|o| o.group.is_some()));
        // With cybereyes nothing more goes into the natural ones.
        c.gear = vec![pick(&rules, "cyber/cybereyes")];
        let offers = self::offers(&rules, &c, GearArea::Implants, 2000);
        let eyes = |o: &&Offer| o.group.as_deref() == Some("Eyeware");
        assert_eq!(offers.iter().filter(eyes).count(), 0);
    }

    #[test]
    fn items_are_bought_once_their_choices_are_made() {
        let (rules, _) = rules_and_human();
        let buy = |pick: &GearPick, text: &str| {
            finished(&rules, pick.gear(&rules).unwrap(), None, pick, text)
        };
        let mut sin = pick(&rules, "identity/fake-sin");
        sin.rating = Some(4);
        assert_eq!(buy(&sin, " "), Err(not_typed("Name")));
        let bought = buy(&sin, " Jane Doe ").unwrap();
        assert_eq!(bought, with_detail(&sin, "Jane Doe".into()));
        assert_eq!(bought.cost(&rules), 10_000);

        let mut kit = pick(&rules, "tool/kit");
        assert_eq!(buy(&kit, ""), Err(not_chosen("Skill")));
        kit.skill = Some("skill/first-aid".into());
        assert_eq!(buy(&kit, ""), Ok(kit.clone()));

        let clothing = pick(&rules, "clothing/clothing");
        let price = |text| buy(&clothing, text).map(|p| p.price);
        assert_eq!(price(""), Ok(None));
        assert_eq!(price("1500"), Ok(Some(1500)));
        assert_eq!(price("1.5"), Err(whole_nuyen().into()));
        assert!(price("999999").unwrap_err().starts_with("Costs"));
    }

    #[test]
    fn qi_foci_are_bought_once_their_power_is_complete() {
        let (rules, _) = rules_and_human();
        let gear = rules.gear.iter().find(|g| g.id == "focus/qi").unwrap();
        let mut focus = new_pick(gear);
        let buy = |pick: &GearPick, text| finished(&rules, gear, None, pick, text);
        let lowest = |id: &str| {
            let mut powers = rules.adept_powers.iter();
            lowest_power(powers.find(|p| p.id == id).unwrap())
        };
        assert_eq!(buy(&focus, ""), Err(not_chosen("Power")));
        set_power(&rules, &mut focus, lowest("adept-power/improved-ability"));
        assert_eq!(buy(&focus, ""), Err(not_chosen("Skill")));
        assert_eq!(
            effects_text(&rules, &focus),
            "Gives you Improved Ability (Skill) 1 while it is active"
        );
        focus.power.as_mut().unwrap().skill = Some("skill/blades".into());
        set_power_level(&rules, &mut focus, 2);
        assert_eq!(focus.rating, Some(4));
        assert_eq!(buy(&focus, "").as_ref(), Ok(&focus));
        assert_eq!(
            effects_text(&rules, &focus),
            "Gives you Improved Ability (Blades) 2 while it is active · +2 dice Blades"
        );
        set_power(&rules, &mut focus, lowest("adept-power/improved-sense"));
        assert_eq!(buy(&focus, ""), Err(not_typed("Name")));
        let power = buy(&focus, "Thermographic").unwrap().power.unwrap();
        assert_eq!(power.detail, Some("Thermographic".into()));
        // A name the power offers stands for its effects.
        let listed = buy(&focus, "Direction Sense").unwrap();
        assert!(effects_text(&rules, &listed).ends_with(" · +2 dice Navigation"));
        let power = pick(&rules, "focus/power");
        assert_eq!(
            effects_text(&rules, &power),
            "+1 die on every test with Magic"
        );
    }

    #[test]
    fn implants_say_what_they_do_and_when_they_do_not_fit() {
        let (rules, mut c) = rules_and_human();
        let text = |id: &str, rating| {
            let mut pick = pick(&rules, id);
            pick.rating = rating;
            effects_text(&rules, &pick)
        };
        assert_eq!(text("bio/cats-eyes", None), "Low-Light Vision");
        assert_eq!(
            text("cyber/wired-reflexes", Some(2)),
            "+2 Reaction · +2D6 Initiative dice · Doesn't work with Adrenaline pump, \
                Suprathyroid gland, Synaptic booster"
        );
        assert_eq!(
            text("bio/tailored-pheromones", Some(1))
                .matches("+1 die")
                .count(),
            1
        );
        assert!(text("bio/pain-editor", None).contains("· No wound modifiers ·"));
        let wifi = |id: &str, offline| {
            let pick = GearPick {
                offline,
                ..pick(&rules, id)
            };
            wifi_text(&rules, &pick)
        };
        assert_eq!(
            wifi("vision/enhancement", false),
            "Needs WiFi: +1 die Noticing by sight"
        );
        assert_eq!(
            wifi("cyber/wired-reflexes", true),
            "Off without WiFi: Works with Reaction enhancers, together beyond +4"
        );
        assert_eq!(
            wifi("cyber/datajack", false),
            "Needs WiFi: Noise reduction 1"
        );
        assert_eq!(wifi("cyber/tooth-compartment", false), "");
        // None falls back to the name in the code.
        for gear in rules.gear.iter().filter(|g| g.is_implant()) {
            let text = text(&gear.id, gear.ratings.map(|[min, _]| min));
            assert!(!text.contains("Id(") && !text.contains("{ "), "{text}");
        }

        let mut recorder = pick(&rules, "bio/reflex-recorder");
        let gear = recorder.gear(&rules).unwrap();
        let buy = |pick: &GearPick, text| finished(&rules, gear, None, pick, text);
        let open = effects_text(&rules, &recorder);
        assert_eq!(open, "Doesn't work with Skillwires");
        recorder.skill = Some("skill/exotic-melee-weapon".into());
        assert_eq!(buy(&recorder, ""), Err(not_typed("Name")));
        assert_eq!(buy(&recorder, "Whip").unwrap().detail, Some("Whip".into()));

        let reason = |c: &Character, id| barred(&rules, c, &pick(&rules, id));
        c.gear = vec![pick(&rules, "bio/cats-eyes"), pick(&rules, "bio/orthoskin")];
        assert_eq!(reason(&c, "bio/orthoskin").unwrap(), "Only one goes in");
        let eyes = reason(&c, "cyber/cybereyes").unwrap();
        assert_eq!(eyes, "No place beside Cat's eyes");
        assert_eq!(reason(&c, "cyber/dermal-plating"), None);
        c.qualities.push(QualityPick {
            id: "quality/sensitive-system".into(),
            ..Default::default()
        });
        let rejected = reason(&c, "bio/muscle-toner").unwrap();
        assert_eq!(rejected, "Sensitive System rejects bioware");
        assert_eq!(reason(&c, "cyber/datajack"), None);
    }

    #[test]
    fn limbs_take_some_parts_twice() {
        let (rules, _) = rules_and_human();
        let gear = |id: &str| rules.gear.iter().find(|g| g.id == id).unwrap();
        let twice = |part, host| of_use_twice(gear(part), gear(host));
        assert!(twice(
            "cyber/smuggling-compartment",
            "cyber/obvious-full-arm"
        ));
        assert!(!twice("cyber/limb-armor", "cyber/obvious-full-arm"));
        assert!(!twice("device/sim-module", "device/meta-link"));
        // A vehicle runs only those for itself.
        let (evasion, targeting) = ("software/evasion-autosoft", "software/targeting-autosoft");
        assert!(twice(evasion, "device/radio-shack-remote-controller"));
        assert!(!twice(evasion, "drone/steel-lynx") && twice(targeting, "drone/steel-lynx"));
    }

    #[test]
    fn usual_details_are_listed_with_custom() {
        let (rules, human) = rules_and_human();
        let labels = |id| {
            let items = suggestions(&rules, &human, id, |_, _| {})?;
            Some(
                items
                    .into_iter()
                    .map(|(label, _)| label)
                    .collect::<Vec<_>>(),
            )
        };
        let licences = labels("identity/fake-license").unwrap();
        assert_eq!(licences[..2], ["Custom…", "Possession of firearms"]);
        assert_eq!(licences.len(), 18);
        assert!(labels("identity/fake-sin").is_none());
        // Softs offer the knowledge skills, or the languages.
        let has = |id, name: &str| labels(id).unwrap().iter().any(|l| l == name);
        assert!(
            has("software/knowsoft", "Magical Theory") && !has("software/knowsoft", "Sperethiel")
        );
        assert!(
            has("software/linguasoft", "Sperethiel")
                && !has("software/linguasoft", "Magical Theory")
        );
        // Formulas offer the spells of their category.
        assert!(has("magic/combat-spell-formula", "Manabolt"));
        assert!(
            !has("magic/combat-spell-formula", "Heal") && has("magic/health-spell-formula", "Heal")
        );
    }

    #[test]
    fn problems_open_the_area_of_their_item() {
        let (rules, _) = rules_and_human();
        let area = |problem| gear_area_of(&rules, &problem);
        let item = |id: &str| area(Area::Item(id.into()));
        assert_eq!(item("armor/helmet"), Some(GearArea::Armor));
        assert_eq!(item("x"), Some(GearArea::General));
        assert_eq!(area(Area::Gear), None);
        assert_eq!(area(Area::Essence), Some(GearArea::Implants));
    }
}
