//! What vehicles and drones are like, in the words of the book tables.

use super::*;

/// The lines "Pilot Aircraft · Handling 4 · Speed 3 · Acceleration 2" and "Body 1 · Armor 0 · …"
/// with the dice of `character` to drive it.
pub(super) fn vehicle_text<'a>(
    rules: &'a Rules,
    character: &'a Character,
    pick: &GearPick,
) -> Option<AttackText<'a>> {
    let vehicle = pick.vehicle(rules)?;
    let sensor = pick.sensor(rules)?;
    let title = display_name(rules, "skills", &vehicle.skill);
    let mut rest = vec![
        format!("Body {}", vehicle.body),
        format!("Armor {}", vehicle.armor),
        format!("Soak {}", vehicle.soak()),
        format!("Monitor {}", vehicle.monitor()),
        format!("Pilot {}", vehicle.pilot),
        format!("Sensor {sensor}"),
    ];
    rest.extend(vehicle.seats.map(|n| format!("Seats {n}")));
    let driving = [
        title.clone(),
        format!("Handling {}", road_text(vehicle.handling)),
        format!("Speed {}", road_text(vehicle.speed)),
        format!("Acceleration {}", vehicle.acceleration),
    ];
    Some(AttackText {
        title,
        lines: vec![driving.join(" · "), rest.join(" · ")],
        pool: character.vehicle_pool(rules, vehicle),
    })
}

/// "4/3" on and off the road, or one number for both.
pub(super) fn road_text([road, off]: [u8; 2]) -> String {
    if road == off {
        road.to_string()
    } else {
        format!("{road}/{off}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicles_read_like_the_table() {
        let (rules, c) = rules_and_human();
        let text = |gear: &str| {
            let pick: GearPick = toml::from_str(gear).unwrap();
            let text = vehicle_text(&rules, &c, &pick).unwrap();
            (text.lines, text.pool.is_some())
        };
        let (lines, dice) = text("id = \"vehicle/yamaha-growler\"");
        assert_eq!(
            lines,
            [
                "Pilot Ground Craft · Handling 4/5 · Speed 3/4 · Acceleration 1",
                "Body 5 · Armor 5 · Soak 10 · Monitor 15 · Pilot 1 · Sensor 1 · Seats 1"
            ]
        );
        assert!(dice);
        let drone = "id = \"drone/mct-fly-spy\"\n[[with]]\nid = \"sensor/array\"\nrating = 2";
        let (lines, dice) = text(drone);
        assert_eq!(
            lines[1],
            "Body 1 · Armor 0 · Soak 1 · Monitor 7 · Pilot 3 · Sensor 2"
        );
        // Aircraft can't be flown untrained.
        assert!(!dice);
    }
}
