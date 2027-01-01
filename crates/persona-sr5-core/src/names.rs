//! Display names, in the language in use, of the rules data and of what a character picked from it.

use std::collections::BTreeMap;

use crate::character::{
    Advance, Base, BasePart, Bill, Bonus, BonusKind, Character, ComplexFormPick, Contact,
    CreationMethod, EntertainmentPick, Entry, Essence, Formula, GearPick, Income, Initiative,
    KnowledgeKind, Level, LifestylePick, LimbTest, MentorSide, Money, Penalty, Picked, PowerPick,
    QualityPick, RitualPick, Scope, Side, Source, Specialized, Stricture, Striking, TestLimbs,
    changed_part, ritual_spirit,
};
use crate::language::{filled, nuyen};
use crate::rules::{
    Attribute, Book, FUND_DICE_NUYEN, Fund, Limit, MatrixAttribute, QualityKind, RAW, Rules, Sense,
    SkillCategory, SpellAttack, SpellCategory, Test,
};
use crate::tr;

/// The name of the entry with this id; anything else names itself.
pub fn display_name(rules: &Rules, category: &str, id: &str) -> String {
    rules
        .text(category, id)
        .map_or(id.to_string(), |t| t.name.clone())
}

/// The name of the entry chosen, or the player's own text.
pub fn picked_name(rules: &Rules, category: &str, picked: &Picked) -> String {
    match picked {
        Picked::Listed(id) => display_name(rules, category, id),
        Picked::Custom { custom } => custom.clone(),
    }
}

/// Orders names as a dictionary does, with umlauts beside their vowels, and numbers by their value.
pub fn sort_key(name: &str) -> String {
    let plain = |c| match c {
        'ä' => 'a',
        'ö' => 'o',
        'ü' => 'u',
        _ => c,
    };
    let name = name.to_lowercase().replace('ß', "ss");
    let mut key = String::new();
    let mut number = String::new();
    // The end stands for a letter after the last number.
    for c in name.chars().map(plain).chain(['\0']) {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        if !number.is_empty() {
            key += &format!("{number:0>8}");
            number.clear();
        }
        key.push(c);
    }
    key
}

/// For what is looked up by its name. Those of the same name keep their order.
pub fn by_name<T>(entries: impl IntoIterator<Item = T>, name: impl Fn(&T) -> String) -> Vec<T> {
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_by_cached_key(|entry| sort_key(&name(entry)));
    entries
}

/// "SR5 p. 283", with what `book` tells of the book.
pub fn page_reference(
    rules: &Rules,
    category: &str,
    id: &str,
    book: impl Fn(&Book) -> &str,
) -> Option<String> {
    source_reference(rules, rules.text(category, id)?.source.as_ref()?, book)
}

/// The same for a source by itself.
pub fn source_reference(
    rules: &Rules,
    source: &crate::rules::Source,
    book: impl Fn(&Book) -> &str,
) -> Option<String> {
    let cited = rules.books.iter().find(|b| b.id == source.book)?;
    // As the book itself would, which may be one there is only in another language.
    let page = if cited.language == "de" { "S." } else { "p." };
    let page = source
        .page
        .map_or(String::new(), |n| format!(" {page} {n}"));
    Some(format!("{}{page}", book(cited)))
}

/// The name of one of an entry's choices, or its id when there is none.
pub fn choice_name(rules: &Rules, category: &str, id: &str, choice: &str) -> String {
    let name = rules.text(category, id).and_then(|t| t.choices.get(choice));
    name.map_or(choice, |n| n).to_owned()
}

/// The entry's rules that no value shows.
pub fn notes<'a>(rules: &'a Rules, category: &str, id: &str) -> &'a [String] {
    rules.text(category, id).map_or(&[], |t| t.notes.as_slice())
}

/// What a habit is of: the name of the item or addiction, or the text itself.
pub fn habit_name(rules: &Rules, of: &str) -> String {
    let mut categories = ["gear", "addictions"].into_iter();
    let category = categories.find(|category| rules.text(category, of).is_some());
    category.map_or(of.to_owned(), |category| display_name(rules, category, of))
}

/// "1 point", "2 points".
pub fn counted(count: u16, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// A skill's name, with the exotic skill's detail.
pub fn skill_label(rules: &Rules, id: &str, detail: Option<&Picked>) -> String {
    let name = display_name(rules, "skills", id);
    match detail {
        Some(d) => format!("{name} ({})", detail_name(rules, ("skills", id), d)),
        None => name,
    }
}

/// The name of a detail of the entry `of`, by category and id: one of its own choices or an entry
/// of another list, else the player's own text.
pub fn detail_name(rules: &Rules, of: (&str, &str), detail: &Picked) -> String {
    let Picked::Listed(id) = detail else {
        return detail.stored().to_owned();
    };
    match detail_list(rules, id) {
        Some(list) => display_name(rules, list, id),
        None => choice_name(rules, of.0, of.1, id),
    }
}

/// The category a listed detail is an entry of; `None` for a choice of the entry that has it.
pub fn detail_list(rules: &Rules, id: &str) -> Option<&'static str> {
    let mut lists = DETAIL_LISTS.into_iter();
    lists.find(|list| rules.text(list, id).is_some())
}

/// The categories whose entries can be a detail.
pub(crate) const DETAIL_LISTS: [&str; 6] = [
    "gear",
    "qualities",
    "knowledge-skills",
    "spells",
    "addictions",
    "elements",
];

/// What the item is for or called, where the player says so.
pub fn gear_detail(rules: &Rules, pick: &GearPick) -> Option<String> {
    let detail = pick.detail.as_ref()?;
    Some(detail_name(rules, ("gear", &pick.id), detail))
}

/// The name of a specialization listed for the knowledge skill: one of its own, or a usual
/// answer to one that asks for something. `None` for anything else, also for those that ask.
pub fn listed_specialization<'a>(rules: &'a Rules, skill: &str, id: &str) -> Option<&'a str> {
    rules.specializing(skill).find_map(|k| {
        let text = rules.text("knowledge-skills", &k.id)?;
        let name = text.specializations.get(id)?;
        asked_detail(name).is_none().then_some(name.as_str())
    })
}

