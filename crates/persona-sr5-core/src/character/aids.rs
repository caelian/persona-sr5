use super::*;
use crate::rules::Aid;

const IMPROVED_SENSE: &str = "adept-power/improved-sense";

impl Character {
    /// Whether a sense the character has, or gear that is not stowed, brings the aid; that of a
    /// vehicle or drone doesn't count.
    pub fn has_aid(&self, rules: &Rules, aid: Aid) -> bool {
        // The quality, the sense of the adept power, and the gear.
        let (quality, sense, gear): (_, _, &[&str]) = match aid {
            Aid::LowLight => (
                "quality/low-light-vision",
                "low-light-vision",
                &["vision/low-light", "cyber/low-light-vision"],
            ),
            Aid::Thermographic => (
                "quality/thermographic-vision",
                "thermographic-vision",
                &["vision/thermographic", "cyber/thermographic-vision"],
            ),
            Aid::FlareCompensation => (
                "",
                "flare-compensation",
                &["vision/flare-compensation", "cyber/flare-compensation"],
            ),
            Aid::Ultrasound => ("", "", &["sensor/ultrasound", "cyber/ultrasound-sensor"]),
            Aid::Magnification => (
                "",
                "vision-magnification",
                &["vision/magnification", "cyber/vision-magnification"],
            ),
            Aid::Smartlink => return self.smartlink(rules).is_some(),
        };
        let mut powers = self.active_powers(rules).into_iter();
        let own = self.gear.iter();
        let own = own.filter(|p| !p.stowed && p.vehicle(rules).is_none());
        self.quality_ids(rules).contains(quality)
            || powers.any(|p| {
                p.pick.id == IMPROVED_SENSE && p.pick.detail == Some(Picked::listed(sense))
            })
            || own.flat_map(GearPick::all).any(|p| gear.contains(&&*p.id))
    }
}
