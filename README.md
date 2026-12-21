# Persona

A Shadowrun 5th Edition character builder, written in Rust with [GPUI](https://www.gpui.rs/).

- `crates/persona-sr5-core`: rules data, character model and rules engine.
- `crates/persona-sr5`: the desktop application.
- `tools`: generators for the rules data. Data files that have a `tools/gen_*.py` are generated: edit the generator and rerun it (`python -I tools/gen_skills.py .`), never the TOML.

Shadowrun is a trademark of The Topps Company, Inc. This project is not affiliated with or endorsed by it.

## License

BSD-3-Clause. See `LICENSE`.
