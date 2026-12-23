use serde::Deserialize;

/// Something bought with nuyen, Core p.416-475, GRW p.418-474.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Gear {
    pub id: String,
    pub category: GearCategory,
    /// Lowest and highest Rating; absent = the item has none.
    pub ratings: Option<[u8; 2]>,
    /// Nuyen for `pack` of them.
    pub cost: Formula,
    /// Absent = freely sold.
    #[serde(default)]
    pub avail: Formula,
    /// Absent = legal.
    pub legality: Option<Legality>,
    /// Its availability adds to that of the item it goes into.
    #[serde(default)]
    pub adds_avail: bool,
    pub device_rating: Option<u8>,
    /// The Rating is the Device Rating.
    #[serde(default)]
    pub rated_device: bool,
    #[serde(default = "one")]
    pub pack: u8,
    pub choice: Option<GearChoice>,
    /// Usual details to choose from, any other is allowed too; named in the texts.
    #[serde(default)]
    pub suggestions: Vec<String>,
    /// Bought only as part of such an item; absent = on its own.
    pub fits: Option<Fits>,
    /// Built in: covered by its cost and availability, so never picked with it.
    #[serde(default)]
    pub includes: Vec<String>,
    /// Built in, but no item by itself: ids of gear features.
    #[serde(default)]
    pub features: Vec<String>,
}

/// Something gear has built in; its wording is in the texts.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GearFeature {
    pub id: String,
}

fn one() -> u8 {
    1
}

impl Gear {
    /// Nuyen for one pack at `rating`.
    pub fn cost_at(&self, rating: Option<u8>) -> u32 {
        self.cost.at(self.step(rating), rating)
    }

    pub fn avail_at(&self, rating: Option<u8>) -> u32 {
        self.avail.at(self.step(rating), rating)
    }

    pub fn device_rating_at(&self, rating: Option<u8>) -> Option<u8> {
        if self.rated_device {
            rating
        } else {
            self.device_rating
        }
    }

    /// The place of `rating` in a list with one value per rating.
    fn step(&self, rating: Option<u8>) -> usize {
        let lowest = self.ratings.map_or(0, |[min, _]| min);
        usize::from(rating.unwrap_or(0).saturating_sub(lowest))
    }

    pub fn goes_into(&self, other: &Gear) -> bool {
        match &self.fits {
            None => false,
            Some(Fits::Item(id)) => *id == other.id,
            // Parts share the category of what they go into.
            Some(Fits::Category(category)) => *category == other.category && other.fits.is_none(),
        }
    }

    /// What is wrong with the entry by itself.
    pub(super) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.ratings.is_some_and(|[min, max]| min == 0 || min > max) {
            problems.push("`ratings` go up from at least 1".to_owned());
        }
        for (key, formula) in [("cost", &self.cost), ("avail", &self.avail)] {
            match (formula, self.ratings) {
                (Formula::Flat(_), _) | (Formula::PerRating { .. }, Some(_)) => {}
                (Formula::List(values), Some([min, max]))
                    if values.len() == usize::from(max.saturating_sub(min)) + 1 => {}
                (Formula::List(_), Some(_)) => {
                    problems.push(format!("`{key}` needs one value per rating"));
                }
                (_, None) => problems.push(format!("`{key}` by rating needs `ratings`")),
            }
        }
        if self.rated_device && (self.ratings.is_none() || self.device_rating.is_some()) {
            problems.push("`rated-device` needs `ratings` and no `device-rating`".to_owned());
        }
        if self.pack == 0 {
            problems.push("`pack` is at least 1".to_owned());
        }
        if self.adds_avail && self.fits.is_none() {
            problems.push("`adds-avail` goes with `fits`".to_owned());
        }
        if !self.suggestions.is_empty() && self.choice != Some(GearChoice::Detail) {
            problems.push("`suggestions` need a `detail` choice".to_owned());
        }
        problems
    }
}

/// A cost or availability.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Formula {
    Flat(u32),
    #[serde(rename_all = "kebab-case")]
    PerRating {
        #[serde(default)]
        base: u32,
        per_rating: u32,
    },
    /// One value per rating, from the lowest.
    List(Vec<u32>),
}

impl Default for Formula {
    fn default() -> Self {
        Formula::Flat(0)
    }
}

impl Formula {
    fn at(&self, step: usize, rating: Option<u8>) -> u32 {
        match self {
            Formula::Flat(n) => *n,
            Formula::PerRating { base, per_rating } => {
                base + per_rating * u32::from(rating.unwrap_or(0))
            }
            Formula::List(values) => values.get(step).copied().unwrap_or(0),
        }
    }
}

/// In the order the character's gear is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GearCategory {
    Commlinks,
    Cyberdecks,
    RiggerConsoles,
    Accessories,
    RfidTags,
    Communications,
    Programs,
    Software,
    Identification,
    Tools,
}

/// Core p.419, GRW p.421; the stricter one is the greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Legality {
    Restricted,
    Forbidden,
}

/// What each purchase names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GearChoice {
    /// An active skill.
    Skill,
    /// Free text, e.g. the name on a fake SIN.
    Detail,
}

/// What a part goes into.
#[derive(Debug, PartialEq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fits {
    Category(GearCategory),
    Item(String),
}
