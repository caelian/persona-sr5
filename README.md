# Persona

A Shadowrun 5th Edition character builder, written in Rust with [GPUI](https://www.gpui.rs/).

- `crates/persona-sr5-core`: rules data, character model, rules engine and the edits of a character.
- `crates/persona-sr5`: the desktop application.
- `crates/persona-sr5-mcp`: an MCP server, so that an AI agent can look up the rules and build characters.
- `crates/persona-sr5-print`: draws a PDF by a layout, a folder with a script in [Rune](https://rune-rs.github.io/), its fonts and pictures. The app prints the play sheet with it.
- `data/play-sheet`: the layout of the play sheet, in Rune. `pen`, `page`, `flow`, `tables` and `cards` draw, the other modules say what each chapter shows. `stats` and `art` hold the attributes and the artwork of each archetype.
- `tools`: generators for the rules data. Data files that have a `tools/gen_*.py` are generated: edit the generator and rerun it (`python -I tools/gen_skills.py .`), never the TOML.

How these work together, and why they are as they are: [ARCHITECTURE.md](ARCHITECTURE.md).

## Using it from an AI agent

### In the app

An agent can work on the characters you have open, while you watch: switch it on under File > AI agents…, copy the command shown there and run it once to register Persona in Claude Code.

- **Off by default.** While on, it takes requests only from this computer, only with the secret token in the command, and none from web pages.
- **You stay in charge.** The agent reads and edits; creating, opening, saving and closing is up to you. Each of its calls is one step to undo, and a notification tells you what it changed.
- **`#1` in the title bar** is the number the agent knows the window by.
- **No edits behind your back.** They are refused while a dialog, a menu or the page of rule profiles is open.

### Without the app

The MCP server lets an agent look up the rules and build, check and save characters, without the app running.

1. Build it, or use the one that comes with the installed app, `%LocalAppData%\PersonaSR5\current\persona-sr5-mcp.exe`:

   ```sh
   cargo build --release -p persona-sr5-mcp
   ```

2. Register the program as a stdio server, for example in Claude Code:

   ```sh
   claude mcp add persona -- <repository>/target/release/persona-sr5-mcp
   ```

Good to know:

- **Nothing to configure.** It uses the rule profiles set in the app, and new characters start with the same one.
- **Saving is explicit.** The agent works on a character in memory and writes a `.psr5` file only when it saves.
- **Several characters at once.** One session can have more than one open, each with its own rules.
- **One program per file.** Don't edit a character in the app and through this server at the same time: neither sees the other's changes. The one that saves second warns before it replaces them.

## When something goes wrong

The app writes errors and crashes to `persona.log`, beside its settings: `%AppData%\Persona SR5` on Windows, `~/Library/Application Support/Persona SR5` on macOS, `~/.config/Persona SR5` on Linux. Add the file to a bug report, but read it first: it can name folders and files of yours.

## Handing it out

`python -I tools/package.py` builds the app and the MCP server and packs them with [Velopack](https://velopack.io/), into `target/package`. It needs the .NET SDK, 10 or newer, and [cargo-about](https://github.com/EmbarkStudios/cargo-about) (`cargo install --locked --features cli cargo-about`); Windows only so far.

- **`PersonaSR5-win-Setup.exe`** installs for the current user, without administrator rights, and opens `.psr5` files with Persona.
- **`PersonaSR5-win-Portable.zip`** runs from any folder and leaves the system as it is: `.psr5` files are opened from the app, or by choosing it in "Open with".
- The other files are for updates, which the app doesn't look for yet.

Both keep the rules data in the folder `data` beside the program. An update replaces the program's whole folder, with any changes made in it.

The licenses of the libraries are in `licenses.html` beside the program, opened from Help > About. A library with a license that `tools/about.toml` doesn't list stops the packaging: add the license there if it may be handed out with Persona.

To make a release, raise the version in `Cargo.toml` and push a tag with the same version, e.g. `v0.2.0`: GitHub runs the tests, builds the packages and drafts a release with them, to be published by hand.

## Adding sourcebook data

Book text stays out of the repository: only values and page references go in.

1. Add the book to `tools/books.toml` (PDF path, book id, page offset).
2. `python -I tools/extract_books.py <pdf-dir> <out-dir>` writes one text file per book, pages split by form feed. Needs `pdftotext` (Poppler; Git for Windows ships it). Right-aligned tables and two-column pages scramble under `-layout`: re-extract such a page without it (`pdftotext -enc UTF-8 -f N -l N`).
3. `python -I tools/find_field.py <pdf-dir> <book> <key>` lists the entries with a given field, with book pages (e.g. `Default` for skills).
4. Put the values into the generator and rerun it.

Shadowrun is a trademark of The Topps Company, Inc. This project is not affiliated with or endorsed by it.

## License

BSD-3-Clause. See `LICENSE`. The font of headings and play sheets, [DINish](https://github.com/playbeing/dinish), is under the SIL Open Font License 1.1, see `data/play-sheet/fonts/OFL.txt`.
