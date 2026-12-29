//! The character on paper: a PDF to print or to have on a tablet at the table.
//!
//! `sheet` is what there is to show, a layout how it looks: the files `sheet.html`, a Jinja
//! template, and `sheet.css`, which are all that another layout has to bring.

use super::*;
use gpui_component::spinner::Spinner;
use ironpress::{HtmlConverter, PageSize};
use minijinja::value::{Kwargs, Serde};
use minijinja::{Environment, HtmlEscape, Value, context};
use persona_sr5_core::language::{filled, translated};
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::fmt::Display;

mod archetype;
mod gear;
mod matrix;
mod profile;
mod rule_cards;
mod sheet;
mod spirits;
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

    fn size(self) -> PageSize {
        match self {
            Paper::A4 => PageSize::A4,
            Paper::Letter => PageSize::LETTER,
            Paper::Legal => PageSize::LEGAL,
        }
    }
}

/// What is asked for each print.
#[derive(Debug, Clone, Copy)]
struct PrintChoice {
    language: Language,
    paper: Paper,
}

/// The files of a layout.
#[derive(Debug, Clone, Copy)]
struct Layout<'a> {
    html: &'a str,
    css: &'a str,
}

const STANDARD: Layout = Layout {
    html: include_str!("../assets/play-sheet/sheet.html"),
    css: include_str!("../assets/play-sheet/sheet.css"),
};

/// The sheet in the layout, both in the language in use; what isn't markup in the template is escaped.
fn html(sheet: &Sheet, layout: Layout) -> Result<String, minijinja::Error> {
    let mut environment = Environment::new();
    environment.add_filter("halves", halves);
    environment.add_filter("css_string", css_string);
    environment.add_filter("whole_words", whole_words);
    environment.add_function("tr", translate);
    environment.add_template("sheet.css", layout.css)?;
    environment.add_template("sheet.html", layout.html)?;
    let template = environment.get_template("sheet.html")?;
    template.render(context! {
        sheet => Value::from(Serde(sheet)),
        language => Language::in_use().id(),
    })
}

/// `tr!` for a template: `tr("With: {parts}", parts=it.parts)`.
fn translate(english: &str, values: Kwargs) -> Result<String, minijinja::Error> {
    let names: Vec<_> = values.args().collect();
    let shown: Vec<Value> = names
        .iter()
        .map(|name| values.get(name))
        .collect::<Result<_, _>>()?;
    let shown = shown.iter().map(|value| value as &dyn Display);
    let named: Vec<_> = names.into_iter().zip(shown).collect();
    Ok(filled(translated(english).unwrap_or(english), &named))
}

/// The text as a CSS string.
fn css_string(text: &str) -> Value {
    let escaped = text.chars().map(|c| match c {
        c if c.is_alphanumeric() || c == ' ' => c.to_string(),
        c => format!("\\{:x} ", u32::from(c)),
    });
    Value::from_safe_string(format!("\"{}\"", escaped.collect::<String>()))
}

/// The text with nothing but its spaces to break it at: the renderer breaks words with
/// brackets, slashes or plus signs anywhere.
fn whole_words(text: Value) -> Value {
    let Some(words) = text.as_str().filter(|_| !text.is_safe()) else {
        return text;
    };
    let words = words.split(' ').map(|word| {
        let escaped = HtmlEscape(word);
        match word.contains(['/', '+', '(', ')', '[', ']', '{', '}']) {
            true => format!("<span class=\"whole\">{escaped}</span>"),
            false => escaped.to_string(),
        }
    });
    Value::from_safe_string(words.collect::<Vec<_>>().join(" "))
}

/// Groups of entries as two lists of about the same height; a group may be in both.
fn halves(groups: Vec<Value>) -> Result<Vec<Vec<Value>>, minijinja::Error> {
    let mut read = Vec::new();
    for group in groups {
        let mut entries = Vec::new();
        for entry in group.get_attr("entries")?.try_iter()? {
            // The remarks are below it.
            let dice = entry.get_attr("dice").unwrap_or_default();
            let remarks = dice.get_attr("remarks").unwrap_or_default();
            entries.push((1 + remarks.len().unwrap_or(0), entry));
        }
        read.push((group.get_attr("title")?, entries));
    }
    // A title takes a line too.
    let lines = read.iter();
    let lines = lines.map(|(_, entries)| 1 + entries.iter().map(|(n, _)| n).sum::<usize>());
    let all: usize = lines.sum();
    let mut halves = vec![Vec::new(), Vec::new()];
    let mut above = 0;
    for (title, entries) in read {
        above += 1;
        let mut parts = [Vec::new(), Vec::new()];
        for (lines, entry) in entries {
            // Where its middle is.
            let right = 2 * above + lines > all && !(halves[0].is_empty() && parts[0].is_empty());
            parts[usize::from(right)].push(entry);
            above += lines;
        }
        for (half, entries) in halves.iter_mut().zip(parts) {
            if !entries.is_empty() {
                half.push(context! { title => title.clone(), entries });
            }
        }
    }
    Ok(halves)
}