/// The name of one of the skill's usual specializations; any other names itself.
pub fn specialization_name(rules: &Rules, skill: &str, specialization: &str) -> String {
    let text = rules.text("skills", skill);
    let name = match text {
        Some(text) => text.specializations.get(specialization).map(String::as_str),
        None => listed_specialization(rules, skill, specialization),
    };
    name.unwrap_or(specialization).to_owned()
}

/// What a listed specialization such as "[Team]" asks for; any other is one itself.
pub fn asked_detail(specialization: &str) -> Option<&str> {
    specialization.strip_prefix('[')?.strip_suffix(']')
}

/// The names of these gear features.
pub fn feature_names<'a>(rules: &'a Rules, ids: &'a [String]) -> impl Iterator<Item = String> + 'a {
    ids.iter()
        .map(|id| display_name(rules, "gear-features", id))
}

/// The item's name with what it is for, or the side it is on.
pub fn gear_label(rules: &Rules, pick: &GearPick) -> String {
    let mut label = display_name(rules, "gear", &pick.id);
    if let Some(skill) = &pick.skill {
        // A specific skill's detail has its own button.
        label += &format!(" ({})", display_name(rules, "skills", skill));
    }
    if let Some(class) = pick.class {
        label += &format!(" ({})", class.title());
    }
    if let Some(spells) = pick.spells {
        label += &format!(" ({})", spells_name(spells));
    }
    if let Some(spirit) = &pick.spirit {
        label += &format!(" ({})", display_name(rules, "spirits", spirit));
    }
    if let Some(model) = &pick.model {
        label += &format!(" [{}]", display_name(rules, "gear", model));
    }
    if let Some(power) = &pick.power {
        label += &format!(": {}", power_label(rules, power));
    }
    if let Some(side) = pick.side {
        label += &format!(" ({})", side.name());
    }
    if pick.dead {
        label += &format!(" ({})", tr!("starved"));
    }
    label
}

/// "Fake SIN 4: Jane Doe": the label with the rating and what the item is for.
pub fn item_label(rules: &Rules, pick: &GearPick) -> String {
    let source = Source::Gear {
        pick,
        host: None,
        device: true,
    };
    let mut name = source_label(rules, source);
    // That of an exotic weapon is with the skill.
    if let Some(detail) = gear_detail(rules, pick).filter(|_| pick.names_detail(rules)) {
        name += &format!(": {detail}");
    }
    name
}

/// What the software for a knowledge skill or language makes known.
pub fn knowledge_soft_name(rules: &Rules, soft: &GearPick) -> String {
    let skill = soft.skill.as_ref();
    let name = skill.map(|id| skill_label(rules, id, soft.detail.as_ref()));
    name.or(gear_detail(rules, soft)).unwrap_or_default()
}

/// "Gas grenade (Pepper punch)": the ammunition with the substance in it.
pub fn ammo_label(rules: &Rules, ammo: &GearPick) -> String {
    let dose = ammo.dose(rules);
    let dose = dose.map(|p| display_name(rules, "gear", &p.id));
    with_choice(
        display_name(rules, "gear", &ammo.id),
        &dose.unwrap_or_default(),
    )
}

/// The lifestyle with the name of the home.
pub fn lifestyle_label(rules: &Rules, pick: &LifestylePick) -> String {
    with_choice(display_name(rules, "lifestyles", &pick.id), &pick.name)
}

pub fn income_name(income: Income) -> &'static str {
    match income {
        Income::Salary => tr!("Salary of the day job"),
        Income::TrustFund => tr!("Money of the trust fund"),
    }
}

/// "500¥ + 3D6 × 100¥".
pub fn fund_text(fund: &Fund) -> String {
    let fixed = nuyen(fund.nuyen);
    match fund.dice {
        0 => fixed,
        dice => format!(
            "{fixed} + {}",
            tr!("{dice}D6 × {nuyen}", dice, nuyen = nuyen(FUND_DICE_NUYEN))
        ),
    }
}

/// "Rent of Low (Attic)" or "Dues of Illuminates".
fn bill_label(rules: &Rules, bill: &Bill) -> String {
    match bill {
        Bill::Rent { id, name } => {
            let home = with_choice(display_name(rules, "lifestyles", id), name);
            tr!("Rent of {home}", home)
        }
        Bill::Food => tr!("Food of symbiotes").into(),
        Bill::Dues { group } => tr!("Dues of {group}", group),
        Bill::Debt => tr!("Rent owed").into(),
    }
}

/// The entertainment with which one it is.
pub fn entertainment_label(rules: &Rules, pick: &EntertainmentPick) -> String {
    with_choice(
        display_name(rules, "entertainments", &pick.id),
        &pick.detail,
    )
}

/// The power's name with its choice.
pub fn power_label(rules: &Rules, pick: &PowerPick) -> String {
    let name = |category: &str, id: &str| display_name(rules, category, id);
    let choice = pick
        .attribute
        .map(|a| attribute_name(a).to_owned())
        .or(pick
            .skill
            .as_deref()
            .map(|s| skill_label(rules, s, pick.detail.as_ref())))
        .or(pick.limit.map(|l| limit_name(l).to_owned()))
        .or(pick.element.as_deref().map(|e| name("elements", e)))
        .or(pick
            .detail
            .as_ref()
            .map(|d| detail_name(rules, ("adept-powers", &pick.id), d)));
    with_choice(name("adept-powers", &pick.id), &choice.unwrap_or_default())
}

/// What they are: "Fixer", or the organization.
pub fn contact_role(rules: &Rules, contact: &Contact) -> Option<String> {
    let organization = contact.organization.as_ref();
    let organization = organization.map(|o| picked_name(rules, "organizations", o));
    let role = || Some(picked_name(rules, "contact-roles", contact.role.as_ref()?));
    organization.or_else(role)
}

