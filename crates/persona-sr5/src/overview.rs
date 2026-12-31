//! The character at a glance; a part's title opens the tab it is set on.

use super::*;
use std::cmp::Reverse;

/// The most rows a list has here.
const ROWS: usize = 8;
/// The labels beside the monitors and the qualities.
const LABEL: f32 = 92.0;
const BOX: f32 = 22.0;

pub(super) fn overview(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let d = character.derived(rules);
    let name = match character.name.trim() {
        "" => tr!("Unnamed"),
        name => name,
    };
    let magic = character.magic.iter();
    let magic = magic.map(|m| display_name(rules, "magic-types", &m.kind));
    let metatype = display_name(rules, "metatypes", &character.metatype);
    let about: Vec<_> = std::iter::once(metatype).chain(magic).collect();
    let title = div()
        .h_flex()
        .items_end()
        .gap_3()
        .child(heading(name.to_owned(), cx).text_2xl())
        .child(muted(about.join(" · "), cx).pb_1());
    let left = div()
        .v_flex()
        .gap_6()
        .child(condition(rules, character, &d, cx))
        .child(figures(rules, character, &d, cx))
        .child(attribute_values(rules, character, cx))
        .children(best_skills(rules, character, cx));
    let right = div()
        .v_flex()
        .gap_6()
        .children(magic_values(rules, character, cx))
        .child(weapons(rules, character, cx))
        .children(vehicles(rules, character, cx))
        .children(quality_names(rules, character, cx))
        .children(lifestyle_costs(rules, character, cx));
    div()
        .v_flex()
        .gap_5()
        .text_sm()
        .child(title)
        .child(columns(PAGE / 2.0, left, right))
}

/// A part's title, which opens its tab, and a note such as "8 of 14".
fn section(
    title: &'static str,
    about: String,
    cx: &mut Context<Persona>,
    open: fn(&mut Persona),
) -> Div {
    let icon = Icon::new(IconName::ChevronRight).xsmall();
    let label = div()
        .h_flex()
        .gap_1()
        .child(heading(title, cx).text_base())
        .child(icon.text_color(cx.theme().muted_foreground));
    let button = Button::new(title)
        .ghost()
        .small()
        .px_1()
        .accessibility_label(title)
        .child(label)
        .on_click(cx.listener(move |this, _, _, cx| {
            open(this);
            cx.notify();
        }));
    // The title, not its button's edge, is in line with what is below.
    let head = div().h_flex().gap_2().ml_neg_1().child(button);
    div().v_flex().gap_1().child(head.child(note(about, cx)))
}

/// "8 of 14" when not all are shown.
fn shown_of(all: usize) -> String {
    if all > ROWS {
        tr!("{shown} of {all}", shown = ROWS, all)
    } else {
        String::new()
    }
}

/// A box of a condition monitor, by what filling it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum WoundBox {
    /// Never counts for wound modifiers.
    Ignored,
    Counted,
    /// The wound modifier becomes this.
    Step(u8),
}

pub(super) fn wound_boxes(count: u8, d: &Derived) -> Vec<WoundBox> {
    let ignored = d.wound_boxes_ignored;
    let interval = d.wound_interval.max(1);
    let filling = |n: u8| match n {
        _ if d.no_wound_modifiers => WoundBox::Counted,
        _ if n <= ignored => WoundBox::Ignored,
        _ if (n - ignored).is_multiple_of(interval) => WoundBox::Step((n - ignored) / interval),
        _ => WoundBox::Counted,
    };
    (1..=count).map(filling).collect()
}