fn pdf(html: &str, paper: Paper) -> Result<Vec<u8>, String> {
    // Embedded, so that the sheet looks the same on every system.
    let fonts: [(&str, &[u8]); 3] = [
        (
            "DINish",
            include_bytes!("../../../data/play-sheet/fonts/DINish-Regular.ttf"),
        ),
        ("DINish SemiBold", HEADING_FONT),
        (
            "DINish Condensed",
            include_bytes!("../../../data/play-sheet/fonts/DINishCondensed-SemiBold.ttf"),
        ),
    ];
    let converter = HtmlConverter::new().page_size(paper.size());
    let converter = fonts
        .into_iter()
        .fold(converter, |converter, (name, font)| {
            converter.add_font(name, font.to_vec())
        });
    converter.convert(html).map_err(|e| e.to_string())
}

impl Persona {
    /// Asks for the language and paper of this one print, starting with the app's.
    pub(super) fn print(&mut self, _: &Print, window: &mut Window, cx: &mut Context<Self>) {
        // The menus stay usable under a dialog.
        if self.character.is_none() || self.printing || window.has_active_dialog(cx) {
            return;
        }
        let chosen = Rc::new(Cell::new(PrintChoice {
            language: Language::in_use(),
            paper: cx.global::<Settings>().paper,
        }));
        let entity = cx.entity();
        window.open_dialog(cx, move |dialog, _, cx| {
            let choice = chosen.get();
            let set = chosen.clone();
            let languages = Language::ALL.map(|l| (l, l.name().into())).into();
            let languages = radio_row(
                "print-language",
                languages,
                choice.language,
                move |language, _, _| {
                    set.set(PrintChoice {
                        language: *language,
                        ..set.get()
                    })
                },
            );
            let set = chosen.clone();
            let papers = radio_row(
                "print-paper",
                Paper::choices(),
                choice.paper,
                move |paper, _, _| {
                    set.set(PrintChoice {
                        paper: *paper,
                        ..set.get()
                    })
                },
            );
            let choices = div()
                .v_flex()
                .gap_3()
                .child(field(tr!("Language"), languages, cx))
                .child(field(tr!("Paper"), papers, cx));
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

/// Tells that it is at work, as that takes a second or more.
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
        let html = choice.language.during(|| html(&sheet, STANDARD));
        let html = html.map_err(|e| e.to_string())?;
        let pdf = pdf(&html, choice.paper)?;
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
    use persona_sr5_core::character::Contact;
    use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    fn contact(name: &str) -> Contact {
        Contact {
            name: name.into(),
            connection: 3,
            loyalty: 2,
        }
    }

    fn standard(rules: &Rules, character: &Character) -> String {
        html(&Sheet::of(rules, character), STANDARD).unwrap()
    }

    #[test]
    fn names_never_become_markup() {
        let (rules, mut character) = rules_and_human();
        character.name = "Night & \"</style><i>Day".into();
        character.contacts = vec![contact("<b>Fixer</b>")];
        let html = standard(&rules, &character);
        assert_eq!(html.matches("</style>").count(), 1);
        assert!(!html.contains("<i>Day") && !html.contains("<b>Fixer"));
        assert!(html.contains("<span class=\"whole\">&lt;b&gt;Fixer&lt;&#x2f;b&gt;</span>"));
        assert!(html.contains("content: \"Night \\26  \\22 \\3c \\2f style"));
    }

    #[test]
    fn career_karma_is_there_once_in_play() {
        let (rules, mut character) = rules_and_human();
        assert!(!standard(&rules, &character).contains("Career Karma"));
        character.career = Some(persona_sr5_core::character::Career {
            created: Box::new(character.clone()),
            log: Vec::new(),
        });
        persona_sr5_core::edit::add_reward(&mut character, "Run".into(), 4321, 0);
        let html = standard(&rules, &character);
        let line = &html[html.find("Career Karma").unwrap()..];
        assert!(line[..line.find("</tr>").unwrap()].contains("4321"));
    }

    #[derive(Serialize)]
    struct Given {
        sheet: Sheet,
        trade: &'static str,
        look: &'static str,
        paper: (f32, f32),
        /// Chapters that are only there if asked for.
        extras: &'static [&'static str],
    }

    /// A script finds a mistake only where it runs, so this one has something of all chapters.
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
        // Nothing is told of the second one.
        let unknown = Contact {
            connection: 0,
            loyalty: 0,
            ..contact("")
        };
        character.contacts = vec![contact("Fixer"), unknown];
        let low = "id = \"lifestyle/low\"\nname = \"Attic\"";
        character.lifestyles = vec![toml::from_str(low).unwrap()];
        // By itself, as the sheet has a dracoform only for a character without errors.
        let mut drake = persona_sr5_core::edit::new_character(&rules, None).unwrap();
        drake.attributes.insert(Attribute::Magic, 1);
        drake.rules = toml::from_str("books = [\"book/hs\", \"book/rf\"]").unwrap();
        let quality = "id = \"quality/drake\"\ndrake-type = \"drake-type/western\"";
        drake.qualities = vec![toml::from_str(quality).unwrap()];
        assert!(drake.check(&rules).is_empty(), "{:?}", drake.check(&rules));

        let folder = persona_sr5_core::rules::data_dir().join("play-sheet");
        for (trade, look, paper, language) in [
            ("technomancer", "day", (595.0, 842.0), Language::English),
            ("mage", "night", (612.0, 792.0), Language::German),
            ("face", "ink", (612.0, 1008.0), Language::German),
        ] {
            language.during(|| {
                let tr = |english: &str| {
                    let known = translated(english);
                    let needed = Language::in_use() == Language::German;
                    assert!(known.is_some() || !needed, "no German for {english:?}");
                    known.unwrap_or(english).to_owned()
                };
                let mut titles = Vec::new();
                for character in [&character, &drake] {
                    let given = Given {
                        sheet: Sheet::of(&rules, character),
                        trade,
                        look,
                        paper,
                        extras: &["how-to-roll", "called-shots"],
                    };
                    let pdf = persona_sr5_print::draw(&folder, &given, tr, "Zoë", look == "ink");
                    let pdf = pdf.unwrap_or_else(|error| panic!("{error}"));
                    let pdf = lopdf::Document::load_mem(&pdf).unwrap();
                    titles.extend(pdf.objects.values().filter_map(|object| {
                        let title = object.as_dict().ok()?.get(b"Title").ok()?;
                        lopdf::decode_text_string(title).ok()
                    }));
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
                    "Magic",
                    "Resonance",
                    "Dracoform",
                    "Persona",
                    "Matrix actions",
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
                    assert!(titles.contains(&tr(chapter)), "{chapter}: {titles:?}");
                }
            });
        }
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
        let folder = persona_sr5_core::rules::data_dir().join("play-sheet");
        let one = [
            "samurai",
            "infiltrator",
            "decker",
            "rigger",
            "shaman",
            "adept",
        ];
        let one = one.map(|trade| (trade, &character, 792.0, 1));
        // A low page is full sooner.
        for (trade, character, height, panels) in
            one.into_iter().chain([("adept", &crowded, 560.0, 2)])
        {
            let given = Given {
                sheet: Sheet::of(&rules, character),
                trade,
                look: "day",
                paper: (612.0, height),
                extras: &[],
            };
            PANELS.store(0, Relaxed);
            let pdf = persona_sr5_print::draw(&folder, &given, count_panels, "A", false);
            pdf.unwrap_or_else(|error| panic!("{trade}: {error}"));
            assert_eq!(PANELS.load(Relaxed), panels, "{trade}");
        }
    }

    #[test]
    fn long_lists_go_on_over_the_page() {
        let (rules, mut character) = rules_and_human();
        let pages = |character: &Character, paper| {
            let pdf = pdf(&standard(&rules, character), paper).unwrap();
            assert!(pdf.starts_with(b"%PDF"));
            let text = String::from_utf8_lossy(&pdf).replace("/Type /Pages", "");
            text.matches("/Type /Page").count()
        };
        for paper in Paper::ALL {
            assert_eq!(pages(&character, paper), 1, "{paper:?}");
        }
        // Beside another column, where the renderer may cut off what doesn't fit.
        character.contacts = (0..150).map(|i| contact(&i.to_string())).collect();
        assert!(pages(&character, Paper::A4) >= 4);
    }

    #[test]
    fn a_group_may_be_in_both_halves() {
        let group = |title: &str, entries: &[i32]| context! { title, entries => entries.to_vec() };
        let shown = |groups| {
            let halves = halves(groups).unwrap().into_iter();
            let halves = halves.map(|half| {
                let groups = half.iter();
                let groups = groups.map(|g| {
                    let of = |name| g.get_attr(name).unwrap();
                    format!("{}{}", of("title"), of("entries"))
                });
                groups.collect::<Vec<_>>().join(" ")
            });
            halves.collect::<Vec<_>>()
        };
        let split = shown(vec![group("a", &[1]), group("b", &[2, 3, 4, 5])]);
        assert_eq!(split, ["a[1] b[2]", "b[3, 4, 5]"]);
        assert_eq!(shown(vec![group("a", &[1])]), ["a[1]", ""]);
        assert_eq!(shown(Vec::new()), ["", ""]);
    }

    #[test]
    fn notes_stand_by_their_values() {
        let (rules, mut character) = rules_and_human();
        let line = |character: &Character| {
            let html = standard(&rules, character);
            let start = html.find("Toxin Resistance").unwrap();
            html[start..start + html[start..].find("</tr>").unwrap()].to_owned()
        };
        assert!(!line(&character).contains("class=\"note\""));
        let allergy =
            "id = \"quality/allergy\"\nparts = { prevalence = \"common\", severity = \"mild\" }";
        character.qualities = vec![toml::from_str(allergy).unwrap()];
        assert_eq!(line(&character).matches("class=\"note\"").count(), 2);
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
        let html = plain(&standard(&rules, &character));
        // Below the skill only, which shows neither value.
        for note in ["+1 DV (Critical Strike", "+1 limit (Enhanced Accuracy"] {
            assert_eq!(html.matches(note).count(), 1, "{note}");
        }
    }

    #[test]
    fn untrained_skills_show_their_attribute() {
        let (rules, mut character) = rules_and_human();
        character.attributes.insert(Attribute::Agility, 4);
        let html = standard(&rules, &character);
        let shown = |name, attribute, dice| {
            let of = format!("{name} <span class=\"small\">{attribute}</span> <b>{dice}</b>");
            html.contains(&of)
        };
        assert!(shown("Archery", "AGI", 3));
        // Another attribute may leave dice.
        assert!(shown("Hacking", "LOG", 0));
        // It can't be defaulted.
        assert!(!html.contains("Spellcasting"));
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

    /// Without what keeps words whole.
    fn plain(html: &str) -> String {
        html.replace("<span class=\"whole\">", "")
            .replace("</span>", "")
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
        let html = standard(&rules, &character);
        let cells = |name: &str| {
            let (_, after) = html.split_once(&format!("<b>{name}</b>")).unwrap();
            let row = after.split("</tr>").next().unwrap();
            let cells = row.split("<td").skip(1);
            let cells = cells.map(|c| {
                let (_, cell) = c.split_once('>').unwrap();
                cell.split("</td>").next().unwrap().to_owned()
            });
            (row.to_owned(), cells.collect::<Vec<_>>())
        };
        let (row, ball) = cells("Manaball");
        assert!(row.contains("Direct"));
        let values = ["M", "LOS (A)", "Net hits P", "I", "F"];
        assert_eq!(ball[2..7], values);
        let damage = |name| plain(&cells(name).1[4]);
        assert_eq!(damage("Claw"), "F - 2 + net hits P, AP -F - 4");
        assert_eq!(damage("Manablade"), "F + net hits P, no armor");
        assert_eq!(damage("Radiation Beam"), "F + net hits P, no armor");
        assert!(html.contains("Allergy to sunlight"));
        // Damage is for spells that do some.
        let values = ["Essence", "T", "–", "P", "F - 4"];
        let heal = cells("Heal").1;
        assert_eq!([&heal[0], &heal[3], &heal[4], &heal[5], &heal[6]], values);
        // What the keywords and codes in use mean, and no others.
        let rule = |keyword: &str| {
            let (_, after) = html.split_once(&format!("<b>{keyword}:</b>"))?;
            after.split("</div>").next()
        };
        assert!(rule("Essence").unwrap().contains("Essence 4.3"));
        assert!(rule("Material link").unwrap().contains("hair or blood"));
        assert_eq!(rule("Realistic"), None);
        assert!(html.contains("<b>Duration:</b> I = Instant, P = Permanent, S = Sustained ·"));
        assert!(cells("Curse").0.contains("Material link, Spell"));
        let values = ["Device", "I", "L + 1"];
        assert_eq!(cells("Puppeteer").1[1..4], values);
        assert!(html.contains("<b>Duration:</b> I = Instant · <b>Fading:</b> L = Level<"));
        assert!(!html.contains("Resonance actions"));

        let magic = character.magic.as_mut().unwrap();
        magic.kind = "magic-type/technomancer".into();
        character.attributes.insert(Attribute::Resonance, 5);
        character.skills = vec![SkillPick {
            id: "skill/software".into(),
            rating: 3,
            ..Default::default()
        }];
        let html = standard(&rules, &character);
        let (_, after) = html.split_once("<b>Thread Complex Form</b>").unwrap();
        let row = after.split("</tr>").next().unwrap();
        assert!(row.contains("Software + RES [Level]") && row.contains(">8<"));
        assert!(html.contains("Fading"));

        let magic = character.magic.as_mut().unwrap();
        magic.sprites = vec![SpritePick {
            id: "sprite/courier".into(),
            tasks: 3,
        }];
        let html = standard(&rules, &character);
        let (_, after) = html.split_once("<b>Courier Sprite</b>").unwrap();
        let row = after.split("</tbody>").next().unwrap();
        // Tasks, Level, dice and Sleaze.
        for value in ["<td>3</td><td>5</td>", ">10<", "<td>8</td>", "11 + 4D6"] {
            assert!(row.contains(value), "{value}");
        }
        assert!(plain(row).contains("Cookie: Hacking + Level [Sleaze 8], 10 dice"));
        assert_eq!(row.matches("class=\"box").count(), 11);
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
        let sheet = toml::Value::try_from(Sheet::of(&rules, &character)).unwrap();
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
        assert_eq!(
            ball["words"]["range"].as_str(),
            Some("Line of sight (Area)")
        );
        assert_eq!(
            ball["words"]["damage"].as_str(),
            Some("Force + net hits P, AP -Force")
        );
        assert_eq!(names(&sheet["rituals"][0]["rules"]), ["Anchored"]);
        let activated = [0, 1].map(|i| sheet["powers"][i]["activated"].as_bool().unwrap());
        assert_eq!(activated, [false, true]);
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
        let text = plain(&standard(&rules, &character));
        assert!(text.contains("Further spirits"));
        assert!(text.contains("1: Structured Spellcasting"));
        assert!(!text.contains("Magical groups"));
        // The spell's, and the preparation's as printed.
        assert_eq!(text.matches("F - 5").count(), 1);
        assert_eq!(text.matches("F - 4").count(), 1);

        // A broken stricture makes both harder.
        let group = r#"name = "Lodge"
            dues = 50
            strictures = { secrecy = true, dues = false }"#;
        let magic = character.magic.as_mut().unwrap();
        magic.groups.push(toml::from_str(group).unwrap());
        let text = plain(&standard(&rules, &character));
        assert_eq!(text.matches("F - 5").count(), 0);
        assert_eq!(text.matches("F - 3").count(), 1);
        for shown in ["Magical groups", "Lodge", "50¥ a month", "Secrecy (broken)"] {
            assert!(text.contains(shown), "{shown}");
        }
    }

    #[test]
    fn a_sheet_can_be_in_german() {
        let (rules, mut character) = rules_and_human();
        let magic = r#"
            type = "magic-type/magician"
            spell = [{ id = "spell/manaball" }, { id = "spell/claw" }]
        "#;
        character.magic = Some(toml::from_str(magic).unwrap());
        let html = Language::German.during(|| standard(&rules, &character));
        let shown = plain(&html);
        for text in [
            "<html lang=\"de\">",
            ">Übersicht<",
            "KS - 2 + Nettoerfolge K, DK\u{a0}-KS - 4",
            "S = Sofort",
            "BF = Blickfeld",
            ">Reichw.<",
            "Körperliches Limit",
        ] {
            assert!(shown.contains(text), "{text}");
        }
        assert!(!shown.contains("Overview") && !shown.contains("LOS"));
        assert_eq!(Language::in_use(), Language::English);
    }

    #[test]
    fn qualities_of_the_metatype_have_a_tag() {
        let (rules, mut character) = rules_and_human();
        assert!(!standard(&rules, &character).contains(">Meta<"));
        character.metatype = "metatype/troll".into();
        let html = standard(&rules, &character);
        assert!(html.contains("<b>Dermal Armor</b> <span class=\"tag origin\">Meta</span>"));
        assert!(!html.contains("From Troll"));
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
        let html = standard(&rules, &character);
        let about = |name: &str| {
            let (_, after) = html.split_once(&format!("<b>{name}</b>")).unwrap();
            after.split("<b>").next().unwrap().to_owned()
        };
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
            assert!(standard(&rules, &character).contains(text), "{mentor}");
        }
    }
}
