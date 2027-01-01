//! Properties that hold for any edits, tried on random ones. What an edit may say comes from
//! the schema agents get, so that new edits take part by themselves.

use std::collections::BTreeMap;
use std::panic::resume_unwind;

use persona_sr5_core::changes::Changes;
use schemars::schema_for;
use serde_json::Map;

use super::*;

/// Every start in `setup` once. More find rarer faults:
/// `PERSONA_RANDOM_RUNS=500 cargo test --workspace random`.
const RUNS: usize = 12;
/// How many are made in a run, and how many are tried for that: most are refused.
const EDITS: usize = 40;
const TRIES: usize = 2000;

#[test]
fn random_edits_are_saved_undone_and_never_panic() {
    let runs = std::env::var("PERSONA_RANDOM_RUNS").map_or(RUNS, |runs| runs.parse().unwrap());
    let rules = Arc::new(rules_as_written());
    let schema = Value::from(schema_for!(Edit));
    let ids = ids(&rules);
    let mut random = Random {
        state: 0,
        schema: &schema,
        ids: &ids,
        kinds: BTreeMap::new(),
        tried: Vec::new(),
        made: BTreeMap::new(),
        own: Vec::new(),
    };
    for run in 0..runs {
        let mut made = Vec::new();
        let result = catch_unwind(AssertUnwindSafe(|| {
            edit_at_random(&rules, &mut random, run, &mut made);
        }));
        if let Err(panic) = result {
            eprintln!(
                "run {run} of a new character with all books: {}",
                json!(made)
            );
            resume_unwind(panic);
        }
    }
}

/// Puts the edits in `made`; when one fails, it is the last.
fn edit_at_random(rules: &Arc<Rules>, random: &mut Random, run: usize, made: &mut Vec<Value>) {
    let mut desk = Desk::new(rules.clone(), || Ok(Profiles::default()));
    let originals = rules.books.iter().filter(|b| b.translation_of.is_none());
    let books = originals.map(|book| book.id.clone()).collect();
    desk.start("A".into(), books).unwrap();
    let start = only(&desk);
    let mut before = start.clone();
    let mut steps = Vec::new();
    let setup = setup(rules, random, run).into_iter().map(Some);
    for first in setup.chain(std::iter::repeat_n(None, TRIES)) {
        if steps.len() == EDITS {
            break;
        }
        let edit = first.unwrap_or_else(|| random.edit());
        // What the character has can look like a pick and be none.
        let Ok(parsed) = serde_json::from_value::<Edit>(edit.clone()) else {
            continue;
        };
        made.push(edit.clone());
        let edited = desk.change(None, false, |rules, c| {
            edits::apply(rules, &Ok(Profiles::default()), c, &[parsed])
        });
        if edited.is_err() {
            made.pop();
            continue;
        }
        desk.read(None).unwrap();
        let after = only(&desk);
        random.learn(&after, &edit);
        let saved = Character::parse(&after.to_toml().unwrap());
        assert_eq!(saved.as_ref(), Ok(&after), "saved and read again");
        steps.push(Changes::between(&before, &after));
        before = after;
    }
    // Too few would prove nothing.
    assert!(steps.len() > EDITS / 2, "only {} edits made", steps.len());
    let end = before;
    keeps_its_rules(rules, &end, random);
    let undone = steps
        .iter()
        .rev()
        .try_fold(end.clone(), |c, step| step.back(&c));
    assert_eq!(undone.as_ref(), Some(&start), "all undone");
    let redone = steps.iter().try_fold(start, |c, step| step.forward(&c));
    assert_eq!(redone, Some(end), "all made again");
}

/// Gives most edits something to work on: magic, or a dracoform, a career in every other
/// run, and goods.
fn setup(rules: &Rules, random: &mut Random, run: usize) -> Vec<Value> {
    let career = run % 2 == 1;
    let kind = run / 2 % (rules.magic_types.len() + 1);
    let mut edits = vec![if career {
        // Leaves no points that have to be spent first.
        json!({ "edit": "set-method", "method": "point-buy" })
    } else {
        json!({ "edit": "set-priority", "column": "magic", "letter": "B" })
    }];
    if let Some(kind) = rules.magic_types.get(kind) {
        let tradition = &random.pick(&rules.traditions).id;
        edits.push(json!({ "edit": "set-magic-type", "id": kind.id }));
        edits.push(json!({ "edit": "set-tradition", "id": tradition }));
    } else {
        edits.push(json!({ "edit": "set-drake", "id": "quality/drake" }));
    }
    if career {
        edits.push(json!({ "edit": "start-career" }));
    }
    edits.extend((0..10).map(|_| {
        let id = &random.pick(&rules.gear).id;
        json!({ "edit": "buy-gear", "pick": { "id": id }, "into": [] })
    }));
    edits
}

