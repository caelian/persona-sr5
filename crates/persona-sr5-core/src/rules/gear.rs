use super::{Effect, PoolTarget, SkillRef};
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
    /// The buyer pays anything from `cost` to this.
    pub max_cost: Option<u32>,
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
    /// Its Rating is always that of what it goes into.
    #[serde(default)]
    pub host_rated: bool,
    #[serde(default = "one")]
    pub pack: u8,
    pub choice: Option<GearChoice>,
    /// Usual details to choose from, any other is allowed too; named in the texts.
    #[serde(default)]
    pub suggestions: Vec<String>,
    /// Bought as part of such an item; absent = only on its own.
    pub fits: Option<Fits>,
    /// Bought on its own too, besides what it `fits`.
    #[serde(default)]
    pub sold_alone: bool,
    /// The part its host has to have as well.
    pub needs: Option<String>,
    /// The kinds of parts it takes.
    #[serde(default)]
    pub takes: Vec<PartKind>,
    /// The highest Rating of a sensor in it, Core p.446, GRW p.450.
    pub sensor_max: Option<u8>,
    /// Room for parts; absent = parts need none.
    pub capacity: Option<Formula>,
    /// Capacity it uses in its host.
    #[serde(default)]
    pub slots: Formula,
    /// Armor Rating; only the highest one worn counts.
    pub armor: Option<u8>,
    /// Adds to the armor worn, printed with a `+`.
    pub armor_bonus: Option<u8>,
    /// Put on and taken off, for what its parts do; armor and items with effects are anyway.
    #[serde(default)]
    pub worn: bool,
    /// While worn; `per-level` goes by the Rating.
    #[serde(default)]
    pub effects: Vec<Effect>,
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

    /// Capacity it uses in its host.
    pub fn slots_at(&self, rating: Option<u8>) -> u32 {
        self.slots.at(self.step(rating), rating)
    }

    /// Room for parts; `None` when they need none.
    pub fn capacity_at(&self, rating: Option<u8>) -> Option<u32> {
        let capacity = self.capacity.as_ref()?;
        Some(capacity.at(self.step(rating), rating))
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

    pub fn sold_alone(&self) -> bool {
        self.fits.is_none() || self.sold_alone
    }

    /// Whether it is put on and taken off by itself, not with its host.
    pub fn wearable(&self) -> bool {
        let by_itself = self.worn || self.armor.is_some() || !self.effects.is_empty();
        self.armor_bonus.is_some() || self.fits.is_none() && by_itself
    }

    pub fn goes_into(&self, other: &Gear) -> bool {
        match &self.fits {
            None => false,
            Some(Fits::Item(id)) => *id == other.id,
            Some(Fits::Kind(kind)) => other.takes.contains(kind),
            // Parts share the category of what they go into.
            Some(Fits::Category(category)) => *category == other.category && other.fits.is_none(),
        }
    }

    pub fn is_sensor(&self) -> bool {
        self.fits == Some(Fits::Kind(PartKind::Sensor))
    }

    /// Whether the part's Rating is not too high for it.
    pub fn takes_rating(&self, part: &Gear, rating: Option<u8>) -> bool {
        !part.is_sensor() || rating <= self.sensor_max
    }

    /// What is wrong with the entry by itself.
    pub(super) fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.ratings.is_some_and(|[min, max]| min == 0 || min > max) {
            problems.push("`ratings` go up from at least 1".to_owned());
        }
        let formulas = [
            ("cost", Some(&self.cost)),
            ("avail", Some(&self.avail)),
            ("capacity", self.capacity.as_ref()),
            ("slots", Some(&self.slots)),
        ];
        for (key, formula) in formulas {
            let Some(formula) = formula else { continue };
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
        if self.host_rated && (self.ratings.is_none() || self.fits.is_none()) {
            problems.push("`host-rated` needs `ratings` and `fits`".to_owned());
        }
        if self.sensor_max.is_some() != self.takes.contains(&PartKind::Sensor) {
            problems.push("`sensor-max` goes with taking a `sensor`".to_owned());
        }
        if let Some(max) = self.max_cost
            && !matches!(self.cost, Formula::Flat(min) if min < max)
        {
            problems.push("`max-cost` is above a flat `cost`".to_owned());
        }
        if self.fits.is_none() && (self.sold_alone || self.needs.is_some()) {
            problems.push("`sold-alone` and `needs` go with `fits`".to_owned());
        }
        let situational = |e: &Effect| {
            let (pool, when) = match e {
                Effect::Dice {
                    pool: Some(pool),
                    when,
                    ..
                }
                | Effect::Limit { pool, when, .. } => (pool, when),
                _ => return false,
            };
            when.is_some()
                && matches!(
                    pool,
                    PoolTarget::Test(_) | PoolTarget::Skill(SkillRef::Id(_))
                )
        };
        if !self.effects.iter().all(situational) {
            let problem =
                "`effects` of gear are `dice` or `limit` for a `test` or `skill` with `when`";
            problems.push(problem.to_owned());
        }
        if self.worn && self.fits.is_some() {
            problems.push("`worn` is for what is no part".to_owned());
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
    Clothing,
    Armor,
    HelmetsAndShields,
    ProtectiveGear,
    Commlinks,
    Cyberdecks,
    RiggerConsoles,
    Accessories,
    RfidTags,
    Communications,
    Optics,
    Audio,
    Sensors,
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
    /// Whatever takes such parts.
    Kind(PartKind),
}

/// What a host takes, and a part is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartKind {
    Electrochromic,
    ArmorMod,
    /// The armor modifications that shields take too.
    Protection,
    Headgear,
    Vision,
    Audio,
    /// The audio enhancement that laser microphones don't take.
    SpatialRecognizer,
    Sensor,
    SensorFunction,
}
