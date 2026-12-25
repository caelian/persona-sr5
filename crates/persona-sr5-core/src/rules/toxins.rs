use serde::Deserialize;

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
    /// It works at the end of the Combat Turn so many after this one.
    #[serde(default)]
    pub speed: u8,
    /// Absent = it does none.
    pub damage: Option<ToxinDamage>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ToxinDamage {
    Physical,
    Stun,
}
