# Persona

A Shadowrun 5th Edition character builder, written in Rust with [GPUI](https://www.gpui.rs/).

- `crates/persona-sr5-core`: rules data, character model, rules engine and the edits of a character.
- `crates/persona-sr5`: the desktop application.
- `tools`: generators for the rules data. Data files that have a `tools/gen_*.py` are generated: edit the generator and rerun it (`python -I tools/gen_skills.py .`), never the TOML.

## Adding sourcebook data

Book text stays out of the repository: only values and page references go in.

1. Add the book to `tools/books.toml` (PDF path, book id, page offset).
2. `python -I tools/extract_books.py <pdf-dir> <out-dir>` writes one text file per book, pages split by form feed. Needs `pdftotext` (Poppler; Git for Windows ships it). Right-aligned tables and two-column pages scramble under `-layout`: re-extract such a page without it (`pdftotext -enc UTF-8 -f N -l N`).
3. `python -I tools/find_field.py <pdf-dir> <book> <key>` lists the entries with a given field, with book pages (e.g. `Default` for skills).
4. Put the values into the generator and rerun it.

Shadowrun is a trademark of The Topps Company, Inc. This project is not affiliated with or endorsed by it.

## License

BSD-3-Clause. See `LICENSE`. The heading font, [DINish](https://github.com/playbeing/dinish), is under the SIL Open Font License 1.1, see `crates/persona-sr5/assets/dinish/OFL.txt`.
