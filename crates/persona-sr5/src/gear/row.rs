//! The row of one item in the lists of the Gear tab.

use super::*;

/// An item with what its row asks about it.
struct Row<'a> {
    rules: &'a Rules,
    character: &'a Character,
    /// In the grade of what it is in.
    pick: &'a GearPick,
    /// Without its parts: these have prices, and may have Essence, of their own.
    alone: GearPick,
    gear: Option<&'a Gear>,
    place: &'a Place,
    host: Option<&'a GearPick>,
    /// The Capacity its host has left; `None` when it needs none.
    room: Option<u32>,
    id: String,
}

/// Name, what limits it, its choices, price and Remove.
pub(super) fn row(
    rules: &Rules,
    character: &Character,
    columns: Columns,
    pick: &GearPick,
    place: &Place,
    cx: &mut Context<Persona>,
) -> Div {
    // Parts have the grade of what they are in.
    let pick = &pick.in_grade(character.gear[place[0]].grade);
    let host_place = &place[..place.len() - 1];
    let row = Row {
        rules,
        character,
        pick,
        alone: GearPick {
            with: Vec::new(),
            ..pick.clone()
        },
        gear: pick.gear(rules),
        place,
        host: pick_at(&character.gear, host_place),
        room: room(rules, &character.gear, host_place),
        id: format!("gear-{place:?}"),
    };
    // In a narrow window the choices go below the name.
    let left = div()
        .h_flex()
        .flex_wrap()
        .flex_1()
        .min_w_0()
        .gap_x_2()
        .gap_y_1()
        .child(row.name(cx))
        .child(row.choices(cx));
    let mut cells = ruled_row(cx).gap_2().py_1().child(left);
    // Columns of their own from here on, so that they stay in place in a row without one.
    if columns.rating {
        let [title, steps] = row.rating(cx);
        cells = cells.child(title).child(steps);
    }
    if columns.quantity {
        cells = cells.child(row.quantity(cx));
    }
    if columns.worn {
        let switch = row.worn(cx).or_else(|| row.console(cx));
        cells = cells.child(switch_cell(switch));
    }
    if columns.wifi {
        cells = cells.child(switch_cell(row.wifi(cx)));
    }
    cells.child(row.price(cx)).child(row.remove(cx))
}