/// A changed profile never changes the rules a character is played by.
fn keeps_its_rules(rules: &Rules, c: &Character, random: &mut Random) {
    let played = |c: &Character| {
        let choices = c.rule_choices(rules).unwrap();
        let options = rules.options.iter().map(|option| {
            let choice = choices.get(&option.id).map(String::as_str);
            choice.unwrap_or(option.usual()).to_owned()
        });
        let books = rules.books.iter().map(|book| c.rules.allows(&book.id));
        (options.collect::<Vec<_>>(), books.collect::<Vec<_>>())
    };
    let mut kept = c.clone();
    // Twice: the second time the character has a profile already.
    for _ in 0..2 {
        let mut profile = Profile::default();
        for book in &rules.books {
            if random.below(2) == 0 {
                profile.books.push(book.id.clone());
            }
        }
        for option in &rules.options {
            if random.below(2) == 0 {
                let choice = random.pick(&option.choices).id.clone();
                profile.choices.insert(option.id.clone(), choice);
            }
        }
        kept.keep_rules_under(rules, profile);
        assert_eq!(played(&kept), played(c), "the rules under another profile");
    }
}

/// Every id of the rules data, by kind: what stands before the `/`.
fn ids(rules: &Rules) -> BTreeMap<String, Vec<String>> {
    let data = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data");
    let mut files: Vec<_> = std::fs::read_dir(data)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.is_file())
        .collect();
    files.sort();
    let texts: Vec<_> = files
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect();
    let listed = texts
        .iter()
        .flat_map(|text| text.lines())
        .filter_map(|line| {
            let id = line.strip_prefix("id = \"")?;
            id.strip_suffix('"')
        });
    let options = rules.options.iter();
    let choices = options.clone().flat_map(|option| &option.choices);
    let mut ids = BTreeMap::<String, Vec<String>>::new();
    for id in listed
        .chain(options.map(|option| &*option.id))
        .chain(choices.map(|choice| &*choice.id))
    {
        let kind = id.split_once('/').map_or("choice", |(kind, _)| kind);
        ids.entry(kind.into()).or_default().push(id.into());
    }
    ids
}

fn name(edit: &Value) -> &str {
    edit["properties"]["edit"]["const"].as_str().unwrap()
}

/// The value with all it contains.
fn parts(value: &Value, found: &mut Vec<Value>) {
    found.push(value.clone());
    match value {
        Value::Array(list) => list.iter().for_each(|value| parts(value, found)),
        Value::Object(table) => table.values().for_each(|value| parts(value, found)),
        _ => {}
    }
}

struct Random<'a> {
    state: u64,
    schema: &'a Value,
    ids: &'a BTreeMap<String, Vec<String>>,
    /// The kinds of id that were accepted, by edit and field.
    kinds: BTreeMap<String, Vec<&'a str>>,
    /// The kinds the last edit tried.
    tried: Vec<(String, &'a str)>,
    /// How often each edit was made: the rare ones are tried more.
    made: BTreeMap<String, usize>,
    /// Every value in the character, to edit what is there.
    own: Vec<Value>,
}

impl<'a> Random<'a> {
    /// SplitMix64: the same edits on every computer.
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let z = (self.state ^ (self.state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn pick<'b, T>(&mut self, from: &'b [T]) -> &'b T {
        &from[self.below(from.len())]
    }

    fn edit(&mut self) -> Value {
        self.tried.clear();
        let all = self.schema["oneOf"].as_array().unwrap();
        let some = [(); 3].map(|()| self.pick(all));
        let named = some.map(|edit| (name(edit), edit));
        let rarest = named.iter().min_by_key(|(name, _)| self.made.get(*name));
        let (name, edit) = *rarest.unwrap();
        self.value(edit, name)
    }

    /// The last edit was made: its fields take ids of these kinds.
    fn learn(&mut self, c: &Character, edit: &Value) {
        let name = edit["edit"].as_str().unwrap();
        *self.made.entry(name.into()).or_default() += 1;
        self.own.clear();
        parts(&json!(c.without_portrait()), &mut self.own);
        for (field, kind) in self.tried.drain(..) {
            let known = self.kinds.entry(field).or_default();
            if !known.contains(&kind) {
                known.push(kind);
            }
        }
    }

