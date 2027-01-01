//! What the character can compile, in numbers for the Levels around their Resonance.

use super::*;
use persona_sr5_core::rules::Sprite;

/// The actions with the dice of `Sprites`.
const COMPILE: &str = "resonance-action/compile-sprite";
const REGISTER: &str = "resonance-action/register-sprite";
const DECOMPILE: &str = "resonance-action/decompile-sprite";
/// How far the Levels of the tables are from the Resonance.
const AROUND: u8 = 2;

#[derive(Debug, Serialize)]
pub(super) struct Sprites {
    resonance: u8,
    /// The highest Level.
    highest: u8,
    compiling: Handling,
    /// Only for who has learned it, as is the next.
    registering: Option<Handling>,
    decompiling: Option<Handling>,
    /// What all types have alike.
    levels: Vec<Alike>,
    types: Vec<Kind>,
    /// Boxes enough for the highest of these Levels, to fill in by hand.
    boxes: i32,
}

#[derive(Debug, Serialize)]
struct Handling {
    name: String,
    dice: i32,
    /// "Level", or "Social 5".
    limit: String,
    remarks: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Alike {
    level: u8,
    /// For all its skills and powers.
    dice: u8,
    /// Boxes.
    monitor: i32,
    /// Whether the Fading is Physical.
    physical_fading: bool,
}

/// A type of sprites.
#[derive(Debug, Serialize)]
struct Kind {
    /// Without the language, such as "courier".
    id: String,
    name: String,
    source: Option<String>,
    skills: String,
    /// Each with its test and what it does.
    powers: Vec<String>,
    levels: Vec<Values>,
}

#[derive(Debug, Serialize)]
struct Values {
    level: u8,
    /// Attack, Sleaze, Data Processing and Firewall.
    attributes: Vec<u8>,
    initiative: String,
}

impl Sprites {
    /// `None` for who can't compile.
    pub(super) fn of(rules: &Rules, character: &Character) -> Option<Self> {
        let compiling = handling(rules, character, COMPILE)?;
        let resonance = character.attribute(rules, Attribute::Resonance);
        let highest = character.highest_level(rules);
        let levels = resonance.saturating_sub(AROUND).max(1)..=(resonance + AROUND).min(highest);
        let alike = levels.clone().map(|level| Alike {
            level,
            dice: Sprite::dice(level),
            monitor: Sprite::monitor(level),
            physical_fading: level > resonance,
        });
        let types = rules.sprites.iter();
        let allows = |book: &str| character.rules.allows(book);
        let types = types.filter(|s| rules.entry_allowed(Category::Sprites, &s.id, allows));
        let types = types.map(|sprite| {
            let values = levels.clone().map(|level| Values {
                level,
                attributes: MatrixAttribute::ALL
                    .map(|a| sprite.attribute(a, level))
                    .into(),
                initiative: initiative_text(&sprite.initiative(level)),
            });
            let skills = sprite.skills.iter();
            let skills: Vec<_> = skills
                .map(|id| display_name(rules, Category::Skills, id))
                .collect();
            Kind {
                id: sprite.id.trim_start_matches("sprite/").into(),
                name: display_name(rules, Category::Sprites, &sprite.id),
                source: page_reference(rules, Category::Sprites, &sprite.id, |book| &book.code),
                skills: skills.join(", "),
                powers: sprite_power_lines(rules, sprite, None),
                levels: values.collect(),
            }
        });
        let mut types: Vec<_> = types.collect();
        types.sort_by_cached_key(|one| sort_key(&one.name));
        Some(Self {
            resonance,
            highest,
            compiling,
            registering: handling(rules, character, REGISTER),
            decompiling: handling(rules, character, DECOMPILE),
            levels: alike.collect(),
            types,
            boxes: Sprite::monitor(*levels.end()),
        })
    }

    /// Whether it has the dice of the Resonance action.
    pub(super) fn tells(&self, action: &str) -> bool {
        match action {
            COMPILE => true,
            REGISTER => self.registering.is_some(),
            DECOMPILE => self.decompiling.is_some(),
            _ => false,
        }
    }
}

/// `None` for who has not learned the skill of the action, or has no living persona.
fn handling(rules: &Rules, character: &Character, action: &str) -> Option<Handling> {
    let pool = character.resonance_pool(rules, action)?;
    let mut actions = rules.resonance_actions.iter();
    let test = actions.find(|a| a.id == action)?.test.as_ref()?;
    is_trained(rules, character, &test.skill, None).then(|| Handling {
        name: display_name(rules, Category::Skills, &test.skill),
        dice: pool.total(),
        limit: test.limit.map_or(tr!("Level").into(), |limit| {
            let value = character.limit(rules, limit).total();
            format!("{} {value}", limit_name(limit))
        }),
        remarks: left_out(rules, &pool.bonuses, &[]),
    })
}

#[cfg(test)]
mod tests;
