//! Who the character is to others: reputation, identities and homes.

use super::sheet::{Line, known_gear, line, times_text};
use super::*;
use persona_sr5_core::character::LifestylePick;
use persona_sr5_core::rules::LifestyleCategory;

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Reputation {
    street_cred: u8,
    notoriety: u8,
    public_awareness: u8,
}

#[derive(Debug, PartialEq, Serialize)]
pub(super) struct Identity {
    /// "SIN: National", "Fake SIN"
    kind: String,
    /// Who issued a real one, or whose a fake one is.
    name: String,
    /// `None` for a real one.
    rating: Option<u8>,
    burned: bool,
    licenses: Vec<License>,
}

#[derive(Debug, PartialEq, Serialize)]
struct License {
    name: String,
    rating: u8,
}

#[derive(Debug, Serialize)]
pub(super) struct Home {
    /// "Low"
    lifestyle: String,
    /// What the player calls it.
    name: Option<String>,
    /// "2,000¥ a month", "3 months paid"
    costs: Vec<String>,
    options: Vec<String>,
    /// Without Run Faster there are none.
    levels: Vec<Level>,
}

#[derive(Debug, Serialize)]
struct Level {
    label: &'static str,
    level: i16,
    about: Vec<String>,
}

impl Reputation {
    pub(super) fn of(rules: &Rules, character: &Character) -> Self {
        Self {
            street_cred: character.street_cred().total(),
            notoriety: character.notoriety(rules).total(),
            public_awareness: character.public_awareness(rules).total(),
        }
    }
}

/// What there is to say about the looks.
pub(super) fn looks(character: &Character) -> Vec<Line> {
    let looks = character.looks.iter();
    looks.map(|(look, text)| line(look.name(), text)).collect()
}

pub(super) fn paragraphs(text: &str) -> Vec<String> {
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    lines.map(str::to_owned).collect()
}

pub(super) fn identities(rules: &Rules, character: &Character) -> Vec<Identity> {
    let sinner = "quality/sinner-layered";
    let picked = character.qualities.iter().filter(|q| q.id == sinner);
    let picked = picked.map(|q| (q.parts.get("sin"), q.detail.clone()));
    let granted = character.granted_qualities(rules).into_iter();
    let granted = granted.filter(|g| g.id == sinner);
    let granted = granted.map(|g| (g.parts.get("sin"), g.detail.map(Picked::listed)));
    let real = picked.chain(granted).map(|(sin, detail)| {
        let named = |choice: &str| choice_name(rules, "qualities", sinner, choice);
        let of = sin.map(|kind| named(kind));
        Identity {
            kind: [Some(named("sin")), of]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(": "),
            name: detail.as_ref().map_or(String::new(), |d| {
                detail_name(rules, ("qualities", sinner), d)
            }),
            rating: None,
            burned: false,
            licenses: Vec::new(),
        }
    });
    let name = |pick: &GearPick| {
        let name = gear_detail(rules, pick).unwrap_or_default();
        times_text(name, pick.amount(rules))
    };
    let fakes = known_gear(rules, character).filter(|(pick, _)| pick.is_fake_sin());
    let fakes = fakes.map(|(pick, _)| Identity {
        kind: display_name(rules, "gear", &pick.id),
        name: name(pick),
        rating: Some(pick.rating.unwrap_or(1)),
        burned: pick.burned,
        licenses: pick
            .with
            .iter()
            .map(|license| License {
                name: name(license),
                rating: license.rating.unwrap_or(1),
            })
            .collect(),
    });
    real.chain(fakes).collect()
}

pub(super) fn homes(rules: &Rules, character: &Character) -> Vec<Home> {
    let costs = character.lifestyle_costs(rules);
    let homes = character.lifestyles.iter().zip(&costs);
    let homes = homes.enumerate().map(|(i, (pick, cost))| {
        // What is owed for homes since lost has no other place.
        let creditor = if i == 0 { owed(character, None) } else { 0 };
        let debt = pick.owed.saturating_add(creditor);
        let debt = (debt > 0).then(|| tr!("Rent owed: {nuyen}", nuyen = nuyen(debt)));
        let paid = counted(pick.months.into(), tr!("month"), tr!("months"));
        let levels = LifestyleCategory::ALL.map(|category| {
            let (short, about) = category_text(rules, character, pick, category);
            Level {
                label: category.name(),
                level: pick.level_now(rules, category),
                about: std::iter::once(short)
                    .chain(about.lines().map(str::to_owned))
                    .collect(),
            }
        });
        Home {
            lifestyle: display_name(rules, "lifestyles", &pick.id),
            name: Some(pick.name.clone()).filter(|name| !name.is_empty()),
            costs: match pick.permanent {
                true => vec![tr!("permanent").into()],
                false => vec![a_month(cost.month), tr!("{months} paid", months = paid)],
            }
            .into_iter()
            .chain(debt)
            .collect(),
            options: home_options(rules, pick),
            levels: if advanced(character) {
                levels.into()
            } else {
                Vec::new()
            },
        }
    });
    homes.collect()
}

