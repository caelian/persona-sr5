use super::*;

/// The section's lines as "label: value".
pub(crate) fn lines(entry: &Entry, title: &str) -> Vec<String> {
    let sections = entry.sections.iter().filter(|s| s.title == title);
    let lines = sections.flat_map(|s| &s.lines);
    lines.map(|(label, by)| format!("{label}: {by}")).collect()
}