/// "Old Quill (Fixer)", or the one of the two there is.
pub fn contact_label(rules: &Rules, contact: &Contact) -> String {
    match (contact.name.as_str(), contact_role(rules, contact)) {
        (name, None) => name.to_owned(),
        ("", Some(role)) => role,
        (name, Some(role)) => format!("{name} ({role})"),
    }
}

/// "Improved Ability (Pistols)", or the name alone without a choice. Book names like
/// "Improved Ability (Skill)" name the choice, which takes its place.
pub fn with_choice(name: String, choice: &str) -> String {
    if choice.is_empty() {
        return name;
    }
    let base = name.strip_suffix(')').and_then(|n| n.rsplit_once(" ("));
    format!("{} ({choice})", base.map_or(name.as_str(), |(b, _)| b))
}

/// A name such as "Detect [Life Form], Extended", split around what its brackets ask for.
pub fn split_brackets(name: &str) -> Option<[&str; 3]> {
    let (before, rest) = name.split_once('[')?;
    let (asked, after) = rest.split_once(']')?;
    Some([before, asked, after])
}

/// A learned spell, ritual or complex form: the version goes where the name asks for it,
/// else after it, as in "Name (version)".
fn versioned(name: String, version: Option<String>) -> String {
    match (version, split_brackets(&name)) {
        (Some(v), Some([before, _, after])) => format!("{before}{v}{after}"),
        (Some(v), None) => format!("{name} ({v})"),
        (None, _) => name,
    }
}

pub fn formula_label(rules: &Rules, f: &Formula) -> String {
    let version = f
        .attribute
        .map(|a| attribute_name(a).to_owned())
        .or(f.detail.clone());
    versioned(display_name(rules, "spells", &f.id), version)
}

pub fn ritual_label(rules: &Rules, pick: &RitualPick) -> String {
    let detail = match ritual_spirit(rules, pick) {
        Some(spirit) => Some(display_name(rules, "spirits", spirit)),
        None => pick.detail.clone(),
    };
    versioned(display_name(rules, "rituals", &pick.id), detail)
}

pub fn form_label(rules: &Rules, pick: &ComplexFormPick) -> String {
    let name = display_name(rules, "complex-forms", &pick.id);
    let version = pick.matrix_attribute.map(matrix_attribute_name);
    versioned(name, version.map(str::to_owned))
}

/// What was bought in play, "Body 4", or the note on what came in, which may be empty.
pub fn entry_label(rules: &Rules, entry: &Entry) -> String {
    let special = |skill: String, name: String| format!("{skill}: {name}");
    let specialty = |skill: &str, name: &Picked| match name {
        Picked::Listed(id) => specialization_name(rules, skill, id),
        Picked::Custom { custom } => custom.clone(),
    };
    let what = entry.advance.as_ref().map(|advance| match advance {
        Advance::Attribute { attribute, rating } => {
            format!("{} {rating}", attribute_name(*attribute))
        }
        Advance::Skill { id, detail, rating } => {
            format!("{} {rating}", skill_label(rules, id, detail.as_ref()))
        }
        Advance::SkillGroup { id, rating } => {
            format!("{} {rating}", display_name(rules, "skill-groups", id))
        }
        Advance::Knowledge { name, rating } => {
            let name = picked_name(rules, "knowledge-skills", name);
            format!("{name} {rating}")
        }
        Advance::Specialization {
            skill,
            detail,
            name,
        } => special(
            skill_label(rules, skill, detail.as_ref()),
            specialty(skill, name),
        ),
        Advance::KnowledgeSpecialization { knowledge, name } => {
            let name = specialty(knowledge.stored(), name);
            special(picked_name(rules, "knowledge-skills", knowledge), name)
        }
        Advance::Spell { pick } => formula_label(rules, pick),
        Advance::Preparation { pick } => {
            tr!(
                "{spell} as a preparation",
                spell = formula_label(rules, pick)
            )
        }
        Advance::Ritual { pick } => ritual_label(rules, pick),
        Advance::Enchantment { id } => display_name(rules, "enchantments", id),
        Advance::Enhancement { id } => display_name(rules, "enhancements", id),
        Advance::ComplexForm { pick } => form_label(rules, pick),
        Advance::PowerPoint { points } => tr!("Power Point {points}", points),
        Advance::Initiation { grade, initiation } => {
            let gift = display_name(rules, initiation.category(), &initiation.metamagic);
            match initiation.category() {
                "echoes" => tr!("Submersion grade {grade}: {gift}", grade, gift),
                _ => tr!("Initiate grade {grade}: {gift}", grade, gift),
            }
        }
        Advance::Quality { before, after } => {
            quality_change(rules, before.as_deref(), after.as_deref())
        }
        Advance::Group {
            before,
            after,
            lost,
        } => match (before, after) {
            (_, Some(name)) => tr!("Magical group {name} joined", name),
            (name, None) => {
                let name = name.as_deref().unwrap_or("");
                let left = tr!("Magical group {name} left", name);
                match lost.is_empty() {
                    true => left,
                    false => format!("{left}. {}", lost_for_good(lost)),
                }
            }
        },
        Advance::Contact { before, after } => {
            contact_change(rules, before.as_ref(), after.as_ref())
        }
        Advance::Chips { role, name } => {
            let contact = Contact {
                role: role.clone(),
                name: name.clone(),
                ..Contact::default()
            };
            tr!("Contact {name}", name = contact_label(rules, &contact))
        }
        Advance::Gear { before, after } => {
            gear_change(rules, before.as_deref(), after.as_deref(), entry.price())
        }
        Advance::Lifestyle { before, after } => {
            lifestyle_change(rules, before.as_deref(), after.as_deref(), entry.price())
        }
        Advance::Income { from } => income_name(*from).into(),
        Advance::Bill { bill, paid } => {
            let what = bill_label(rules, bill);
            match paid {
                true => what,
                false => tr!("{what}, not paid", what),
            }
        }
        Advance::Focus {
            id,
            force,
            power,
            bonded,
        } => {
            let name = format!("{} {force}", display_name(rules, "gear", id));
            let power = power.as_ref().map(|p| power_label(rules, p));
            let focus = with_choice(name, &power.unwrap_or_default());
            if *bonded {
                tr!("{focus} bonded", focus)
            } else {
                tr!("{focus} no longer bonded", focus)
            }
        }
    });
    let what = what.or_else(|| {
        entry
            .is_exchange()
            .then(|| tr!("Money exchange").to_owned())
    });
    let note = Some(entry.note.clone()).filter(|n| !n.is_empty());
    let what: Vec<_> = what.into_iter().chain(note).collect();
    what.join(", ")
}