/// The options and entertainments of a home.
fn home_options(rules: &Rules, pick: &LifestylePick) -> Vec<String> {
    let options = pick.options.iter();
    let options = options.map(|id| display_name(rules, "lifestyle-options", id));
    let fun = pick.entertainments.iter();
    options
        .chain(fun.map(|e| entertainment_label(rules, e)))
        .collect()
}

/// What has to be paid besides the homes.
pub(super) fn expenses(rules: &Rules, character: &Character) -> Vec<Line> {
    let all = super::super::lifestyles::expenses(rules, character).into_iter();
    all.map(|(label, cost)| line(label, a_month(cost)))
        .collect()
}

fn a_month(cost: u32) -> String {
    tr!("{label} a month", label = nuyen(cost))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identities_have_their_licenses() {
        let (rules, mut character) = with_gear(
            r#"gear = [{ id = "identity/fake-sin", rating = 4, burned = true, detail = { custom = "Jane Doe" }, with = [
                { id = "identity/fake-license", rating = 3, detail = "firearms" }] }]"#,
        );
        let sinner = "id = \"quality/sinner-layered\"\ndetail = { custom = \"UCAS\" }\nparts.sin = \"criminal\"";
        character.qualities = vec![toml::from_str(sinner).unwrap()];
        let [real, fake] = &identities(&rules, &character)[..] else {
            panic!("not two")
        };
        assert_eq!((&*real.kind, &*real.name), ("SIN: Criminal", "UCAS"));
        assert_eq!((&*fake.name, fake.rating), ("Jane Doe", Some(4)));
        assert!(fake.burned && !real.burned);
        let license = &fake.licenses[0];
        assert_eq!(
            (&*license.name, license.rating),
            ("Possession of firearms", 3)
        );
        // A criminal SIN is known.
        assert_eq!(Reputation::of(&rules, &character).notoriety, 1);
        character.qualities[0] = toml::from_str("id = \"quality/ex-con\"").unwrap();
        let given = &identities(&rules, &character)[0];
        assert_eq!(
            (&*given.kind, &*given.name),
            ("SIN: Criminal", "Local prison corporation")
        );
    }

    #[test]
    fn street_cred_is_a_tenth_of_all_karma() {
        let (rules, mut character) = rules_and_human();
        assert_eq!(Reputation::of(&rules, &character).street_cred, 0);
        character.career = Some(persona_sr5_core::character::Career::new(character.clone()));
        let run = persona_sr5_core::character::Entry {
            karma: 29,
            ..Default::default()
        };
        persona_sr5_core::edit::add_reward(&mut character, run);
        assert_eq!(Reputation::of(&rules, &character).street_cred, 2);
    }

    #[test]
    fn homes_have_levels_with_run_faster() {
        let (rules, mut character) = rules_and_human();
        let low = "id = \"lifestyle/low\"\nname = \"Attic\"\nmonths = 2";
        character.lifestyles = vec![toml::from_str(low).unwrap()];
        let home = homes(&rules, &character).remove(0);
        assert_eq!(home.costs, ["2,000¥ a month", "2 months paid"]);
        assert_eq!(home.name.as_deref(), Some("Attic"));
        let mut owing = character.clone();
        owing.lifestyles[0].owed = 2000;
        let mut career = persona_sr5_core::character::Career::new(character.clone());
        career.debt = 500;
        owing.career = Some(career);
        assert_eq!(homes(&rules, &owing)[0].costs[2], "Rent owed: 2,500¥");
        assert!(home.levels.is_empty());
        character.rules = toml::from_str("books = [\"book/rf\"]").unwrap();
        let home = homes(&rules, &character).remove(0);
        assert_eq!(home.levels.len(), 3);
        assert_eq!(home.levels[0].about[0], "Fatigue 2S");
    }
}