/// The monitors as rows of boxes, and what they do to the character's tests.
fn condition(rules: &Rules, character: &Character, d: &Derived, cx: &mut Context<Persona>) -> Div {
    let row = |label: &'static str, value: Value, boxes: Vec<WoundBox>| {
        let of = Breakdown::value(rules, label.into(), value.total().to_string(), &value);
        div()
            .h_flex()
            .gap_3()
            .child(muted(label, cx).flex_none().w(px(LABEL)))
            .child(box_row(boxes, cx))
            .child(of.button(format!("overview-{label}"), cx))
    };
    let monitor = |label, attribute| {
        let value = character.monitor(rules, attribute);
        let boxes = wound_boxes(value.total(), d);
        row(label, value, boxes)
    };
    let plain = |label, value: Value| {
        let boxes = vec![WoundBox::Counted; value.total().into()];
        row(label, value, boxes)
    };
    // One pool for both monitors, used up as damage comes in.
    let shared = character.stat_value(rules, Stat::WoundBoxesShared);
    let shared = (shared.total() > 0).then(|| plain(tr!("Compensators"), shared));
    let rows = [
        monitor(tr!("Physical"), Attribute::Body),
        plain(tr!("Overflow"), character.overflow(rules)),
        monitor(tr!("Stun"), Attribute::Willpower),
    ];
    let wounds = muted(format!("{}: {}", tr!("Wound modifier"), wound_text(d)), cx).text_xs();
    section(tr!("Condition"), String::new(), cx, |this| {
        this.tab = Tab::Attributes
    })
    .gap_2()
    .children(rows)
    .children(shared)
    .child(wounds)
}

/// Boxes that shrink to fit, a gap after each wound modifier; dashed ones don't count.
/// None is filled, that would read as damage taken.
fn box_row(boxes: Vec<WoundBox>, cx: &App) -> Div {
    let theme = cx.theme();
    let boxes = boxes.into_iter().map(|kind| {
        let shape = div()
            .h_flex()
            .justify_center()
            .flex_1()
            .min_w_0()
            .max_w(px(BOX))
            .h(px(BOX))
            .border_1()
            .border_color(theme.border)
            .text_xs();
        match kind {
            WoundBox::Ignored => shape.border_dashed().border_color(theme.muted_foreground),
            WoundBox::Counted => shape,
            WoundBox::Step(by) => shape
                .mr_1p5()
                .border_color(theme.muted_foreground)
                .child(format!("-{by}")),
        }
    });
    let row = div().h_flex().flex_1().min_w_0().gap(px(3.0));
    row.children(boxes)
}

/// The numbers asked for most.
fn figures(rules: &Rules, character: &Character, d: &Derived, cx: &App) -> Div {
    let of = |label: &'static str, total: String, value: Value| {
        let of = Breakdown::value(rules, label.into(), total, &value);
        (label, of.figure(format!("overview-{label}"), cx))
    };
    let limit = |label, limit| {
        let value = character.limit(rules, limit);
        of(label, value.total().to_string(), value)
    };
    let essence = character.essence(rules).to_string();
    let figures = [
        of(
            tr!("Initiative"),
            initiative_text(&d.initiative),
            character.initiative(rules),
        ),
        of(tr!("Armor"), armor_text(d), character.armor(rules)),
        (tr!("Essence"), figure(essence, cx).into_any_element()),
        limit(tr!("Physical limit"), Limit::Physical),
        limit(tr!("Mental limit"), Limit::Mental),
        limit(tr!("Social limit"), Limit::Social),
    ];
    let cells = figures.map(|(label, number)| {
        // The number's button is as wide as the number.
        let number = div().h_flex().child(number);
        div()
            .v_flex()
            .w(relative(1.0 / 3.0))
            .child(muted(label, cx).text_xs())
            .child(number)
    });
    div().h_flex().flex_wrap().gap_y_3().children(cells)
}

/// "AGI 3 (5)", augmented in brackets.
fn attribute_values(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let special = [Attribute::Magic, Attribute::Resonance];
    let shown = NATURAL.into_iter().chain(special);
    let shown = shown.filter(|a| character.attributes.contains_key(a));
    let cells = shown.map(|attribute| {
        let (natural, augmented) = (
            character.natural(rules, attribute),
            character.attribute(rules, attribute),
        );
        div()
            .h_flex()
            .w(relative(0.25))
            .gap_2()
            .child(muted(abbreviation(attribute), cx).w(px(36.0)))
            .child(
                div()
                    .font_semibold()
                    .child(bracketed(natural.into(), augmented.into())),
            )
    });
    let cells: Vec<_> = cells.collect();
    section(tr!("Attributes"), String::new(), cx, |this| {
        this.tab = Tab::Attributes
    })
    .child(div().h_flex().flex_wrap().gap_y_1().children(cells))
}

