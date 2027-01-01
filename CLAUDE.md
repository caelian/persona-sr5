# Persona SR5

## Every edit in the app has an agent command

Whatever the player can change in a character through the app, an agent can change with an edit of its own: a variant of `Edit` in `crates/persona-sr5-mcp/src/edits.rs`. `replace_character` is no substitute.

- A change that adds or alters an edit in the app adds or alters its agent edit, with a test, in the same commit.
- Both do the same: what an edit changes besides its value, and the range it allows, is a function in `persona_sr5_core::edit` that the app and the agent edit call.
- Exempt is what changes no character: undo, files, windows, and the player's own settings and rule profiles.

## Tests have files of their own

Tests never stand in the file of the code they test. That file ends with `#[cfg(test)] mod tests;`, and the tests of `foo.rs` are in `foo/tests.rs`, split into `foo/tests/<topic>.rs` when there are many.

Many older files still have a `mod tests { … }` inside: don't copy that, and move it out when you change such a file's tests.

## Shared environment

Notes, rulings, book texts, test characters, tools and the board's source are shared by all tasks in `F:\Kepler\environments\persona-sr5-dev`, outside the repo. Read its `README.md` before starting work.
