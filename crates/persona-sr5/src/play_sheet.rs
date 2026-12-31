//! The character on paper: a PDF to print or to have on a tablet at the table.
//!
//! `sheet` is what there is to show; how it looks is up to the layout in `data/play-sheet`.

use super::*;
use gpui_component::checkbox::Checkbox;
use gpui_component::spinner::Spinner;
use persona_sr5_core::language::translated;
use persona_sr5_core::rules::CardSection;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;

mod archetype;
#[cfg(test)]
mod contrast;
mod gear;
mod matrix;
mod profile;
mod rule_cards;
mod sheet;
mod spirits;
mod sprites;
use sheet::Sheet;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Paper {
    #[default]
    A4,
    Letter,
    Legal,
}

impl Paper {
    pub(super) const ALL: [Paper; 3] = [Paper::A4, Paper::Letter, Paper::Legal];

    pub(super) fn choices() -> Vec<(Paper, SharedString)> {
        Self::ALL.map(|p| (p, format!("{p:?}").into())).into()
    }

    /// In points.
    fn size(self) -> (f32, f32) {
        match self {
            Paper::A4 => (595.0, 842.0),
            Paper::Letter => (612.0, 792.0),
            Paper::Legal => (612.0, 1008.0),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Look {
    #[default]
    Day,
    Night,
    /// Only grays, for e-paper and printers without colors.
    Ink,
}

impl Look {
    pub(super) fn choices() -> Vec<(Look, SharedString)> {
        vec![
            (Look::Day, tr!("Day").into()),
            (Look::Night, tr!("Night").into()),
            (Look::Ink, tr!("Grayscale").into()),
        ]
    }
}

/// What is asked for each print.
#[derive(Debug, Clone, Copy)]
struct PrintChoice {
    language: Language,
    paper: Paper,
    look: Look,
    archetype: &'static str,
    how_to_roll: bool,
    called_shots: bool,
}

/// What the layout is given.
#[derive(Serialize)]
struct Given<'a> {
    sheet: &'a Sheet,
    trade: &'static str,
    look: Look,
    /// Width and height in points.
    paper: (f32, f32),
    /// Chapters that are only there if asked for.
    extras: Vec<&'static str>,
}

fn layout_folder() -> PathBuf {
    data_dir().join("play-sheet")
}

/// The sheet, whose texts are in the language already, as a PDF.
fn pdf(sheet: &Sheet, choice: PrintChoice) -> Result<Vec<u8>, String> {
    let extras = [
        (choice.how_to_roll, "how-to-roll"),
        (choice.called_shots, "called-shots"),
    ];
    let extras = extras.into_iter().filter(|(asked, _)| *asked);
    let given = Given {
        sheet,
        trade: choice.archetype,
        look: choice.look,
        paper: choice.paper.size(),
        extras: extras.map(|(_, name)| name).collect(),
    };
    let translate = |english: &str| translated(english).unwrap_or(english).to_owned();
    let grey = choice.look == Look::Ink;
    choice
        .language
        .during(|| persona_sr5_print::draw(&layout_folder(), &given, translate, sheet.name(), grey))
}

/// Whether the books of the character have rules for them.
fn has_called_shots(rules: &Rules, character: &Character) -> bool {
    let mut parts = rules.rule_cards.iter();
    parts.any(|card| {
        card.section == CardSection::BodyParts && allowed(rules, character, "rule-cards", &card.id)
    })
}

fn archetype_menu(
    chosen: &Rc<RefCell<PrintChoice>>,
    entity: &Entity<Persona>,
    cx: &mut App,
) -> AnyElement {
    let names = archetype::names();
    let current = chosen.borrow().archetype;
    let label = names.iter().find(|(id, _)| *id == current);
    let label = label.map_or(current, |(_, name)| name).to_owned();
    let items = names.into_iter().map(|(id, name)| {
        let choose = choosing(chosen, move |c: &mut PrintChoice, _: &()| c.archetype = id);
        let action: MenuAction = Rc::new(move |_, window, cx| choose(&(), window, cx));
        (name.to_owned(), action)
    });
    let items = items.collect();
    entity.update(cx, |_, cx| menu("print-archetype", label, items, cx))
}

impl Persona {
    /// Asks how this one print is to be, starting with the settings and the likely archetype.
    pub(super) fn print(&mut self, _: &Print, window: &mut Window, cx: &mut Context<Self>) {
        // The menus stay usable under a dialog.
        if self.printing || window.has_active_dialog(cx) {
            return;
        }
        let (Ok(rules), Some(character)) = (&self.rules, &self.character) else {
            return;
        };
        let settings = cx.global::<Settings>();
        let chosen = Rc::new(RefCell::new(PrintChoice {
            language: Language::in_use(),
            paper: settings.paper,
            look: settings.look,
            archetype: archetype::archetype(rules, character),
            how_to_roll: false,
            called_shots: false,
        }));
        let has_called_shots = has_called_shots(rules, character);
        let entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let choice = *chosen.borrow();
            let languages = radio_row(
                "print-language",
                Language::ALL.map(|l| (l, l.name().into())).into(),
                choice.language,
                choosing(&chosen, |c: &mut PrintChoice, language| {
                    c.language = *language
                }),
            );
            let papers = radio_row(
                "print-paper",
                Paper::choices(),
                choice.paper,
                choosing(&chosen, |c: &mut PrintChoice, paper| c.paper = *paper),
            );
            let looks = radio_row(
                "print-look",
                Look::choices(),
                choice.look,
                choosing(&chosen, |c: &mut PrintChoice, look| c.look = *look),
            );
            let archetypes = archetype_menu(&chosen, &entity, cx);
            let extras = div()
                .v_flex()
                .gap_2()
                .child(
                    Checkbox::new("print-how-to-roll")
                        .label(tr!("How to roll"))
                        .checked(choice.how_to_roll)
                        .on_click(choosing(&chosen, |c: &mut PrintChoice, on| {
                            c.how_to_roll = *on
                        })),
                )
                .child(
                    Checkbox::new("print-called-shots")
                        .label(if has_called_shots {
                            tr!("Called shots")
                        } else {
                            tr!("Called shots (needs Run & Gun)")
                        })
                        .checked(choice.called_shots)
                        .disabled(!has_called_shots)
                        .on_click(choosing(&chosen, |c: &mut PrintChoice, on| {
                            c.called_shots = *on
                        })),
                );
            let choices = div()
                .v_flex()
                .gap_3()
                .child(field(tr!("Language"), languages, cx))
                .child(field(tr!("Paper"), papers, cx))
                .child(field(tr!("Look"), looks, cx))
                .child(field(tr!("Archetype"), archetypes, cx))
                .child(field(tr!("Extra chapters"), extras, cx));
            let entity = entity.clone();
            let print = Rc::new(move |window: &mut Window, cx: &mut App| {
                entity.update(cx, |this, cx| this.write_print(choice, window, cx));
            });
            let enter = print.clone();
            let cancel = Button::new("cancel")
                .label(tr!("Cancel"))
                .on_click(|_, window, cx| window.close_dialog(cx));
            let save = Button::new("save")
                .label(tr!("Save as…"))
                .primary()
                .on_click(move |_, window, cx| {
                    window.close_dialog(cx);
                    print(window, cx);
                });
            dialog
                .w(px(480.0))
                .title(tr!("Print to PDF"))
                .child(choices)
                .footer(DialogFooter::new().child(cancel).child(save))
                .on_ok(move |_, window, cx| {
                    enter(window, cx);
                    true
                })
        });
    }

