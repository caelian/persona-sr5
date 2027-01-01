use super::skills::abbreviation;
use persona_sr5_core::names::{
    display_name, initiative_text, limit_name, matrix_attribute_name, notes, sort_key,
};
use persona_sr5_core::rules::{Attribute, Category, MatrixAttribute, ResonanceTest, Rules, Sprite};
use persona_sr5_core::tr;

/// The Resonance actions with a test, by name, each with its id.
pub(crate) fn resonance_tests(rules: &Rules) -> Vec<(String, &str, &ResonanceTest)> {
    let actions = rules.resonance_actions.iter();
    let tests = actions.filter_map(|a| {
        let name = display_name(rules, Category::ResonanceActions, &a.id);
        Some((name, a.id.as_str(), a.test.as_ref()?))
    });
    let mut tests: Vec<_> = tests.collect();
    tests.sort_by_cached_key(|(name, ..)| sort_key(name));
    tests
}

/// "Software + RES [Level]"
pub(crate) fn resonance_test_text(rules: &Rules, test: &ResonanceTest) -> String {
    let limit = test.limit.map_or(tr!("Level"), limit_name);
    let skill = display_name(rules, Category::Skills, &test.skill);
    format!("{skill} + {} [{limit}]", abbreviation(Attribute::Resonance))
}

/// What a sprite of the Level has: "Attack 6 · Sleaze 9 · …", Initiative, monitor and skills.
pub(crate) fn sprite_values(
    rules: &Rules,
    sprite: &Sprite,
    level: u8,
) -> [(&'static str, String); 4] {
    let attributes = MatrixAttribute::ALL.map(|a| {
        let value = sprite.attribute(a, level);
        format!("{} {value}", matrix_attribute_name(a))
    });
    let skills = sprite.skills.iter();
    let skills: Vec<_> = skills
        .map(|id| display_name(rules, Category::Skills, id))
        .collect();
    [
        (tr!("Matrix"), attributes.join(" · ")),
        (
            tr!("Initiative"),
            initiative_text(&sprite.initiative(level)),
        ),
        (tr!("Monitor"), Sprite::monitor(level).to_string()),
        (
            tr!("Skills"),
            tr!(
                "{skills} ({dice} dice)",
                skills = skills.join(", "),
                dice = Sprite::dice(level)
            ),
        ),
    ]
}

/// Its powers, each with its test ("Hacking + Level [Sleaze 9], 12 dice", or without a Level
/// "Hacking + Level [Sleaze]") if it has one.
pub(crate) fn sprite_powers<'a>(
    rules: &'a Rules,
    sprite: &'a Sprite,
    level: Option<u8>,
) -> impl Iterator<Item = (String, Option<String>, &'a [String])> {
    let powers = sprite.powers.iter();
    let powers = powers.filter_map(|id| rules.sprite_powers.iter().find(|p| p.id == *id));
    powers.map(move |power| {
        let test = power.test.as_ref().map(|test| {
            let skill = display_name(rules, Category::Skills, &test.skill);
            let limit = matrix_attribute_name(test.limit);
            let Some(level) = level else {
                return tr!("{skill} + Level [{limit}]", skill, limit);
            };
            let value = sprite.attribute(test.limit, level);
            let dice = Sprite::dice(level);
            tr!(
                "{skill} + Level [{limit} {value}], {dice} dice",
                skill,
                limit,
                value,
                dice
            )
        });
        let name = display_name(rules, Category::SpritePowers, &power.id);
        (name, test, notes(rules, Category::SpritePowers, &power.id))
    })
}

/// "Cookie: Hacking + Level [Sleaze 9], 12 dice · Against Intuition + Firewall · …"
pub(crate) fn sprite_power_lines(rules: &Rules, sprite: &Sprite, level: Option<u8>) -> Vec<String> {
    let powers = sprite_powers(rules, sprite, level);
    let lines = powers.map(|(name, test, notes)| {
        let texts: Vec<_> = test.into_iter().chain(notes.iter().cloned()).collect();
        format!("{name}: {}", texts.join(" · "))
    });
    lines.collect()
}