/// "Toughness", "Gremlins 1 → 2" or "Rid of Gremlins 1"; a new mentor by name.
fn quality_change(
    rules: &Rules,
    before: Option<&QualityPick>,
    after: Option<&QualityPick>,
) -> String {
    let label = |pick: &QualityPick| {
        let label = source_label(rules, Source::Quality(pick));
        // Levels that are parts tell a change apart from none.
        let parts = pick.parts.values();
        let mut parts: Vec<_> = parts
            .map(|option| choice_name(rules, "qualities", &pick.id, option))
            .collect();
        let mentor = pick.mentor.as_ref();
        parts.extend(mentor.map(|id| display_name(rules, "mentor-spirits", id)));
        match &parts[..] {
            [] => label,
            parts => format!("{label}: {}", parts.join(", ")),
        }
    };
    match (before.map(label), after.map(label)) {
        (None, Some(gained)) => gained,
        (Some(gone), None) => {
            let listed = rules
                .qualities
                .iter()
                .find(|q| before.is_some_and(|p| p.id == q.id));
            match listed.map(|q| q.kind) {
                Some(QualityKind::Negative) => tr!("Rid of {quality}", quality = gone),
                _ => tr!("{quality} lost", quality = gone),
            }
        }
        (Some(old), Some(new)) if old != new => format!("{old} → {new}"),
        (_, new) => new.unwrap_or_default(),
    }
}

/// "Contact Fixer: Connection 4, Loyalty 2 → 3" or "Contact Fixer lost".
fn contact_change(rules: &Rules, before: Option<&Contact>, after: Option<&Contact>) -> String {
    let Some(contact) = after else {
        let name = before.map_or(String::new(), |c| contact_label(rules, c));
        return tr!("Contact {name} lost", name);
    };
    let rating = |of: fn(&Contact) -> u8| match before.map(of) {
        Some(old) if old != of(contact) => format!("{old} → {}", of(contact)),
        _ => of(contact).to_string(),
    };
    tr!(
        "Contact {name}: Connection {connection}, Loyalty {loyalty}",
        name = contact_label(rules, contact),
        connection = rating(|c| c.connection),
        loyalty = rating(|c| c.loyalty)
    )
}

/// "Ares Predator V", "Silencer (Ares Predator V)", "Medkit Rating 3 → 4" or "Regular rounds
/// × 5 → 4, lost or used up".
fn gear_change(
    rules: &Rules,
    before: Option<&GearPick>,
    after: Option<&GearPick>,
    nuyen: i32,
) -> String {
    let (before, after, host) = match (before, after) {
        (Some(before), Some(after)) => changed_part(before, after),
        _ => (before, after, None),
    };
    let Some(pick) = after.or(before) else {
        return String::new();
    };
    let mut label = gear_label(rules, pick);
    let mut less = after.is_none();
    if let (Some(old), Some(new)) = (before, after) {
        let rated = |p: &GearPick| p.rating.unwrap_or(0);
        if old.quantity != new.quantity {
            label += &format!(" × {} → {}", old.quantity, new.quantity);
            less = new.quantity < old.quantity;
        } else if rated(old) != rated(new) {
            let (old, new) = (rated(old), rated(new));
            label += &format!(" {} {old} → {new}", tr!("Rating"));
            less = new < old;
        } else {
            label = tr!("{item} changed", item = label);
        }
    } else {
        if let Some(rating) = pick.rating {
            label += &format!(" {rating}");
        }
        if pick.quantity > 1 {
            label += &format!(" × {}", pick.quantity);
        }
    }
    if let Some(host) = host {
        label += &format!(" ({})", display_name(rules, "gear", &host.id));
    }
    with_end(label, less, nuyen)
}

/// "Low", "Low 1 → 2 months" or "Low → Middle".
fn lifestyle_change(
    rules: &Rules,
    before: Option<&LifestylePick>,
    after: Option<&LifestylePick>,
    nuyen: i32,
) -> String {
    let months = |pick: &LifestylePick| match pick.permanent {
        true => tr!("permanent").to_owned(),
        false if pick.months == 1 => format!("1 {}", tr!("month")),
        false => format!("{} {}", pick.months, tr!("months")),
    };
    let Some(pick) = after.or(before) else {
        return String::new();
    };
    let home = tr!(
        "Lifestyle {home}",
        home = lifestyle_label(rules, before.unwrap_or(pick))
    );
    let less = match (before, after) {
        (Some(old), Some(new)) => new.months_paid() < old.months_paid(),
        _ => after.is_none(),
    };
    let label = match (before, after) {
        (Some(old), Some(new)) if old.id != new.id => {
            format!("{home} → {}", lifestyle_label(rules, new))
        }
        (Some(old), Some(new)) if old.months_paid() != new.months_paid() => {
            format!("{home}: {} → {}", months(old), months(new))
        }
        (Some(_), Some(_)) => tr!("{item} changed", item = home),
        _ => format!("{home}: {}", months(pick)),
    };
    with_end(label, less, nuyen)
}

/// Adds how goods went, if they did.
fn with_end(label: String, less: bool, nuyen: i32) -> String {
    match nuyen {
        1.. => tr!("{item}, sold", item = label),
        0 if less => tr!("{item}, lost or used up", item = label),
        _ => label,
    }
}