/// The trained skills with the most dice.
fn best_skills(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let skills = trained_pools(rules, character);
    if skills.is_empty() {
        return None;
    }
    let about = shown_of(skills.len());
    let rows = skills.into_iter().take(ROWS).map(|(name, pool)| {
        let of = Breakdown::pool(rules, name.clone(), &pool);
        let dice = of.button(format!("overview-{name}"), cx);
        line(name, dice, false, cx)
    });
    let rows: Vec<_> = rows.collect();
    let section = section(tr!("Best skills"), about, cx, |this| {
        this.tab = Tab::Skills;
        this.skills.knowledge = false;
    });
    Some(section.child(div().v_flex().children(rows)))
}

/// The trained active skills that can be rolled, most dice first, then by name.
fn trained_pools<'a>(rules: &'a Rules, character: &'a Character) -> Vec<(String, DicePool<'a>)> {
    let pools = skill_pools(rules, character).filter(|s| s.trained);
    let mut pools: Vec<_> = pools.map(|s| (s.name, s.pool)).collect();
    pools.sort_by_cached_key(|(name, pool)| (Reverse(pool.total()), sort_key(name)));
    pools
}

/// The tradition and the dice against Drain or Fading.
fn magic_values(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let tradition = character.tradition(rules);
    let tradition = tradition.map(|t| display_name(rules, "traditions", &t.id));
    let tradition = tradition.map(|name| line(tr!("Tradition").into(), name, false, cx));
    let drain = test_pools(rules, character, character.drain_tests(rules));
    let drain = drain.map(|(label, pool)| {
        let of = Breakdown::pool(rules, label.clone(), &pool);
        let dice = of.button(format!("overview-{label}"), cx);
        line(label, dice, false, cx)
    });
    let rows: Vec<_> = tradition.into_iter().chain(drain).collect();
    let (title, open): (_, fn(&mut Persona)) = match character.magic_attribute(rules) {
        Some(Attribute::Resonance) => (tr!("Resonance"), |this| this.tab = Tab::Resonance),
        _ => (tr!("Magic"), |this| this.tab = Tab::Magic),
    };
    (!rows.is_empty())
        .then(|| section(title, String::new(), cx, open).child(div().v_flex().children(rows)))
}

fn weapons(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Div {
    let picks = by_name(character.weapons(rules), |(p, ..)| item_label(rules, p));
    let ways = |id: String, texts: Vec<AttackText>, cx: &App| {
        let rows = texts.into_iter().enumerate();
        let rows = rows.map(|(i, mut text)| {
            // Room for one line, unlike in the shop.
            text.lines = vec![text.lines.join(" · ")];
            attack_row(rules, format!("overview-{id}-{i}"), text, cx)
        });
        rows.collect::<Vec<_>>()
    };
    let unarmed = ruled_row(cx).py_1().child(
        div()
            .v_flex()
            .flex_1()
            .min_w_0()
            .child(tr!("Unarmed"))
            .children(ways("unarmed".into(), unarmed_texts(rules, character), cx)),
    );
    let rows = picks
        .iter()
        .take(ROWS)
        .enumerate()
        .map(|(i, (pick, _, host))| {
            let texts = weapon_texts(rules, character, pick, *host);
            let carrier = character.carrier(rules, pick, *host);
            let on = carrier.filter(|v| !std::ptr::eq(*v, *pick));
            let on = on.map_or(String::new(), |v| {
                tr!(" on {vehicle}", vehicle = gear_label(rules, v))
            });
            ruled_row(cx).py_1().child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(format!("{}{on}", gear_label(rules, pick)))
                    .children(ways(format!("weapon-{i}"), texts, cx)),
            )
        });
    let itemless = itemless_ways(rules, character)
        .enumerate()
        .map(|(i, (name, way))| {
            let texts = ways(format!("power-{i}"), vec![way_text(way)], cx);
            ruled_row(cx).py_1().child(
                div()
                    .v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(name)
                    .children(texts),
            )
        });
    let rows: Vec<_> = rows.chain(itemless).chain([unarmed]).collect();
    let section = section(tr!("Weapons"), shown_of(picks.len()), cx, |this| {
        this.tab = Tab::Gear;
        this.gear_area = GearArea::Weapons;
    });
    section.child(div().v_flex().children(rows))
}