impl Row<'_> {
    /// What it is and the gauges of what fits into it.
    fn name(&self, cx: &App) -> Div {
        let gear = self.gear;
        let (rules, character, pick) = (self.rules, self.character, self.pick);
        let excess = character.gear_excess(rules, pick);
        let bad = excess.is_some();
        let essence = self
            .room
            .is_none()
            .then(|| character.essence_cost(rules, &self.alone));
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
            with_tooltip(self.id("-capacity"), used_by, gauge)
        });
        let mounts = gear.and_then(|g| mount_boxes(rules, &self.id, g, pick, cx));
        let weapon_mounts = pick.weapon_mounts(rules).filter(|(_, max)| *max > 0);
        let weapon_mounts = weapon_mounts.map(|slots| {
            let about = tr!("Weapon mounts. A heavy one counts as two.");
            self.slots("weapon-mounts", tr!("Mounts"), about, slots, cx)
        });
        let modified = (!pick.modifications.is_empty()).then(|| {
            let slots = (
                pick.modification_points(),
                character.modification_points(rules),
            );
            let about = tr!("Points for special modifications. Damage counts as two.");
            self.slots("modified", tr!("Modified"), about, slots, cx)
        });
        let sharing = pick.sharing(rules).map(|slots| {
            let about = tr!(
                "Autosofts the slaves of the console use, unless they run anything of their own"
            );
            self.slots("sharing", tr!("Sharing"), about, slots, cx)
        });
        let programs = pick.program_slots(rules).map(|slots| {
            let about = match gear.is_some_and(|g| g.is_console() || g.has_pilot()) {
                true => tr!("Programs that run at the same time, autosofts too"),
                false => tr!("Programs that run at the same time"),
            };
            self.slots("programs", tr!("Programs"), about, slots, cx)
        });
        // These have their own buttons.
        let asks = gear.is_some_and(|g| asks_model(g, self.host.and_then(|h| h.gear(rules))));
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
        div()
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
            .children(gauge)
    }

    /// A gauge with its title.
    fn slots(
        &self,
        key: &str,
        title: &str,
        about: &'static str,
        (used, max): (u32, u32),
        cx: &App,
    ) -> impl IntoElement + use<> {
        let gauge = capacity_gauge(used, max, cx);
        let title = note(title.to_owned(), cx);
        let gauge = div().h_flex().gap_2().child(title).child(gauge);
        with_tooltip(self.id(&format!("-{key}")), about, gauge)
    }

    /// The id of something in the row.
    fn id(&self, what: &str) -> String {
        format!("{}{what}", self.id)
    }

    fn choices(&self, cx: &mut Context<Persona>) -> Div {
        let choices = [
            self.detail(cx),
            self.side(cx),
            self.exotic_skill(cx),
            self.grip(cx),
        ];
        let choices = choices.into_iter().flatten();
        let choices = choices.chain(self.loaded(cx));
        let more = [
            self.taken(cx),
            self.modifications(cx),
            self.class(cx),
            self.spells(cx),
            self.spirit(cx),
            self.model(cx),
            self.slaved(cx),
            self.burned(cx),
            self.bonded(cx),
            self.grade(cx),
            self.parts(cx),
        ];
        let choices = choices.chain(more.into_iter().flatten());
        div()
            .h_flex()
            .flex_wrap()
            .ml_auto()
            .gap_2()
            .children(choices)
    }

    fn detail(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        if !self.pick.names_detail(self.rules) {
            return None;
        }
        let detail = gear_detail(self.rules, self.pick).unwrap_or(tr!("Choose…").into());
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, detail: Picked| {
            edit_at(c, &place, |p| p.detail = Some(detail))
        };
        let title = tr!(
            "{item}: name",
            item = display_name(self.rules, Category::Gear, &self.pick.id)
        );
        let items = detail_items(
            title,
            gear_details(self.rules, self.character, self.pick),
            set,
        );
        Some(detail_button(self.id("-detail"), detail, items, cx))
    }

    fn side(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        let limb = gear.limb.filter(|l| l.place.is_sided())?;
        let i = self.place[0];
        let set = move |r: &Rules, c: &mut Character, side| set_side(r, c, i, side);
        let button = self.id("-side");
        let title = self.pick.side.map_or(tr!("Choose…").into(), side_title);
        Some(select(
            button,
            title,
            sides(self.character, self.rules, limb.place),
            cx,
            set,
        ))
    }

    fn exotic_skill(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        // What a vehicle carries is fired with Gunnery.
        let by_vehicle = self
            .character
            .carrier(self.rules, self.pick, self.host)
            .is_some();
        let exotic = exotic_skills(self.rules, self.character, gear);
        if by_vehicle || exotic.is_empty() {
            return None;
        }
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, detail| {
            edit_at(c, &place, |p| p.detail = Some(detail))
        };
        let title = exotic_title(self.rules, self.character, self.pick);
        Some(select(self.id("-exotic"), title, exotic, cx, set))
    }

    fn grip(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        let grips =
            self.character
                .grips(self.rules, gear, self.host.and_then(|h| h.gear(self.rules)));
        if grips.is_empty() {
            return None;
        }
        let place = self.place.clone();
        let set = move |r: &Rules, c: &mut Character, hand| set_hand(r, c, &place, hand);
        let hand = self.character.grip(self.rules, self.pick, gear);
        let options = grips.iter().map(|g| (grip_title(*g).to_owned(), *g));
        let button = self.id("-hand");
        let title = grip_title(hand).to_owned();
        Some(select(button, title, options.collect(), cx, set))
    }

    /// What is loaded, for each way to fire it.
    fn loaded(&self, cx: &mut Context<Persona>) -> Vec<AnyElement> {
        let mut choices = Vec::new();
        let Some(gear) = self.gear else {
            return choices;
        };
        for (way, weapon) in gear.weapons.iter().enumerate() {
            let ammo = self.character.ammo_for(self.rules, weapon);
            // Ways that fire the same share what is loaded.
            let shown = gear.weapons[..way].iter().any(|w| w.fires == weapon.fires);
            if ammo.is_empty() || shown {
                continue;
            }
            let place = self.place.clone();
            let set = move |r: &Rules, c: &mut Character, ammo| set_loaded(r, c, &place, way, ammo);
            let name = |a: &GearPick| ammo_label(self.rules, a);
            let loaded = self.character.loaded(self.rules, self.pick, weapon);
            let title = loaded.map_or(tr!("Load…").to_owned(), name);
            let kinds = ammo
                .iter()
                .map(|a| (name(a), Some(Loaded::with(self.rules, a))));
            let options = std::iter::once((tr!("Nothing loaded").to_owned(), None)).chain(kinds);
            let button = self.id(&format!("-load-{way}"));
            choices.push(select(button, title, options.collect(), cx, set));
        }
        choices
    }

    fn taken(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        let drug = gear.drug.as_ref()?;
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, taken| set_taken(c, &place, taken);
        let title = phase_title(self.pick.taken).to_owned();
        Some(select(self.id("-taken"), title, phases(drug), cx, set))
    }

    fn modifications(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        modify_menu(
            self.rules,
            self.character,
            self.pick,
            self.place.clone(),
            cx,
        )
    }

    fn class(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        if gear.classes.is_empty() {
            return None;
        }
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, class| {
            edit_at(c, &place, |p| p.class = Some(class))
        };
        let title = self.pick.class.map_or(tr!("Choose…"), GearCategory::title);
        let button = self.id("-class");
        Some(select(button, title.into(), classes(gear), cx, set))
    }

    fn spells(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        if gear.choice != Some(GearChoice::SpellCategory) {
            return None;
        }
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, spells| {
            edit_at(c, &place, |p| p.spells = Some(spells))
        };
        let title = self.pick.spells.map_or(tr!("Choose…").into(), spells_title);
        let button = self.id("-spells");
        Some(select(button, title, spell_categories(), cx, set))
    }

    fn spirit(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        if gear.choice != Some(GearChoice::Spirit) {
            return None;
        }
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, spirit| {
            edit_at(c, &place, |p| p.spirit = Some(spirit))
        };
        let title = spirit_title(self.rules, self.pick);
        let button = self.id("-spirit");
        let spirits = spirits(self.rules, self.character);
        Some(select(button, title, spirits, cx, set))
    }

    fn model(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        if self.pick.factory || !asks_model(gear, self.host.and_then(|h| h.gear(self.rules))) {
            return None;
        }
        let place = self.place.clone();
        let set = move |_: &Rules, c: &mut Character, model| {
            edit_at(c, &place, |p| p.model = Some(model))
        };
        let title = model_title(self.rules, self.pick);
        let models = models(self.rules, self.character, gear);
        Some(select(self.id("-model"), title, models, cx, set))
    }

    /// Also without a console, so that it can be cleared.
    /// The Matrix tab has the rest of the devices.
    fn slaved(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        let master = self.character.possible_master(self.rules, self.pick);
        if gear.vehicle.is_none() || self.host.is_some() || !(self.pick.slaved || master.is_some())
        {
            return None;
        }
        let i = self.place[0];
        let stopped = slaving_stopped_by(self.rules, self.character, i);
        let on = checkbox(self.id("-slaved"), self.pick.slaved, cx, move |_, c, on| {
            c.gear[i].slaved = on;
        });
        let on = on
            .label(capitalized(tr!("Slaved")))
            .disabled(stopped.is_some());
        let master = master.and_then(|m| m.gear(self.rules)).map(master_title);
        let about = slave_text(master.unwrap_or(tr!("rigger console")));
        let about = stopped.map_or(about, |why| capitalized(&why));
        Some(with_tooltip(self.id("-slaved-about"), about, on).into_any_element())
    }

    fn burned(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        self.gear?;
        if !self.pick.is_fake_sin() && !self.pick.burned {
            return None;
        }
        let place = self.place.clone();
        let on = checkbox(self.id("-burned"), self.pick.burned, cx, move |_, c, on| {
            edit_at(c, &place, |p| p.burned = on);
        });
        let about = tr!("Found out in a check: every further use fails, at least in that country");
        let on = on.label(tr!("Burned"));
        Some(with_tooltip(self.id("-burned-about"), about, on).into_any_element())
    }

    /// Shown while bonded too, so that a problem can be cleared.
    fn bonded(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        if !gear.is_focus() || !(self.pick.bonded || self.character.foci(self.rules).magic > 0) {
            return None;
        }
        let place = self.place.clone();
        let title = tr!(
            "Bonded · {karma} Karma",
            karma = self.character.bonding_karma(self.rules, self.pick)
        );
        let id = self.id("-bonded");
        let on = toggle(id, self.pick.bonded, cx, move |this, window, cx, on| {
            let place = place.clone();
            let bond = move |_: &Rules, c: &mut Character| {
                edit_at(c, &place, |p| p.bonded = on);
            };
            let free = if on { Free::Never } else { Free::Lost };
            played_action(free, bond)(this, window, cx)
        });
        Some(on.label(title).into_any_element())
    }

    fn grade(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        let menu = gear.is_implant() && self.host.is_none();
        menu.then(|| {
            grade_menu(
                self.rules,
                self.character,
                self.pick,
                self.place.clone(),
                cx,
            )
            .into_any_element()
        })
    }

    fn parts(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let gear = self.gear?;
        add_part(
            self.rules,
            self.character,
            gear,
            self.pick,
            self.host,
            self.place.clone(),
            cx,
        )
    }

    /// What the number is called, where it isn't a Rating, and its stepper.
    fn rating(&self, cx: &mut Context<Persona>) -> [Div; 2] {
        let mut title = cell(RATING_NOTE).flex_none().h_flex().justify_end();
        let mut steps = cell(STEPPER).flex_none();
        let rated = self.gear.filter(|_| !self.pick.factory);
        if let Some((gear, [min, max])) = rated.and_then(|g| Some((g, own_ratings(g)?))) {
            let place = self.place.clone();
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, &place, |p| set_rating(rules, p, n));
            };
            // Never below what it has.
            let held = gear.slots_at(self.pick.rating);
            let max = rating_max(self.rules, gear, [min, max], self.host, self.room, held);
            let rating = self.pick.rating.unwrap_or(0);
            // The column title says "Rating".
            let own = rating_title(gear);
            if own != tr!("Rating") {
                title = title.child(note(own.into(), cx));
            }
            let range = near(rating, [min, max]);
            steps = steps.child(asking_stepper(self.id("-rating"), rating, range, cx, set));
        } else if let Some((level, range)) = power_levels(self.rules, self.pick) {
            let place = self.place.clone();
            let set = move |rules: &Rules, c: &mut Character, n| {
                edit_at(c, &place, |p| set_power_level(rules, p, n));
            };
            title = title.child(note(tr!("Level").into(), cx));
            let range = near(level, range);
            steps = steps.child(asking_stepper(self.id("-level"), level, range, cx, set));
        }
        if let Some(rating) = self.pick.rating.filter(|_| self.pick.factory) {
            steps = steps.h_flex().justify_center().child(rating.to_string());
        }
        [title, steps]
    }

    fn quantity(&self, cx: &mut Context<Persona>) -> Div {
        let mut steps = cell(STEPPER).flex_none();
        // More than one can always be lowered.
        let several = self.pick.quantity != 1 || takes_quantity(self.rules, self.pick, self.host);
        if several && shows_quantity(self.gear, self.pick) {
            let place = self.place.clone();
            let set = move |_: &Rules, c: &mut Character, n| edit_at(c, &place, |p| p.quantity = n);
            let range = near(self.pick.quantity, [1, u8::MAX]);
            steps = steps.child(asking_stepper(
                self.id("-quantity"),
                self.pick.quantity,
                range,
                cx,
                set,
            ));
        }
        steps
    }

    fn worn(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        let worn = self.gear.filter(|_| switched(self.rules, self.pick));
        // By itself it runs on nothing.
        let worn = worn.filter(|g| self.host.is_some() || !g.runs_in_host());
        worn.map(|gear| {
            let place = self.place.clone();
            let stopped = stopped_by(self.rules, self.character, &place);
            let on = checkbox(self.id("-worn"), !self.pick.stowed, cx, move |r, c, on| {
                switch(r, c, &place, on)
            })
            .disabled(stopped.is_some());
            let title = GearArea::of(gear.category).switch_title();
            let title = stopped.map_or(title.to_owned(), |why| capitalized(&why));
            with_tooltip(self.id("-worn-about"), title, on).into_any_element()
        })
    }

    fn console(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        offers_console(self.rules, self.character, self.pick).then(|| {
            let i = self.place[0];
            let used = self.character.console(self.rules);
            let used = used.is_some_and(|used| std::ptr::eq(used, &self.character.gear[i]));
            let on = checkbox(self.id("-console"), used, cx, move |_, c, _| {
                use_console(c, i);
            });
            let about = match used {
                true => tr!("In use. Choose another console to use that instead."),
                false => tr!("Slaves and what they share go by the console in use"),
            };
            with_tooltip(
                self.id("-console-about"),
                about.to_owned(),
                on.disabled(used),
            )
            .into_any_element()
        })
    }

    fn wifi(&self, cx: &mut Context<Persona>) -> Option<AnyElement> {
        self.gear.filter(|g| g.has_wifi_switch()).map(|_| {
            let place = self.place.clone();
            let on = checkbox(self.id("-wifi"), !self.pick.offline, cx, move |r, c, on| {
                switch_wifi(r, c, &place, on)
            });
            with_tooltip(self.id("-wifi-about"), tr!("WiFi"), on).into_any_element()
        })
    }

    fn price(&self, cx: &mut Context<Persona>) -> Div {
        let price = nuyen(self.character.cost_of(self.rules, &self.alone, self.host));
        let paid = cell(PRICE).flex_none().h_flex().justify_end();
        if let Some((gear, max)) = self.gear.and_then(|g| Some((g, g.max_cost?))) {
            let place = self.place.clone();
            let range = [gear.cost_at(self.pick.rating), max]
                .map(nuyen)
                .join(tr!(" to "));
            let title = tr!(
                "{item}: price for one, {range}",
                item = gear_label(self.rules, self.pick),
                range
            );
            let button = Button::new(SharedString::from(self.id("-price")));
            let button = button.label(price).small().compact();
            paid.child(button.on_click(cx.listener(move |_, _, window, cx| {
                let place = place.clone();
                ask_nuyen(title.clone(), window, cx, move |r, c, price| {
                    set_price(r, c, &place, price)
                })
            })))
        } else if self.pick.factory {
            paid.child(note(tr!("Included").into(), cx))
        } else {
            paid.child(price)
        }
    }

    fn remove(&self, cx: &mut Context<Persona>) -> Div {
        let remove = (!self.pick.factory).then(|| {
            let place = self.place.clone();
            let remove = rules_action(move |_, c| remove(c, &place));
            remove_button(self.id("-remove"), cx, move |this, window, cx| {
                remove(this, window, cx)
            })
        });
        cell(REMOVE).flex_none().children(remove)
    }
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