/// The changes to the reputation and the chips in the entry: "+1 Notoriety".
pub fn reputation_text(entry: &Entry) -> impl Iterator<Item = String> {
    let changes = [
        (entry.street_cred, tr!("Street Cred")),
        (entry.notoriety, tr!("Notoriety")),
        (entry.public_awareness, tr!("Public Awareness")),
        (entry.chips, tr!("Chips")),
    ];
    let changes = changes.into_iter().filter(|(n, _)| *n != 0);
    changes.map(|(n, of)| format!("{n:+} {of}"))
}

/// "+1800 UCAS dollar"
pub fn money_text(rules: &Rules, money: &Money) -> String {
    let currency = picked_name(rules, "currencies", &money.currency);
    format!("{:+} {currency}", money.amount)
}

/// What was bought in play or came in, with its price: "Body 4 (-20 Karma)".
pub fn entry_text(rules: &Rules, entry: &Entry) -> String {
    let sums = [(entry.karma, tr!("Karma")), (entry.nuyen, "nuyen")];
    let sums = sums.into_iter().filter(|(n, _)| *n != 0);
    let sums = sums.map(|(n, of)| format!("{n:+} {of}"));
    let sums = sums.chain(entry.money.as_ref().map(|money| money_text(rules, money)));
    let drained = (entry.drained > Essence::default())
        .then(|| format!("-{} {}", entry.drained, tr!("Essence")));
    let sums: Vec<_> = sums.chain(reputation_text(entry)).chain(drained).collect();
    let what = entry_label(rules, entry);
    match (what.is_empty(), sums.is_empty()) {
        (true, _) => sums.join(", "),
        (_, true) => what,
        _ => format!("{what} ({})", sums.join(", ")),
    }
}

pub fn stricture_name(s: Stricture) -> &'static str {
    match s {
        Stricture::Attendance => tr!("Attendance"),
        Stricture::Belief => tr!("Belief"),
        Stricture::Deed => tr!("Deed"),
        Stricture::Dues => tr!("Dues"),
        Stricture::ExclusiveMembership => tr!("Exclusive membership"),
        Stricture::ExclusiveRitual => tr!("Exclusive ritual"),
        Stricture::Fraternity => tr!("Fraternity"),
        Stricture::Geasa => tr!("Geasa"),
        Stricture::Obedience => tr!("Obedience"),
        Stricture::Secrecy => tr!("Secrecy"),
        Stricture::Service => tr!("Service to the group"),
    }
}

pub fn penalty_name(p: Penalty) -> &'static str {
    match p {
        Penalty::Branding => tr!("Branding"),
        Penalty::Burn => tr!("Burn"),
        Penalty::CrippleBody => tr!("Cripple body"),
        Penalty::CrippleAgility => tr!("Cripple agility"),
        Penalty::CrippleReaction => tr!("Cripple reaction"),
        Penalty::CrippleStrength => tr!("Cripple strength"),
        Penalty::MagicLoss => tr!("Magic loss"),
        Penalty::PainOfDeath => tr!("Pain of death"),
    }
}

pub fn sense_name(sense: Sense) -> &'static str {
    match sense {
        Sense::Hearing => tr!("Hearing"),
        Sense::LowLightVision => tr!("Low-Light Vision"),
        Sense::ThermographicVision => tr!("Thermographic Vision"),
        Sense::Smell => tr!("Smell"),
    }
}

/// "Body -1, Magic -2"
pub fn attribute_losses(losses: &BTreeMap<Attribute, u8>) -> String {
    let losses = losses.iter();
    let losses = losses.map(|(a, n)| format!("{} -{n}", attribute_name(*a)));
    losses.collect::<Vec<_>>().join(", ")
}

/// What stays lost once a magical group is left.
pub fn lost_for_good(losses: &BTreeMap<Attribute, u8>) -> String {
    let losses = attribute_losses(losses);
    tr!("Lost for good: {losses}", losses)
}

pub fn attribute_name(a: Attribute) -> &'static str {
    match a {
        Attribute::Body => tr!("Body"),
        Attribute::Agility => tr!("Agility"),
        Attribute::Reaction => tr!("Reaction"),
        Attribute::Strength => tr!("Strength"),
        Attribute::Willpower => tr!("Willpower"),
        Attribute::Logic => tr!("Logic"),
        Attribute::Intuition => tr!("Intuition"),
        Attribute::Charisma => tr!("Charisma"),
        Attribute::Edge => tr!("Edge"),
        Attribute::Magic => tr!("Magic"),
        Attribute::Resonance => tr!("Resonance"),
    }
}

pub fn spells_name(category: SpellCategory) -> &'static str {
    match category {
        SpellCategory::Combat => tr!("Combat spells"),
        SpellCategory::Detection => tr!("Detection spells"),
        SpellCategory::Health => tr!("Health spells"),
        SpellCategory::Illusion => tr!("Illusion spells"),
        SpellCategory::Manipulation => tr!("Manipulation spells"),
    }
}

pub fn skill_category_name(category: SkillCategory) -> &'static str {
    match category {
        SkillCategory::Combat => tr!("Combat"),
        SkillCategory::Physical => tr!("Physical"),
        SkillCategory::Social => tr!("Social"),
        SkillCategory::Magical => tr!("Magical"),
        SkillCategory::Resonance => tr!("Resonance"),
        SkillCategory::Technical => tr!("Technical"),
        SkillCategory::Vehicle => tr!("Vehicle"),
    }
}

/// The skills in the category.
pub fn skills_name(category: SkillCategory) -> &'static str {
    match category {
        SkillCategory::Combat => tr!("Combat skills"),
        SkillCategory::Physical => tr!("Physical skills"),
        SkillCategory::Social => tr!("Social skills"),
        SkillCategory::Magical => tr!("Magical skills"),
        SkillCategory::Resonance => tr!("Resonance skills"),
        SkillCategory::Technical => tr!("Technical skills"),
        SkillCategory::Vehicle => tr!("Vehicle skills"),
    }
}