fn vehicles(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let picks = character.vehicles(rules).map(|(pick, _)| pick);
    let picks = by_name(picks, |pick| item_label(rules, pick));
    if picks.is_empty() {
        return None;
    }
    let rows = picks.iter().take(ROWS).enumerate().map(|(i, pick)| {
        let name = match pick.quantity {
            1 => gear_label(rules, pick),
            n => format!("{} × {n}", gear_label(rules, pick)),
        };
        let values = vehicle_text(rules, character, pick).into_iter();
        let values = values.chain(driver_defense_text(rules, character, pick));
        let values = values
            .enumerate()
            .map(|(n, text)| attack_row(rules, format!("overview-vehicle-{i}-{n}"), text, cx));
        let weapons = character.mounted_weapons(rules, pick);
        // Its own ones are not in a mount.
        let weapons = weapons.filter(|(weapon, ..)| !std::ptr::eq(*weapon, *pick));
        let weapons: Vec<_> = weapons.map(|(w, ..)| gear_label(rules, w)).collect();
        let weapons = (!weapons.is_empty())
            .then(|| note(tr!("Weapons: {names}", names = weapons.join(", ")), cx));
        let row = div().v_flex().flex_1().min_w_0().child(name);
        ruled_row(cx)
            .py_1()
            .child(row.children(values).children(weapons))
    });
    let rows: Vec<_> = rows.collect();
    let section = section(
        tr!("Vehicles and drones"),
        shown_of(picks.len()),
        cx,
        |this| {
            this.tab = Tab::Gear;
            this.gear_area = GearArea::Vehicles;
        },
    );
    Some(section.child(div().v_flex().children(rows)))
}

fn lifestyle_costs(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let costs = character.lifestyle_costs(rules);
    let picks = character.lifestyles.iter().zip(&costs);
    let rows = picks.map(|(pick, cost)| {
        line(
            lifestyle_label(rules, pick),
            paid_text(pick, cost),
            false,
            cx,
        )
    });
    let upkeep = upkeep(rules, character).into_iter();
    let upkeep = upkeep.map(|(label, cost)| line(label, nuyen(cost), false, cx));
    let income = income(rules, character).into_iter();
    let income = income.map(|(label, n)| line(label, n, false, cx));
    let rows: Vec<_> = rows.chain(upkeep).chain(income).collect();
    (!rows.is_empty()).then(|| {
        section(tr!("Lifestyle"), String::new(), cx, |this| {
            this.tab = Tab::Lifestyle
        })
        .child(div().v_flex().children(rows))
    })
}

