use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Money other than nuyen (RF p.174 / SL-DE p.178).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct Currency {
    pub id: String,
    /// None when no book has one: then the character's own counts.
    pub per_nuyen: Option<Rate>,
}

impl Currency {
    /// Corporate money, which only its own corporation takes.
    pub fn is_scrip(&self) -> bool {
        self.id.ends_with("-scrip")
    }
}

/// How much of a currency one nuyen is, to a ten-thousandth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(from = "f64", into = "f64")]
pub struct Rate(u32);

impl From<f64> for Rate {
    fn from(rate: f64) -> Self {
        Rate((rate * f64::from(Self::ONE)).round() as u32)
    }
}

impl From<Rate> for f64 {
    fn from(rate: Rate) -> Self {
        f64::from(rate.0) / f64::from(Rate::ONE)
    }
}

impl Rate {
    const ONE: u32 = 10_000;

    pub(crate) fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// What a price in nuyen comes to, the fee in percent on top; a started unit counts in full.
    pub(crate) fn cost(self, nuyen: u32, fee: u8) -> u32 {
        let parts = u128::from(nuyen) * u128::from(self.0) * (100 + u128::from(fee));
        whole(parts.div_ceil(u128::from(Self::ONE) * 100))
    }

    /// What one gets for nuyen after the fee, in whole units.
    pub(crate) fn proceeds(self, nuyen: u32, fee: u8) -> u32 {
        let parts = u128::from(nuyen) * u128::from(self.0) * kept(fee);
        whole(parts / (u128::from(Self::ONE) * 100))
    }

    /// The nuyen one gets for an amount after the fee; none without a rate.
    pub(crate) fn in_nuyen(self, amount: u32, fee: u8) -> u32 {
        let parts = u128::from(amount) * u128::from(Self::ONE) * kept(fee);
        whole(parts.checked_div(u128::from(self.0) * 100).unwrap_or(0))
    }

    /// The nuyen that pay a price in the currency, a started one in full.
    pub(crate) fn worth(self, amount: u32) -> u32 {
        let parts = u128::from(amount) * u128::from(Self::ONE);
        whole(parts.div_ceil(u128::from(self.0.max(1))))
    }
}

/// The percentage left after the fee.
fn kept(fee: u8) -> u128 {
    100 - u128::from(fee.min(100))
}

fn whole(units: u128) -> u32 {
    u32::try_from(units).unwrap_or(u32::MAX)
}