    /// Asks where to, writes the PDF there and opens it in the system's viewer, which prints.
    /// The sheet shows the character as it is now, whatever is changed meanwhile.
    fn write_print(&mut self, choice: PrintChoice, window: &mut Window, cx: &mut Context<Self>) {
        let (Ok(rules), Some(character), false) = (&self.rules, &self.character, self.printing)
        else {
            return;
        };
        let sheet = choice.language.during(|| Sheet::of(rules, character));
        let suggested = match &self.path {
            Some(path) => path.with_extension("pdf"),
            None => PathBuf::from(format!("{}.pdf", character.name)),
        };
        self.printing = true;
        cx.spawn_in(window, async move |this, cx| {
            if let Some(path) = ask_path(&suggested, cx).await {
                write_sheet(sheet, choice, path, cx).await;
            }
            this.update(cx, |this, _| this.printing = false).ok();
        })
        .detach();
    }
}

/// Tells that it is at work, as that may take a second.
async fn write_sheet(
    sheet: Sheet,
    choice: PrintChoice,
    path: PathBuf,
    cx: &mut AsyncWindowContext,
) {
    struct Generating;
    let told = Notification::new()
        .id::<Generating>()
        .autohide(false)
        .content(|_, _, _| {
            let row = div().h_flex().gap_3().text_sm();
            row.child(Spinner::new())
                .child(tr!("Generating play sheet"))
                .into_any_element()
        });
    cx.update(|window, cx| window.push_notification(told, cx))
        .ok();
    let file = path.clone();
    let made = cx.background_spawn(async move {
        let pdf = pdf(&sheet, choice)?;
        replace_file(&file, pdf, false).map_err(|e| e.to_string())
    });
    let made = made.await;
    cx.update(|window, cx| {
        window.remove_notification::<Generating>(cx);
        match made {
            Ok(()) => cx.open_with_system(&path),
            Err(e) => {
                let message = tr!("Couldn't write {file}: {e}", file = file_name(&path), e);
                window.push_notification(Notification::error(message), cx);
            }
        }
    })
    .ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    use persona_sr5_core::character::{Contact, Picked};
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    fn contact(name: &str) -> Contact {
        Contact {
            name: name.into(),
            connection: 3,
            loyalty: 2,
            role: None,
            notes: String::new(),
        }
    }

    /// Its own and those of its chapters.
    fn titles(pdf: &lopdf::Document) -> Vec<String> {
        let titles = pdf.objects.values().filter_map(|object| {
            let title = object.as_dict().ok()?.get(b"Title").ok()?;
            lopdf::decode_text_string(title).ok()
        });
        titles.collect()
    }

    /// The names of the boxes to type in.
    fn inputs(pdf: &lopdf::Document) -> Vec<String> {
        let names = pdf.objects.values().filter_map(|object| {
            let field = object.as_dict().ok()?;
            field
                .get(b"FT")
                .ok()?
                .as_name()
                .ok()
                .filter(|kind| *kind == b"Tx")?;
            lopdf::decode_text_string(field.get(b"T").ok()?).ok()
        });
        names.collect()
    }

    /// As a layout is told it.
    fn told(rules: &Rules, character: &Character) -> toml::Value {
        toml::Value::try_from(Sheet::of(rules, character)).unwrap()
    }

    /// The entries of a list that hold this under `key`.
    fn with<'a>(list: &'a toml::Value, key: &str, value: &str) -> Vec<&'a toml::Value> {
        let entries = list.as_array().unwrap().iter();
        entries.filter(|e| e[key].as_str() == Some(value)).collect()
    }

    /// A script finds a mistake only where it runs, so this one has something of all chapters.
    /// All of it must be readable, too.
    #[test]
    fn the_layout_in_rune_draws_all_chapters() {
        let (rules, mut character) = rules_and_human();
        character.name = "Zoë".into();
        character.metatype = "metatype/elf".into();
        for attribute in [Attribute::Magic, Attribute::Resonance] {
            character.attributes.insert(attribute, 4);
        }
        let magic = r#"
            type = "magic-type/mystic-adept"
            tradition = "tradition/hermetic"
            spell = [{ id = "spell/manaball" }, { id = "spell/heal" }]
            preparation = [{ id = "spell/heal" }]
            ritual = [{ id = "ritual/ward" }]
            initiation = [{ metamagic = "metamagic/centering" },
                { metamagic = "metamagic/spirit-expansion-umt-beasts" }]
            power = [{ id = "adept-power/critical-strike", skill = "skill/unarmed-combat" },
                { id = "adept-power/astral-perception" }]
            complex-form = [{ id = "complex-form/puppeteer" }]
            sprite = [{ id = "sprite/fault", tasks = 3 }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let gear = ["weapon/ares-predator-v", "weapon/katana", "ammo/apds"];
        let gear = gear.map(|id| toml::from_str(&format!("id = \"{id}\"")).unwrap());
        character.gear = gear.into();
        // Two masters, and devices that are neither slave nor master.
        for device in [
            "id = \"device/erika-mcd-1\"\npersona = true",
            "id = \"device/scratch-built-junk\"\nslaved = true",
            "id = \"device/trodes\"",
            "id = \"drone/mct-fly-spy\"\nquantity = 3\nslaved = true",
            "id = \"weapon/ares-predator-v\"\nslaved = true",
            // Each kind of gear.
            "id = \"vehicle/ford-americar\"\nstowed = true",
            "id = \"armor/armor-jacket\"",
            "id = \"cyber/datajack\"",
            "id = \"focus/power\"\nrating = 2",
            "id = \"drug/jazz\"",
            "id = \"medical/stim-patch\"\nrating = 2",
            "id = \"tool/crowbar\"",
            "id = \"identity/fake-sin\"\nburned = true\ndetail = { custom = \"Joan\" }",
            "id = \"identity/fake-sin\"\nrating = 4\ndetail = { custom = \"Jane\" }\nwith = [{ id = \"identity/fake-license\", rating = 3, detail = \"firearms\" }]",
        ] {
            character.gear.push(toml::from_str(device).unwrap());
        }
        character.rules = toml::from_str("books = [\"book/rg\", \"book/rf\"]").unwrap();
        for id in ["skill/pistols", "skill/summoning", "skill/binding"] {
            character.skills.push(SkillPick {
                id: id.into(),
                rating: 3,
                ..Default::default()
            });
        }
        let allergy =
            "id = \"quality/allergy\"\nparts = { prevalence = \"common\", severity = \"mild\" }";
        let sinner = "id = \"quality/sinner-layered\"\nparts.sin = \"national\"";
        character.qualities = [allergy, sinner].map(|q| toml::from_str(q).unwrap()).into();
        // More than a page of it.
        let notes = "Owes me one, and will say so to anybody who asks.\n".repeat(150);
        // Nothing is told of the second one.
        let unknown = Contact {
            connection: 0,
            loyalty: 0,
            ..contact("")
        };
        let fixer = Contact {
            role: Some(Picked::listed("contact-role/fixer")),
            notes,
            ..contact("Old Quill")
        };
        character.contacts = vec![fixer, unknown];
        let low = "id = \"lifestyle/low\"\nname = \"Attic\"";
        character.lifestyles = vec![toml::from_str(low).unwrap()];
        character.looks = Appearance::ALL
            .map(|look| (look, "neither here nor there".into()))
            .into();
        let logo = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/logo.png");
        character.portrait = Some(Portrait::read(logo.as_ref()).unwrap());
        character.description = "Never seen without the hat.".into();
        // More than a page of it.
        character.background = "Went from one job to the next. ".repeat(40) + "\n";
        character.background = character.background.repeat(12);
        // By itself, as the sheet has a dracoform only for a character without errors.
        let mut drake = persona_sr5_core::edit::new_character(&rules, None).unwrap();
        drake.attributes.insert(Attribute::Magic, 1);
        drake.rules = toml::from_str("books = [\"book/hs\", \"book/rf\"]").unwrap();
        let quality = "id = \"quality/drake\"\ndrake-type = \"drake-type/western\"";
        drake.qualities = vec![toml::from_str(quality).unwrap()];
        assert!(drake.check(&rules).is_empty(), "{:?}", drake.check(&rules));

        // With more registered sprites than there are cards for the pen.
        let (_, mut technomancer) = rules_and_human();
        let sprite = "[[sprite]]\nid = \"sprite/fault\"\ntasks = 2\n";
        let kind = "type = \"magic-type/technomancer\"\n".to_owned() + &sprite.repeat(7);
        technomancer.magic = Some(toml::from_str(&kind).unwrap());
        technomancer.attributes.insert(Attribute::Resonance, 6);
        for id in ["skill/compiling", "skill/registering", "skill/decompiling"] {
            technomancer.skills.push(SkillPick {
                id: id.into(),
                rating: 4,
                ..Default::default()
            });
        }

        let drawn = [
            ("technomancer", Look::Day, Paper::A4, Language::English),
            ("mage", Look::Night, Paper::Letter, Language::German),
            ("face", Look::Ink, Paper::Legal, Language::German),
        ];
        let (rules, characters) = (&rules, [&character, &drake, &technomancer]);
        let draw = |(trade, look, paper, language): (_, _, Paper, Language)| {
            language.during(|| {
                let tr = |english: &str| {
                    let known = translated(english);
                    let needed = Language::in_use() == Language::German;
                    assert!(known.is_some() || !needed, "no German for {english:?}");
                    known.unwrap_or(english).to_owned()
                };
                let (mut found, mut to_type) = (Vec::new(), Vec::new());
                for character in characters {
                    let given = Given {
                        sheet: &Sheet::of(rules, character),
                        trade,
                        look,
                        paper: paper.size(),
                        extras: vec!["how-to-roll", "called-shots"],
                    };
                    let pdf = persona_sr5_print::draw(
                        &layout_folder(),
                        &given,
                        tr,
                        "Zoë",
                        look == Look::Ink,
                    );
                    let pdf = pdf.unwrap_or_else(|error| panic!("{error}"));
                    let print = contrast::Print::read(&pdf);
                    assert_eq!(print.colliding(), [""; 0], "{look:?}");
                    // The other looks are for color screens and printers.
                    if look == Look::Ink {
                        assert_eq!(print.weak(), [""; 0]);
                    }
                    let pdf = lopdf::Document::load_mem(&pdf).unwrap();
                    found.extend(titles(&pdf));
                    to_type.extend(inputs(&pdf));
                }
                for chapter in [
                    "At the table",
                    "How to roll",
                    "Edge and healing",
                    "Combat",
                    "Against spells",
                    "Combat rules",
                    "Conditions of an attack",
                    "Called shots",
                    "Skills",
                    "Using skills",
                    "Magic",
                    "Resonance",
                    "Living persona and Fading",
                    "Compiling and registering",
                    "Sprites by Level",
                    "Registered",
                    "Compiled in play",
                    "Dracoform",
                    "Persona",
                    "Matrix actions",
                    "Noise, icons and hosts",
                    "Devices",
                    "Gear",
                    "Vehicles and drones",
                    "Armor and clothing",
                    "Implants",
                    "Foci",
                    "Drugs",
                    "Supplies",
                    "Equipment",
                    "Profile",
                    "Contacts",
                    "Identities",
                    "Lifestyle",
                ] {
                    assert!(found.contains(&tr(chapter)), "{chapter}: {found:?}");
                }
                let force = format!("{} 6: {}", tr("Spirit"), tr("Force"));
                let level = format!("{} 2: {}", tr("Sprite"), tr("Level"));
                for name in [tr("Your score"), tr("Nuyen"), force, level] {
                    assert!(to_type.contains(&name), "{name}: {to_type:?}");
                }
            });
        };
        std::thread::scope(|scope| {
            for one in drawn {
                scope.spawn(move || draw(one));
            }
        });
    }

    #[test]
    fn the_first_page_suits_each_trade_and_goes_on_for_many_tests() {
        static PANELS: AtomicUsize = AtomicUsize::new(0);
        let count_panels = |text: &str| {
            PANELS.fetch_add((text == "Defense").into(), Relaxed);
            text.to_owned()
        };
        let (rules, character) = rules_and_human();
        let mut crowded = character.clone();
        let skills = ["gymnastics", "unarmed-combat", "blades", "clubs"];
        crowded.skills.extend(skills.map(|skill| SkillPick {
            id: format!("skill/{skill}"),
            rating: 3,
            ..Default::default()
        }));
        let weapons = ["combat-axe", "knife", "sword", "katana", "club"];
        let weapons = weapons.map(|id| toml::from_str(&format!("id = \"weapon/{id}\"")).unwrap());
        crowded.gear.extend(weapons);
        let one = [
            "samurai",
            "infiltrator",
            "decker",
            "rigger",
            "shaman",
            "adept",
            "mystic-adept",
        ];
        let one = one.map(|trade| (trade, &character, 792.0, 1));
        // A low page is full sooner.
        for (trade, character, height, panels) in
            one.into_iter().chain([("adept", &crowded, 560.0, 2)])
        {
            let given = Given {
                sheet: &Sheet::of(&rules, character),
                trade,
                look: Look::Day,
                paper: (612.0, height),
                extras: Vec::new(),
            };
            PANELS.store(0, Relaxed);
            let pdf = persona_sr5_print::draw(&layout_folder(), &given, count_panels, "A", false);
            pdf.unwrap_or_else(|error| panic!("{trade}: {error}"));
            assert_eq!(PANELS.load(Relaxed), panels, "{trade}");
        }
    }

    #[test]
    fn skills_show_their_limit() {
        let (rules, mut character) = rules_and_human();
        character.attributes.insert(Attribute::Logic, 1);
        character.attributes.insert(Attribute::Charisma, 6);
        let limit = |limit| character.limit(&rules, limit).total();
        let [physical, mental, social] = [Limit::Physical, Limit::Mental, Limit::Social].map(limit);
        assert!(social > mental);
        let shown = |id: &str| {
            let skill = rules.skills.iter().find(|s| s.id == id).unwrap();
            sheet::skill_limit(&rules, &character, skill.limit)
        };
        assert_eq!(shown("skill/sneaking"), physical.to_string());
        assert_eq!(shown("skill/perception"), mental.to_string());
        // The higher one of Mental and Social.
        assert_eq!(shown("skill/assensing"), social.to_string());
        assert_eq!(shown("skill/pistols"), "Acc");
    }

    #[test]
    fn formulae_have_the_rules_of_their_keywords() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/mystic-adept"
            spell = [{ id = "spell/fireball" }, { id = "spell/heal" }]
            ritual = [{ id = "ritual/ward" }]
            power = [{ id = "adept-power/combat-sense" }, { id = "adept-power/killing-hands" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let sheet = told(&rules, &character);
        let names = |told: &toml::Value| -> Vec<String> {
            let told = told.as_array().unwrap().iter();
            let names = told.map(|rule| rule.as_str().unwrap().split(':').next().unwrap().into());
            names.collect()
        };
        let ball = &sheet["spells"][0]["entries"][0];
        assert_eq!(
            names(&ball["rules"]),
            ["Indirect", "Indirect, area", "Elemental"]
        );
        // Its area is a term of all spells.
        assert!(ball.get("other_keywords").is_none());
        assert_eq!(
            names(&sheet["casting_terms"]["remarks"]),
            ["Mana", "Touch", "Area"]
        );
        assert_eq!(ball["range"].as_str(), Some("Line of sight (Area)"));
        assert_eq!(
            ball["damage"].as_str(),
            Some("Force + net hits P, AP -Force")
        );
        assert_eq!(names(&sheet["rituals"][0]["rules"]), ["Anchored"]);
        let activated = [0, 1].map(|i| sheet["powers"][i]["activated"].as_bool().unwrap());
        assert_eq!(activated, [false, true]);
    }

    #[test]
    fn career_karma_is_there_once_in_play() {
        let (rules, mut character) = rules_and_human();
        assert!(told(&rules, &character).get("career_karma").is_none());
        character.career = Some(persona_sr5_core::character::Career::new(character.clone()));
        let run = persona_sr5_core::character::Entry {
            karma: 4321,
            ..Default::default()
        };
        persona_sr5_core::edit::add_reward(&mut character, run);
        let sheet = told(&rules, &character);
        assert_eq!(sheet["career_karma"].as_integer(), Some(4321));
    }

    #[test]
    fn other_currencies_have_their_totals() {
        let (rules, mut character) = rules_and_human();
        character.career = Some(persona_sr5_core::character::Career::new(character.clone()));
        let mut paid = |currency, amount| {
            let sum = persona_sr5_core::edit::Sum {
                currency: persona_sr5_core::character::Picked::listed(currency),
                amount,
            };
            let money = persona_sr5_core::edit::reward_money(&rules, &character, &sum);
            let run = persona_sr5_core::character::Entry {
                money: Some(money.unwrap()),
                ..Default::default()
            };
            persona_sr5_core::edit::add_reward(&mut character, run);
        };
        paid("currency/euro", 1200);
        paid("currency/ucas-dollar", 300);
        paid("currency/euro", 34);
        paid("currency/ucas-dollar", -300);
        let sheet = told(&rules, &character);
        let left = sheet["currencies"].as_array().unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0]["label"].as_str(), Some("Euro"));
        assert_eq!(left[0]["value"].as_str(), Some("1,234"));
    }

    #[test]
    fn a_print_is_as_chosen() {
        let (rules, mut character) = rules_and_human();
        let choice = PrintChoice {
            language: Language::English,
            paper: Paper::A4,
            look: Look::Day,
            archetype: "samurai",
            how_to_roll: false,
            called_shots: false,
        };
        // How many pages it has, and its titles.
        let printed = |character: &Character, choice: PrintChoice| {
            let sheet = choice.language.during(|| Sheet::of(&rules, character));
            let pdf = lopdf::Document::load_mem(&pdf(&sheet, choice).unwrap()).unwrap();
            (pdf.get_pages().len(), titles(&pdf))
        };
        let (pages, titles) = printed(&character, choice);
        assert!(titles.contains(&"Combat".into()), "{titles:?}");
        for extra in ["How to roll", "Called shots"] {
            assert!(!titles.contains(&extra.into()), "{titles:?}");
        }
        assert!(!has_called_shots(&rules, &character));
        character.rules.allow_book("book/rg", true);
        assert!(has_called_shots(&rules, &character));
        let (_, titles) = printed(
            &character,
            PrintChoice {
                language: Language::German,
                how_to_roll: true,
                called_shots: true,
                ..choice
            },
        );
        for title in ["Kampf", "So wird gewürfelt", "Angesagte Ziele"] {
            assert!(titles.contains(&title.into()), "{titles:?}");
        }
        assert_eq!(Language::in_use(), Language::English);
        // A long list goes on over the page.
        character.contacts = (0..150).map(|i| contact(&i.to_string())).collect();
        assert!(printed(&character, choice).0 > pages + 1);
    }

    #[test]
    fn notes_stand_by_their_values() {
        let (rules, mut character) = rules_and_human();
        let notes = |character: &Character| {
            let sheet = told(&rules, character);
            let tests = with(&sheet["form"]["combat_tests"], "label", "Toxin Resistance");
            tests[0]["dice"]["remarks"].as_array().unwrap().len()
        };
        assert_eq!(notes(&character), 0);
        let allergy =
            "id = \"quality/allergy\"\nparts = { prevalence = \"common\", severity = \"mild\" }";
        character.qualities = vec![toml::from_str(allergy).unwrap()];
        assert_eq!(notes(&character), 2);
    }

    /// Else a player would add it twice.
    #[test]
    fn attacks_do_not_note_what_their_values_have() {
        let (rules, mut character) = rules_and_human();
        character.attributes.insert(Attribute::Magic, 6);
        let magic = r#"
            type = "magic-type/adept"
            [[power]]
            id = "adept-power/critical-strike"
            skill = "skill/unarmed-combat"
            [[power]]
            id = "adept-power/enhanced-accuracy"
            skill = "skill/pistols"
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        character.gear = vec![toml::from_str("id = \"weapon/ares-predator-v\"").unwrap()];
        for skill in ["skill/unarmed-combat", "skill/pistols"] {
            character.skills.push(SkillPick {
                id: skill.into(),
                rating: 1,
                ..Default::default()
            });
        }
        let sheet = told(&rules, &character);
        // Below the skill only, which shows neither value.
        for note in ["+1 DV (Critical Strike", "+1 limit (Enhanced Accuracy"] {
            assert!(sheet["skills"].to_string().contains(note), "{note}");
            assert!(!sheet["weapons"].to_string().contains(note), "{note}");
        }
    }

    #[test]
    fn untrained_skills_show_their_attribute() {
        let (rules, mut character) = rules_and_human();
        character.attributes.insert(Attribute::Agility, 4);
        let sheet = told(&rules, &character);
        let groups = sheet["untrained"].as_array().unwrap();
        let shown = |name| {
            let found = groups
                .iter()
                .flat_map(|g| with(&g["entries"], "name", name));
            let shown = found.map(|s| {
                let dice = s["dice"]["total"].as_integer().unwrap();
                (s["attribute"].as_str().unwrap(), dice)
            });
            shown.collect::<Vec<_>>()
        };
        assert_eq!(shown("Archery"), [("AGI", 3)]);
        // Another attribute may leave dice.
        assert_eq!(shown("Hacking"), [("LOG", 0)]);
        // It can't be defaulted.
        assert_eq!(shown("Spellcasting"), []);
    }

    #[test]
    fn spells_and_forms_show_what_they_do() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/magician"
            spell = [{ id = "spell/manaball" }, { id = "spell/heal" }, { id = "spell/claw" },
                { id = "spell/manablade" }, { id = "spell/sunbeam" },
                { id = "spell/radiation-beam" }]
            ritual = [{ id = "ritual/curse" }]
            complex-form = [{ id = "complex-form/puppeteer" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let sheet = told(&rules, &character);
        let spell = |name: &str| {
            let groups = sheet["spells"].as_array().unwrap().iter();
            let mut found = groups.flat_map(|g| with(&g["entries"], "name", name));
            found.next().unwrap()
        };
        let words = |name, keys: &[&str]| {
            let words = spell(name);
            let words = keys.iter().map(|k| words.get(k).and_then(|w| w.as_str()));
            words.collect::<Vec<_>>()
        };
        let all = ["type", "range", "damage", "duration", "drain"];
        let ball = [
            "Mana spell",
            "Line of sight (Area)",
            "Net hits P",
            "Instant",
            "Force",
        ];
        assert_eq!(words("Manaball", &all), ball.map(Some));
        assert!(spell("Manaball")["rules"].to_string().contains("Direct"));
        // Damage is for spells that do some.
        let heal = [Some("Touch"), None, Some("Permanent"), Some("Force - 4")];
        assert_eq!(words("Heal", &all[1..]), heal);
        for (name, damage) in [
            ("Claw", "Force - 2 + net hits P, AP -Force - 4"),
            ("Manablade", "Force + net hits P, no armor"),
            ("Radiation Beam", "Force + net hits P, no armor"),
        ] {
            assert_eq!(words(name, &["damage"]), [Some(damage)], "{name}");
        }
        let sunbeam = spell("Sunbeam").to_string();
        assert!(sunbeam.contains("Allergy to sunlight"), "{sunbeam}");
        // What the keywords mean.
        assert!(spell("Heal")["rules"].to_string().contains("Essence 4.3"));
        let curse = with(&sheet["rituals"], "name", "Curse")[0]["rules"].to_string();
        assert!(curse.contains("hair or blood"), "{curse}");
        let puppeteer = with(&sheet["complex_forms"], "name", "Puppeteer")[0];
        let values = ["target", "duration", "fading"].map(|k| puppeteer[k].as_str().unwrap());
        assert_eq!(values, ["Device", "Instant", "Level + 1"]);
        assert_eq!(sheet["resonance_actions"].as_array().unwrap().len(), 0);

        let magic = character.magic.as_mut().unwrap();
        magic.kind = "magic-type/technomancer".into();
        magic.sprites = vec![SpritePick {
            id: "sprite/courier".into(),
            tasks: 3,
        }];
        character.attributes.insert(Attribute::Resonance, 5);
        character.skills = vec![SkillPick {
            id: "skill/software".into(),
            rating: 3,
            ..Default::default()
        }];
        let sheet = told(&rules, &character);
        let thread = with(&sheet["resonance_actions"], "name", "Thread Complex Form")[0];
        assert_eq!(thread["test"].as_str(), Some("Software + RES [Level]"));
        assert_eq!(thread["dice"]["total"].as_integer(), Some(8));
        let sprite = with(&sheet["sprites"], "name", "Courier Sprite")[0];
        let values = ["tasks", "level", "dice", "monitor"];
        let values = values.map(|k| sprite[k].as_integer().unwrap());
        assert_eq!(values, [3, 5, 10, 11]);
        // Sleaze.
        assert_eq!(sprite["attributes"][1].as_integer(), Some(8));
        assert_eq!(sprite["initiative"].as_str(), Some("11 + 4D6"));
        let powers = sprite["powers"].to_string();
        assert!(powers.contains("Cookie: Hacking + Level [Sleaze 8], 10 dice"));
    }

    #[test]
    fn what_is_looked_up_is_sorted_by_name() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/magician"
            spell = [{ id = "spell/manaball" }, { id = "spell/fireball" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        character.contacts = ["Zoë", "Änne", "bob", ""].map(contact).into();
        // By the name, not by the role, which stands in for a missing name.
        for i in [0, 3] {
            character.contacts[i].role = Some(Picked::listed("contact-role/beat-cop"));
        }
        character.gear = ["weapon/katana", "weapon/ares-predator-v"]
            .map(|id| toml::from_str(&format!("id = \"{id}\"")).unwrap())
            .into();
        let sheet = told(&rules, &character);
        let names = |list: &toml::Value| -> Vec<String> {
            let list = list.as_array().unwrap().iter();
            list.map(|e| e["name"].as_str().unwrap().into()).collect()
        };
        assert_eq!(
            names(&sheet["contacts"]),
            ["Änne", "Beat Cop", "bob", "Zoë"]
        );
        let role = |i: usize| sheet["contacts"][i].get("role").and_then(|r| r.as_str());
        assert_eq!([role(1), role(3)], [None, Some("Beat Cop")]);
        assert_eq!(
            names(&sheet["spells"][0]["entries"]),
            ["Fireball", "Manaball"]
        );
        assert_eq!(
            names(&sheet["weapons"]),
            ["Ares Predator V", "Katana", "Unarmed"]
        );
    }

    #[test]
    fn grenades_and_rockets_have_a_box_for_what_is_left() {
        let (rules, mut character) = rules_and_human();
        let gear = r#"
            gear = [
                { id = "weapon/katana" },
                { id = "explosive/smoke-grenade", quantity = 5 },
                { id = "explosive/fragmentation-rocket", quantity = 2 },
            ]
        "#;
        let gear: BTreeMap<String, Vec<GearPick>> = toml::from_str(gear).unwrap();
        character.gear = gear.into_values().flatten().collect();
        let sheet = told(&rules, &character);
        let weapons = sheet["weapons"].as_array().unwrap().iter();
        let boxes = weapons.filter(|w| w["used_up"].as_bool().unwrap());
        let boxes: Vec<_> = boxes.map(|w| w["name"].as_str().unwrap()).collect();
        assert_eq!(boxes, ["Fragmentation rocket × 2", "Smoke grenade × 5"]);
    }

    #[test]
    fn echoes_stand_beside_the_complex_forms() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/technomancer"
            initiation = [{ metamagic = "echo/resonance-browse" },
                { metamagic = "echo/mind-over-machine" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        character.attributes.insert(Attribute::Resonance, 3);
        let sheet = told(&rules, &character);
        assert_eq!(sheet["initiations"].as_array().unwrap().len(), 0);
        let echoes = &sheet["submersions"];
        assert_eq!(echoes[0]["name"].as_str(), Some("1: Resonance [Browse]"));
        // What the program does.
        assert_eq!(echoes[0]["remarks"].as_array().unwrap().len(), 1);
        // What a rig does, but its cable isn't there.
        let remarks = echoes[1]["remarks"].to_string();
        assert!(remarks.contains("Jumped into"), "{remarks}");
        assert!(!remarks.contains("cable"), "{remarks}");
    }

    #[test]
    fn metamagics_change_drain_and_spirits() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/magician"
            tradition = "tradition/hermetic"
            spell = [{ id = "spell/heal" }]
            preparation = [{ id = "spell/heal" }]
            initiation = [{ metamagic = "metamagic/structured-spellcasting" },
                { metamagic = "metamagic/spirit-expansion-umt-beasts" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let drain = |sheet: &toml::Value| {
            ["spells", "preparations"].map(|list| {
                let spell = &sheet[list][0]["entries"][0];
                spell["drain"].as_str().unwrap().to_owned()
            })
        };
        let sheet = told(&rules, &character);
        let lines = &sheet["tradition"]["lines"];
        assert_eq!(with(lines, "label", "Further spirits").len(), 1);
        let first = sheet["initiations"][0]["name"].as_str().unwrap();
        assert_eq!(first, "1: Structured Spellcasting");
        assert_eq!(sheet["groups"].as_array().unwrap().len(), 0);
        // The spell's, and the preparation's as printed.
        assert_eq!(drain(&sheet), ["Force - 5", "Force - 4"]);

        // A broken stricture makes both harder.
        let group = r#"name = "Lodge"
            dues = 50
            strictures = { secrecy = true, dues = false }
            penalties = ["cripple-body", "branding"]"#;
        let magic = character.magic.as_mut().unwrap();
        magic.groups.push(toml::from_str(group).unwrap());
        let sheet = told(&rules, &character);
        assert_eq!(drain(&sheet), ["Force - 4", "Force - 3"]);
        let group = with(&sheet["groups"], "name", "Lodge")[0].to_string();
        let penalties = "Penalties for each broken stricture: Branding, Cripple body";
        let loss = "Until atoned for: Body -1 (counted in)";
        for shown in ["50¥ a month", "Secrecy (broken)", penalties, loss] {
            assert!(group.contains(shown), "{shown}: {group}");
        }
        let dues = with(&sheet["expenses"], "label", "Dues of Lodge")[0];
        assert_eq!(dues["value"].as_str(), Some("50¥ a month"));
    }

    #[test]
    fn cyberlimbs_change_the_dice_and_penalties_can_take_all() {
        let (rules, mut character) = rules_and_human();
        character.attributes = NATURAL.map(|a| (a, 1)).into();
        let none = told(&rules, &character);
        assert!(none["limb_tests"].as_array().unwrap().is_empty());
        let arm = rules.gear.iter().find(|g| g.id == "cyber/obvious-full-arm");
        let mut arm = persona_sr5_core::edit::gear::new_pick(arm.unwrap());
        arm.side = Some(Side::Left);
        character.gear = vec![arm];
        character.skills = vec![SkillPick {
            id: "skill/perception".into(),
            rating: 1,
            ..Default::default()
        }];
        // -2 dice each, for 1 + 1.
        let lost = QualityPick {
            id: "quality/loss-of-confidence".into(),
            skill: Some("skill/perception".into()),
            ..Default::default()
        };
        character.qualities = vec![lost.clone(), lost];
        let sheet = told(&rules, &character);
        let arms = with(&sheet["limb_tests"], "name", "Both arms")[0];
        assert_eq!(arms["agility"].as_integer(), Some(2));
        assert_eq!(arms["agility_dice"].as_str(), Some("+1"));
        let group = &sheet["skills"][0]["entries"];
        let dice = &with(group, "name", "Perception")[0]["dice"];
        assert_eq!(dice["total"].as_integer(), Some(0));
        let told = "Adds up to -2: more dice make up for that first";
        assert_eq!(dice["remarks"][0].as_str(), Some(told));
    }

    #[test]
    fn a_sheet_can_be_in_german() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/magician"
            spell = [{ id = "spell/claw" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let sheet = Language::German.during(|| told(&rules, &character));
        let words = &sheet["spells"][0]["entries"][0];
        let damage = "Kraftstufe - 2 + Nettoerfolge K, DK\u{a0}-Kraftstufe - 4";
        assert_eq!(words["damage"].as_str(), Some(damage));
        assert_eq!(words["duration"].as_str(), Some("Sofort"));
        assert_eq!(Language::in_use(), Language::English);
    }

    #[test]
    fn qualities_of_the_metatype_are_marked() {
        let (rules, mut character) = rules_and_human();
        character.metatype = "metatype/troll".into();
        character.qualities = vec![QualityPick {
            id: "quality/toughness".into(),
            ..Default::default()
        }];
        let sheet = told(&rules, &character);
        let marked = |name| {
            let quality = with(&sheet["positive_qualities"], "name", name)[0];
            quality["metatype"].as_bool().unwrap()
        };
        assert!(marked("Dermal Armor") && !marked("Toughness"));
    }

    #[test]
    fn a_granted_quality_shows_its_detail() {
        let (rules, mut character) = rules_and_human();
        character.qualities = vec![
            QualityPick {
                id: "quality/mentor-spirit".into(),
                mentor: Some("mentor/eagle".into()),
                ..Default::default()
            },
            QualityPick {
                id: "quality/drake".into(),
                ..Default::default()
            },
        ];
        let sheet = told(&rules, &character);
        let about = |name| with(&sheet["negative_qualities"], "name", name)[0].to_string();
        assert!(about("Allergy").contains("Pollutants"));
        assert!(about("Wanted").contains("Being a drake"));
    }

    #[test]
    fn a_mentor_shows_what_its_disadvantage_asks_for() {
        let (rules, mut character) = rules_and_human();
        for (mentor, text) in [
            ("mentor/cat", "Start of combat; on a failure"),
            // Not a test but fewer dice.
            ("mentor/dragonslayer", "broken promise"),
        ] {
            character.qualities = vec![QualityPick {
                id: "quality/mentor-spirit".into(),
                mentor: Some(mentor.into()),
                ..Default::default()
            }];
            let sheet = told(&rules, &character).to_string();
            assert!(sheet.contains(text), "{mentor}");
        }
    }
}