    /// Something `schema` allows; `field` is where it goes.
    fn value(&mut self, schema: &'a Value, field: &str) -> Value {
        if let Some(path) = schema["$ref"].as_str() {
            let schema = self.schema.pointer(&path[1..]).unwrap();
            return self.value(schema, field);
        }
        if let Some(any) = ["oneOf", "anyOf", "enum"]
            .iter()
            .find_map(|k| schema[k].as_array())
        {
            let mut one = self.pick(any);
            if one["type"] == "null" {
                one = self.pick(any);
            }
            return if schema["enum"].is_array() {
                one.clone()
            } else {
                self.value(one, field)
            };
        }
        if let Some(value) = schema.get("const") {
            return value.clone();
        }
        let kind = match &schema["type"] {
            Value::Array(kinds) => self.pick(kinds),
            kind => kind,
        };
        match kind.as_str() {
            Some("null") => Value::Null,
            Some("boolean") => (self.below(2) == 0).into(),
            Some("integer") => self.integer(schema),
            Some("number") => json!(self.below(13) as f64 / 2.0),
            Some("string") => self.string(field).into(),
            Some("array") => {
                let fixed = schema["minItems"].as_u64();
                let count = fixed.map_or_else(|| self.below(3), |count| count as usize);
                (0..count)
                    .map(|_| self.value(&schema["items"], field))
                    .collect()
            }
            Some("object") => self.object(schema, field),
            _ => panic!("no value for {field}: {schema}"),
        }
    }

    /// One of the character's values that fit.
    fn own(&mut self, fits: impl Fn(&Value) -> bool) -> Option<Value> {
        let own: Vec<_> = self.own.iter().filter(|own| fits(own)).cloned().collect();
        (!own.is_empty()).then(|| self.pick(&own).clone())
    }

    fn object(&mut self, schema: &'a Value, field: &str) -> Value {
        let required = schema["required"].as_array();
        let fits = |own: &Value| {
            let own = own.as_object();
            own.is_some_and(|own| {
                own.keys()
                    .all(|key| schema["properties"].get(key).is_some())
                    && required
                        .is_some_and(|r| r.iter().all(|k| own.contains_key(k.as_str().unwrap())))
            })
        };
        if self.below(3) == 0
            && let Some(own) = self.own(fits)
        {
            return own;
        }
        // An edit's own fields matter, most details of what it picks don't go together.
        let rare = if field.contains('/') { 6 } else { 2 };
        let mut object = Map::new();
        for (key, schema) in schema["properties"].as_object().into_iter().flatten() {
            if required.is_some_and(|r| r.contains(&json!(key))) || self.below(rare) == 0 {
                object.insert(key.clone(), self.value(schema, &format!("{field}/{key}")));
            }
        }
        object.into()
    }

    /// Mostly small, as places and ratings are; now and then the ends of the range.
    fn integer(&mut self, schema: &Value) -> Value {
        let (min, max) = match schema["format"].as_str() {
            Some("uint8") => (0, u8::MAX.into()),
            Some("int16") => (i16::MIN.into(), i16::MAX.into()),
            Some("int32") => (i32::MIN.into(), i32::MAX.into()),
            Some("uint" | "uint32") => (0, u32::MAX.into()),
            _ => panic!("no number for {schema}"),
        };
        match self.below(20) {
            0 => max,
            1 => min,
            2 => (self.below(20_000) as i64).min(max),
            _ => self.below(8) as i64,
        }
        .into()
    }

    /// Mostly an id, of a kind the field took before if there is one.
    fn string(&mut self, field: &str) -> String {
        if self.below(10) == 0 {
            return (*self.pick(&["", "Ann", "\"ü\"\n'''\\ \t\u{0}", "[x]\r\n= 1 #"])).into();
        }
        if self.below(4) == 0
            && let Some(own) = self.own(Value::is_string)
        {
            return own.as_str().unwrap().to_owned();
        }
        let all = self.ids.keys().map(String::as_str);
        let mut known = self.kinds.get(field).cloned().unwrap_or_default();
        // `magic-type` for `set-magic-type/id`, `adept-power` for `add-power/pick/id`.
        known.extend(all.clone().filter(|kind| {
            let last = kind.rsplit('-').next();
            last.is_some_and(|word| field.contains(word))
        }));
        if known.is_empty() || self.below(4) == 0 {
            known = all.collect();
        }
        let kind = *self.pick(&known);
        self.tried.push((field.to_owned(), kind));
        self.pick(&self.ids[kind]).clone()
    }
}
