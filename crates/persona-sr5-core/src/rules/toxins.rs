use serde::{Deserialize, Serialize};

use super::Effect;

/// How a substance gets into the body, Core p.408, GRW p.410.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Vector {
    Contact,
    Ingestion,
    Inhalation,
    Injection,
}

/// Core p.408-410, GRW p.410-412. What it does besides damage is in the item's features.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Toxin {
    pub power: u8,
    /// Changes the Rating of what protects from it, as AP does with armor.
    #[serde(default)]
    pub penetration: i8,
    #[serde(default)]
    pub speed: Speed,
    /// Absent = it does none.
    pub damage: Option<ToxinDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToxinDamage {
    Physical,
    Stun,
}

/// How long a substance takes to work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Speed {
    /// At the end of the Combat Turn so many after this one; 0 = at once.
    Turns(u8),
    Minutes {
        minutes: u8,
    },
}

impl Default for Speed {
    fn default() -> Self {
        Speed::Turns(0)
    }
}

/// Core p.411-413, GRW p.413-415.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Drug {
    #[serde(default)]
    pub speed: Speed,
    pub duration: Duration,
    /// While it lasts.
    #[serde(default)]
    pub effects: Vec<Effect>,
    /// For as long again after that.
    #[serde(default)]
    pub afterwards: Vec<Effect>,
    /// Boxes of Stun damage once it wears off, which nothing resists.
    #[serde(default)]
    pub crash: u8,
}

impl Drug {
    /// Whether it changes any value once it has worn off.
    pub fn has_aftermath(&self) -> bool {
        !self.afterwards.is_empty() || self.crash > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Duration {
    /// Less the user's Body, at least 1: `hours_left`.
    Hours(u8),
    /// 10 x 1D6 minutes.
    TensOfMinutes,
    Days(u8),
}

impl Duration {
    /// Of `Hours(most)` for a user with this Body.
    pub fn hours_left(most: u8, body: u8) -> u8 {
        most.saturating_sub(body).max(1)
    }
}

/// How hard a substance or a chip is to give up, Core p.414-415, GRW p.416-417.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Addiction {
    pub kind: Dependency,
    pub rating: u8,
    pub threshold: u8,
}

/// Decides what resists it: Logic or Body with Willpower, or each in a test of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Dependency {
    Psychological,
    Physiological,
    Both,
}