fn quality_names(rules: &Rules, character: &Character, cx: &mut Context<Persona>) -> Option<Div> {
    let picked = character.qualities.iter();
    let picked = picked.map(|p| (p.id.as_str(), source_label(rules, Source::Quality(p))));
    let granted = character.granted_qualities(rules).into_iter();
    let granted = granted.map(|g| (g.id, display_name(rules, "qualities", g.id)));
    let named = by_name(picked.chain(granted), |(_, name)| name.clone());
    let kinds = [
        (tr!("Positive"), QualityKind::Positive),
        (tr!("Negative"), QualityKind::Negative),
    ];
    let rows = kinds.into_iter().filter_map(|(label, kind)| {
        let is_kind = |id: &str| rules.qualities.iter().any(|q| q.id == id && q.kind == kind);
        let names = named.iter().filter(|(id, _)| is_kind(id));
        let names: Vec<_> = names.map(|(_, name)| name.as_str()).collect();
        (!names.is_empty()).then(|| {
            div()
                .h_flex()
                .items_start()
                .gap_3()
                .child(muted(label, cx).flex_none().w(px(LABEL)))
                .child(div().flex_1().min_w_0().child(names.join(", ")))
        })
    });
    let rows: Vec<_> = rows.collect();
    (!rows.is_empty()).then(|| {
        section(tr!("Qualities"), String::new(), cx, |this| {
            this.tab = Tab::Qualities
        })
        .children(rows)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boxes_follow_what_changes_wound_modifiers() {
        let (rules, human) = rules_and_human();
        let boxes = |picks: &str| {
            let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
            c.attributes = NATURAL.map(|a| (a, 3)).into();
            let d = c.derived(&rules);
            let boxes = wound_boxes(10, &d).into_iter().map(|b| match b {
                WoundBox::Ignored => 'i',
                WoundBox::Counted => '.',
                WoundBox::Step(by) => (b'0' + by) as char,
            });
            (boxes.collect::<String>(), wound_text(&d))
        };
        let quality = |id: &str| format!("[[quality]]\nid = \"{id}\"\n");
        let rated = |id: &str| format!("[[gear]]\nid = \"{id}\"\nrating = 4\n");
        let tolerant = quality("quality/high-pain-tolerance") + "rating = 2\n";
        let compensators = rated("bio/damage-compensators");
        let editor = "[[gear]]\nid = \"bio/pain-editor\"\n";
        let split = "4 ignored on either monitor or split";
        for (picks, shown, text) in [
            (String::new(), "..1..2..3.", "-1 per 3 boxes".to_owned()),
            (
                quality("quality/low-pain-tolerance"),
                ".1.2.3.4.5",
                "-1 per 2 boxes".into(),
            ),
            // "The -1 would kick in when the character takes her fifth box."
            (
                tolerant.clone(),
                "ii..1..2..",
                "-1 per 3 boxes, 2 ignored".into(),
            ),
            (
                compensators.clone(),
                "..1..2..3.",
                format!("-1 per 3 boxes, {split}"),
            ),
            (editor.into(), "..........", "none".into()),
        ] {
            assert_eq!(boxes(&picks), (shown.to_owned(), text), "{picks}");
        }
    }

    #[test]
    fn best_skills_come_first() {
        let (rules, human) = rules_and_human();
        let picks = "[[skill]]\nid = \"skill/pistols\"\nrating = 2\n\
            [[skill]]\nid = \"skill/con\"\nrating = 5\n[[skill]]\nid = \"skill/clubs\"\nrating = 2\n";
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        let pools = trained_pools(&rules, &c);
        let shown: Vec<_> = pools.iter().map(|(n, p)| (n.as_str(), p.total())).collect();
        assert_eq!(shown, [("Con", 8), ("Clubs", 5), ("Pistols", 5)]);
    }

    #[test]
    fn a_character_with_errors_is_still_summed_up() {
        let (rules, human) = rules_and_human();
        let picks = "[[gear]]\nid = \"x\"\n[[quality]]\nid = \"x\"\n\
            [[skill]]\nid = \"x\"\nrating = 2\n[magic]\ntype = \"x\"\ntradition = \"x\"\n";
        let mut c = Character::from_toml(&(human.to_toml().unwrap() + picks)).unwrap();
        c.metatype = "x".into();
        c.attributes = NATURAL.map(|a| (a, 3)).into();
        assert!(!c.check(&rules).is_empty());
        assert_eq!(c.derived(&rules).physical_monitor, 10);
        assert_eq!(trained_pools(&rules, &c).len(), 0);
    }
}