pub fn knowledge_kind_name(kind: KnowledgeKind) -> &'static str {
    match kind {
        KnowledgeKind::Street => tr!("Street"),
        KnowledgeKind::Academic => tr!("Academic"),
        KnowledgeKind::Professional => tr!("Professional"),
        KnowledgeKind::Interest => tr!("Interest"),
        KnowledgeKind::Language => tr!("Language"),
    }
}

pub fn level_name(level: Level) -> &'static str {
    match level {
        Level::Street => tr!("Street"),
        Level::Standard => tr!("Standard"),
        Level::Prime => tr!("Prime"),
    }
}

/// Whose advantage a mentor gives.
pub fn mentor_side_name(side: MentorSide) -> &'static str {
    match side {
        MentorSide::Magician => tr!("Magician"),
        MentorSide::Adept => tr!("Adept"),
    }
}

pub fn limit_name(limit: Limit) -> &'static str {
    match limit {
        Limit::Physical => tr!("Physical"),
        Limit::Mental => tr!("Mental"),
        Limit::Social => tr!("Social"),
    }
}

pub fn matrix_attribute_name(a: MatrixAttribute) -> &'static str {
    match a {
        MatrixAttribute::Attack => tr!("Attack"),
        MatrixAttribute::Sleaze => tr!("Sleaze"),
        MatrixAttribute::DataProcessing => tr!("Data Processing"),
        MatrixAttribute::Firewall => tr!("Firewall"),
    }
}

pub fn method_name(method: CreationMethod) -> &'static str {
    match method {
        CreationMethod::Priority => tr!("Priority"),
        CreationMethod::SumToTen => tr!("Sum to Ten"),
        CreationMethod::PointBuy => tr!("Point-buy"),
    }
}

/// The name of an option's choice; none is the usual one.
pub fn chosen_name(rules: &Rules, option: &str, choice: Option<&str>) -> String {
    let listed = rules.options.iter().find(|o| o.id == option);
    match choice.or(listed.map(|o| o.usual())) {
        None | Some(RAW) => tr!("As written").to_string(),
        Some(choice) => choice_name(rules, "options", option, choice),
    }
}

/// What playing by `new` instead of `old` changes, by name.
pub fn rule_changes(rules: &Rules, old: &Character, new: &Character) -> Vec<String> {
    let books = rules.books.iter().filter_map(|book| {
        let on = new.rules.allows(&book.id);
        let state = if on {
            tr!("allowed")
        } else {
            tr!("not allowed")
        };
        (on != old.rules.allows(&book.id)).then(|| format!("{}: {state}", book.name))
    });
    let [old, new] = [old, new].map(|c| c.rule_choices(rules).unwrap_or_default());
    let options = rules.options.iter().filter_map(|option| {
        let [was, now] = [&old, &new]
            .map(|c| chosen_name(rules, &option.id, c.get(&option.id).map(String::as_str)));
        (was != now).then(|| {
            let name = display_name(rules, "options", &option.id);
            format!("{name}: {now}")
        })
    });
    books.chain(options).collect()
}

/// When the bonus counts; `None` = always. A condition names its tests itself.
pub fn bonus_condition(rules: &Rules, bonus: &Bonus) -> Option<String> {
    let spirits = |id: &str| display_name(rules, "spirits", id);
    let scope = match bonus.scope {
        Scope::All => None,
        Scope::Action(id) => Some(display_name(rules, "matrix-actions", id)),
        Scope::Spirit(id) => Some(spirits(id)),
        Scope::OtherSpirits(not) => {
            let not: Vec<_> = not.iter().map(|id| spirits(id)).collect();
            Some(tr!("All but {spirits}", spirits = not.join(", ")))
        }
        Scope::Spell(category) => Some(spells_name(category).to_owned()),
        Scope::Specialization {
            covers: Specialized::Always,
            ..
        } => None,
        Scope::Specialization { name, covers } => {
            let skill = match bonus.source {
                Source::Granted { id, .. } => id,
                _ => "",
            };
            let name = specialization_name(rules, skill, name);
            Some(match covers {
                Specialized::LearnedInstead => tr!("{name}, learned instead (Edge)", name),
                _ => name,
            })
        }
    };
    let when = bonus.when.map(|c| display_name(rules, "conditions", c));
    when.or(scope)
}

/// What the bonus comes from; the specialization itself where it always counts.
pub fn bonus_source(rules: &Rules, bonus: &Bonus) -> String {
    match (bonus.scope, bonus.source) {
        (
            Scope::Specialization {
                name,
                covers: Specialized::Always,
            },
            Source::Granted { id, .. },
        ) => specialization_name(rules, id, name),
        _ => source_label(rules, bonus.source),
    }
}

/// "Rating 5 + Intuition 6".
pub fn sum_text(parts: &[(BasePart, i32)]) -> String {
    let mut text = String::new();
    for (part, n) in parts {
        text += match n {
            _ if text.is_empty() => "",
            ..0 => " - ",
            _ => " + ",
        };
        text += &base_part(*part, n.abs());
    }
    text
}

/// "(2 × Strength 4 + Body 5 + Reaction 3) / 3, rounded up".
pub fn base_text(base: &Base) -> String {
    match base {
        Base::Sum(parts) => sum_text(parts),
        Base::Limit(parts) => tr!("(2 × {sum}) / 3, rounded up", sum = sum_text(parts)),
        Base::Monitor(part, limbs) => {
            let own = tr!("8 + {part} / 2, rounded up", part = sum_text(&[*part]));
            match limbs {
                0 => own,
                n => tr!("{own}, + Cyberlimbs {n}", own, n),
            }
        }
    }
}

