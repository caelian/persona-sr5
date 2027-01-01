use persona_sr5_core::character::{Character, QualityPick};
use persona_sr5_core::described::{mentor_overview, quality_texts};
use persona_sr5_core::edit::allowed;
use persona_sr5_core::names::display_name;
use persona_sr5_core::rules::{Category, Rules};
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};

const PAGE: usize = 50;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Search {
    /// Of the character whose books and rule options count. Not needed while only one is open.
    pub handle: Option<u32>,
    /// E.g. `qualities`, `spells`, `gear`, `books`.
    pub category: Option<String>,
    /// Part of the id or of the name in any language; absent for all.
    pub text: Option<String>,
    /// Leave out what the character's books don't allow.
    #[serde(default)]
    pub only_allowed: bool,
    /// How many matches to skip: an answer has at most 50.
    #[serde(default)]
    pub offset: usize,
}

/// The entries of a category, or an error that names the categories.
fn entries(rules: &Rules, category: &str) -> Result<Vec<(String, Value)>, String> {
    let categories = rules.categories();
    if !categories.contains(category) {
        let names: Vec<_> = categories.into_iter().collect();
        return Err(format!(
            "unknown category `{category}`, there are: {}",
            names.join(", ")
        ));
    }
    let entries = rules.entries(category).into_iter();
    entries
        .map(|(id, entry)| Ok((id, serde_json::to_value(entry).map_err(|e| e.to_string())?)))
        .collect()
}

/// The entry's text in every language, by language: none in a category without names, such as
/// `books`.
fn texts(rules: &Rules, category: Option<Category>, id: &str) -> Map<String, Value> {
    let texts = rules.texts.iter();
    texts
        .filter_map(|(lang, texts)| Some((lang.clone(), json!(texts.get(&category?)?.get(id)?))))
        .collect()
}

pub fn search(
    rules: &Rules,
    character: Option<&Character>,
    search: &Search,
) -> Result<Value, String> {
    let Some(category) = &search.category else {
        return Ok(json!({ "categories": rules.categories() }));
    };
    let wanted = search.text.as_deref().unwrap_or_default().to_lowercase();
    let named = Category::named(category);
    let mut found = Vec::new();
    for (id, entry) in entries(rules, category)? {
        let texts = texts(rules, named, &id);
        // Books have their name in the data.
        let name = match (entry["name"].as_str(), named) {
            (Some(name), _) => name.to_owned(),
            (None, Some(category)) => display_name(rules, category, &id),
            (None, None) => id.clone(),
        };
        let mut names = texts.values().filter_map(|t| t["name"].as_str());
        let matches = |name: &str| name.to_lowercase().contains(&wanted);
        if !(matches(&id) || matches(&name) || names.any(matches)) {
            continue;
        }
        let mut row = json!({ "id": id, "name": name });
        if let (Some(text), Some(category)) = (texts.get("en"), named) {
            if let Some(source) = text.get("source") {
                row["source"] = source.clone();
            }
            if let Some(character) = character {
                let allowed = allowed(rules, character, category, &id);
                if search.only_allowed && !allowed {
                    continue;
                }
                row["allowed"] = allowed.into();
            }
        }
        found.push(row);
    }
    let total = found.len();
    let page: Vec<_> = found.into_iter().skip(search.offset).take(PAGE).collect();
    Ok(json!({ "total": total, "entries": page }))
}

pub fn show(rules: &Rules, category: &str, ids: &[String]) -> Result<Value, String> {
    let named = Category::named(category);
    let mut entries = entries(rules, category)?;
    let shown = ids.iter().map(|id| {
        let i = entries.iter().position(|(other, _)| other == id);
        let (id, values) = entries
            .swap_remove(i.ok_or_else(|| format!("no `{id}` in {category}, or named twice"))?);
        let texts = texts(rules, named, &id);
        let mut shown = json!({ "id": id, "values": values, "texts": texts });
        // In words, as far as it says so without the choices made for it.
        let does = match named {
            Some(Category::Qualities) => quality_texts(
                rules,
                &QualityPick {
                    id: id.clone().into(),
                    ..Default::default()
                },
            ),
            Some(Category::MentorSpirits) => mentor_overview(rules, &id),
            _ => Vec::new(),
        };
        if !does.is_empty() {
            shown["does"] = json!(does);
        }
        Ok(shown)
    });
    shown.collect()
}