/// The values for tests with cyberlimbs, named: single limbs by name, then those used together.
pub fn limb_tests<'a>(rules: &'a Rules, character: &'a Character) -> Vec<(String, LimbTest<'a>)> {
    let tests = character.limb_tests(rules).into_iter();
    let tests = tests.map(|test| {
        let name = match test.limbs {
            TestLimbs::One(pick) => gear_label(rules, pick),
            TestLimbs::Arms(pair) => capitalized(&Striking::BothArms(pair).name()),
            TestLimbs::Legs => tr!("Both legs").into(),
            TestLimbs::WholeBody => tr!("Whole body").into(),
        };
        let name = match test.careful {
            true => tr!("{limbs}, careful coordination", limbs = name),
            false => name,
        };
        (name, test)
    });
    let mut tests: Vec<_> = tests.collect();
    tests.sort_by_cached_key(|(name, test)| match test.limbs {
        TestLimbs::One(_) => (false, sort_key(name)),
        _ => (true, Default::default()),
    });
    tests
}

/// "10 + 1D6"
pub fn initiative_text(initiative: &Initiative) -> String {
    tr!(
        "{base} + {dice}D6",
        base = initiative.base,
        dice = initiative.dice
    )
}

fn base_part(part: BasePart, n: i32) -> String {
    match part {
        BasePart::Defaulting => tr!("{n} untrained", n),
        BasePart::Attribute(a) => format!("{} {n}", attribute_name(a)),
        BasePart::LimbAttribute(a, with) => format!("{} {n} ({})", attribute_name(a), with.name()),
        BasePart::OffHand => tr!("{n} off hand", n),
        BasePart::HeavyBow => tr!("{n} Strength below the bow's Rating", n),
        BasePart::Skillsoft => tr!("Skillsoft {n} (no Edge)", n),
        BasePart::Essence(exact) if exact != Essence::points(n as u8) => {
            tr!("Essence {n} (from {exact})", n, exact)
        }
        BasePart::Essence(_) => tr!("Essence {n}", n),
        BasePart::Autosoft(soft) => format!("{} {n}", soft.name()),
        BasePart::Matrix(a) => format!("{} {n}", matrix_attribute_name(a)),
        BasePart::DeviceRating => tr!("Device Rating {n}", n),
        BasePart::WornArmor => tr!("Worn armor {n}", n),
        BasePart::Rating => tr!("Rating {n}", n),
        BasePart::Level => tr!("Level {n}", n),
        BasePart::Armor => tr!("Armor {n}", n),
        BasePart::Accessories => tr!("Accessories {n}", n),
        BasePart::Pilot => tr!("Pilot {n}", n),
        BasePart::KarmaEarned => tr!("Karma earned {n}", n),
        BasePart::Awarded => tr!("Awarded {n}", n),
        BasePart::Removed => tr!("Removed {n}", n),
        BasePart::StartsAtZero => tr!("{n} as it starts at 0 or more", n),
    }
}

/// "+4 dice to cast Combat spells"; `None` for what is no focus, or while it is not chosen
/// what the focus is for.
pub fn focus_text(rules: &Rules, pick: &GearPick) -> Option<String> {
    let does = rules.text("gear", &pick.id)?.does.as_deref()?;
    let force = pick.rating?;
    let of = match (pick.spells, &pick.spirit, &pick.power) {
        (Some(spells), ..) => spells_name(spells).to_owned(),
        (_, Some(spirit), _) => display_name(rules, "spirits", spirit),
        (.., Some(power)) => rated(power_label(rules, power), power.level),
        _ if does.contains("{of}") => return None,
        _ => String::new(),
    };
    let dice = by_text(BonusKind::Dice, force.into());
    Some(filled(
        does,
        &[("dice", &dice), ("force", &force), ("of", &of)],
    ))
}

/// "+2 dice".
pub fn by_text(kind: BonusKind, by: i32) -> String {
    let unit = match (kind, by) {
        (BonusKind::InitiativeDice, _) => return tr!("{by}D6", by = format!("{by:+}")),
        (BonusKind::Value, _) => return format!("{by:+}"),
        (BonusKind::Boxes, 1 | -1) => tr!("box"),
        (BonusKind::Boxes, _) => tr!("boxes"),
        (BonusKind::Dice, 1 | -1) => tr!("die"),
        (BonusKind::Dice, _) => tr!("dice"),
        (BonusKind::Threshold, _) => tr!("threshold"),
        (BonusKind::Glitch, _) => tr!("to the 1s for a glitch"),
        (BonusKind::Limit, _) => tr!("limit"),
        (BonusKind::Damage, _) => tr!("DV"),
        (BonusKind::Opposed, 1 | -1) => tr!("die for the opponent"),
        (BonusKind::Opposed, _) => tr!("dice for the opponent"),
    };
    format!("{by:+} {unit}")
}

/// "Improved Reflexes 2".
fn rated(name: String, rating: Option<u8>) -> String {
    match rating {
        Some(n) => format!("{name} {n}"),
        None => name,
    }
}

/// "Vision enhancement 2 (Glasses)".
pub fn source_label(rules: &Rules, source: Source) -> String {
    match source {
        Source::Granted { category, id, .. } => display_name(rules, category, id),
        Source::Quality(pick) => {
            let label = rated(display_name(rules, "qualities", &pick.id), pick.rating);
            let label = with_choice(label, pick.hand.map_or("", Side::name));
            // One can have several addictions.
            match pick
                .detail
                .as_ref()
                .filter(|_| pick.depends(rules).is_some())
            {
                Some(of) => with_choice(label, &detail_name(rules, ("qualities", &pick.id), of)),
                None => label,
            }
        }
        Source::Mentor(pick) => {
            let mentor = pick.mentor.as_deref().unwrap_or_default();
            display_name(rules, "mentor-spirits", mentor)
        }
        Source::Power(power) => {
            let label = rated(power_label(rules, power.pick), power.level);
            match power.focus {
                Some(focus) => format!("{label} ({})", display_name(rules, "gear", &focus.id)),
                None => label,
            }
        }
        Source::Gear { pick, host, .. } => {
            let label = rated(gear_label(rules, pick), pick.rating);
            match host {
                Some(host) => format!("{label} ({})", gear_label(rules, host)),
                None => label,
            }
        }
    }
}

pub fn test_name(test: Test) -> String {
    let name = match test {
        Test::AttributeBoost(a) => {
            return tr!(
                "Attribute Boost ({attribute})",
                attribute = attribute_name(a)
            );
        }
        Test::WallRunning => tr!("Wall Running"),
        Test::Scorched => tr!("Scorched"),
        Test::Composure => tr!("Composure"),
        Test::JudgeIntentions => tr!("Judge Intentions"),
        Test::Memory => tr!("Memory"),
        Test::DamageResistance => tr!("Damage Resistance"),
        Test::ToxinResistance => tr!("Toxin Resistance"),
        Test::StunRecovery => tr!("Stun recovery"),
        Test::PhysicalRecovery => tr!("Physical recovery"),
        Test::Surprise => tr!("Surprise"),
        Test::Defense => tr!("Defense"),
        Test::UnsteadyHands => tr!("Unsteady Hands"),
        Test::SensitiveSystem => tr!("Sensitive System"),
        Test::Attunement => tr!("Attunement"),
        Test::Spell(SpellAttack::DirectMana) => tr!("Direct, mana"),
        Test::Spell(SpellAttack::DirectPhysical) => tr!("Direct, physical"),
        Test::Spell(SpellAttack::Detection) => tr!("Detection"),
        Test::Spell(SpellAttack::ManaIllusion) => tr!("Mana illusion"),
        Test::Spell(SpellAttack::PhysicalIllusion) => tr!("Physical illusion"),
        Test::Spell(SpellAttack::MentalControl) => tr!("Mental control"),
        Test::Spell(SpellAttack::PhysicalChange) => tr!("Physical change"),
        Test::Drain => tr!("Drain"),
        Test::AdeptDrain => tr!("Adept Drain"),
        Test::Fading => tr!("Fading"),
        Test::Mentor => tr!("Mentor"),
        Test::PsychologicalAddiction => tr!("Addiction (psychological)"),
        Test::PhysiologicalAddiction => tr!("Addiction (physiological)"),
        Test::MatrixDamage => tr!("Resisting Matrix damage"),
        Test::BiofeedbackDamage => tr!("Resisting biofeedback damage"),
        Test::TraceDefense => tr!("Defense against Trace Icon"),
    };
    name.to_owned()
}

pub fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;

    #[test]
    fn listed_choices_follow_the_language() {
        let rules = Rules::load(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data").as_ref());
        let rules = rules.unwrap();
        let named = |id: &str, detail: &Picked| {
            let pick: GearPick = toml::from_str(&format!("id = \"{id}\"")).unwrap();
            let detail = Some(detail.clone());
            GearPick { detail, ..pick }
        };
        let in_both = |shown: &dyn Fn() -> String| Language::ALL.map(|l| l.during(shown));
        let detail = |pick: GearPick| in_both(&|| gear_detail(&rules, &pick).unwrap());
        let soft = named("software/knowsoft", &Picked::listed("knowledge-skill/law"));
        assert_eq!(detail(soft), ["Law", "Jura"]);
        let special = |skill: &str, id: &str| {
            let skill = format!("knowledge-skill/{skill}");
            in_both(&|| specialization_name(&rules, &skill, id))
        };
        assert_eq!(special("law", "criminal"), ["Criminal", "Strafrecht"]);
        // From the skill that answers its "[Corporation]".
        assert_eq!(special("mr-johnsons", "aztechnology"), ["Aztechnology"; 2]);
        let license = |of: Picked| detail(named("identity/fake-license", &of));
        let listed = license(Picked::listed("concealed-carry"));
        assert_eq!(listed, ["Concealed carry", "Verborgenes Tragen"]);
        // The player's own stays, also when it is the name of a listed one.
        let own = license(Picked::custom("Concealed carry"));
        assert_eq!(own, ["Concealed carry"; 2]);
        let whip = Picked::listed("weapon/monofilament-whip");
        let shown = in_both(&|| skill_label(&rules, "skill/exotic-melee-weapon", Some(&whip)));
        assert!(shown[0].ends_with("(Monofilament whip)"), "{shown:?}");
        assert!(shown[1].ends_with("(Monofilamentpeitsche)"), "{shown:?}");
        let page = in_both(&|| {
            page_reference(&rules, "gear", "weapon/monofilament-whip", |b| &b.code).unwrap()
        });
        assert_eq!(page, ["SR5 p. 423", "SR5 S. 425"]);
    }

    #[test]
    fn umlauts_are_ordered_like_their_vowels() {
        let mut names = [
            "Zauber",
            "Überleben",
            "Tauchen",
            "Ähre",
            "Bogen",
            "Straße",
            "Strast",
        ];
        names.sort_by_cached_key(|name| sort_key(name));
        let ordered = [
            "Ähre",
            "Bogen",
            "Straße",
            "Strast",
            "Tauchen",
            "Überleben",
            "Zauber",
        ];
        assert_eq!(names, ordered);
    }

    #[test]
    fn numbers_are_ordered_by_their_value() {
        let ordered = ["Medkit", "Medkit 2", "Medkit 10", "Medkit 10 mini"];
        assert!(ordered.is_sorted_by_key(|name| sort_key(name)));
    }

    #[test]
    fn a_version_goes_where_the_name_asks_for_it() {
        let shown = |name: &str, v: Option<&str>| versioned(name.into(), v.map(str::to_owned));
        let extended = "Detect [Life Form], Extended";
        assert_eq!(shown(extended, Some("Orks")), "Detect Orks, Extended");
        assert_eq!(shown("[Sense] Link", Some("Taste")), "Taste Link");
        assert_eq!(shown("Watcher", Some("Guard")), "Watcher (Guard)");
        assert_eq!(shown(extended, None), extended);
    }
}
