# Architecture

How the parts of Persona work together, and the decisions behind them. What each crate and folder is for stands in the [README](README.md), the details in the comments of the code.

```mermaid
graph TD
    app[persona-sr5<br>desktop app] --> mcp[persona-sr5-mcp<br>agent server]
    app --> print[persona-sr5-print<br>PDF by a layout]
    app --> core[persona-sr5-core<br>rules, character, edits]
    mcp --> core
    core -.reads.-> data[(data/*.toml)]
    print -.reads.-> sheet[(data/play-sheet)]
```

`core` knows neither windows nor protocols, and `print` doesn't know what it draws. Whatever both the app and agents need belongs in `core`.

## A character is its choices

A `.psr5` file is the TOML of `Character` (`character/model.rs`) and holds only what the player chose. Dice pools, limits, costs and budgets are never stored: methods of `Character` compute them from the choices and the `Rules`, each time. So a corrected rule corrects every character, and no stored total can be out of date.

The exception is the career, where history counts. `Career` keeps the character as creation left them and a log of what was earned and bought, with the prices of that time: a price can hang on a quality that is gone since.

Two functions judge a character. An edit only keeps its own value in range:

- `Character::check` finds references that lead nowhere and malformed picks.
- `Character::creation_report` finds broken limits, overspent budgets and points left over. It relies on valid references, as the computed values do.

`Character::problems` runs them in this order. Each `Problem` names its `Area`, the part of the character to change.

Values are worked out anew whenever they are asked for, so they are never out of date, but hundreds of them collect all effects (`each_effect`) to draw one tab. That has to stay cheap: a test counts its lookups (`character/tests/work.rs`), and long tables are `Catalogue`s, searched with `by_id`. Only the app keeps something, the problems, until the character, the rules or the language change (`Judged`).

## The rules are data

`Rules::load` reads all of `data/` and checks it: an unknown id, a missing English text or an option that changes nothing is reported at the start, instead of giving wrong dice later.

- **Entries** have readable ids, `<kind>/<name>`, such as `quality/lucky` or `weapon/ares-predator-v`. Files store ids, never names. In code those of skills and qualities are types of their own, `SkillId` and `QualityId`, so that neither is taken for the other; the rest are text.
- **Texts** are apart from the rules, in `data/lang/<language>/<category>.toml`: name and book page by id. English is complete, other languages fall back to it. In code a category is the enum `rules::Category`, whose names are those files.
- **Effects** are typed (`rules/effect.rs`): a quality that adds dice says to which test, by how much and under which condition. Code that asks for the id of an entry is for what no effect can say. An entry whose effect can't be expressed yet has `unmodelled = true`.
- **Tests** with a fixed formula are the enum `rules::Test`, the only place their formula is in.

### Disputed rules are options

Where tables play a rule differently, `data/options/<id>.toml` has the question with its choices. A choice is a patch: it sets values in the data files. `Rules::playing` gives the rules with a character's choices applied, and characters with the same choices share one copy. The engine therefore never asks which option is on; it reads the value.

Of the choices for one option, the character's own counts first, then that of its rulesets, then that of its rule profile, then the usual one. The usual one is the rule as written (`raw`), unless the option names another as `default`.

Rule profiles are in the app's settings. A character follows one by name and carries a copy, so that its file plays the same on a computer without the profile.

## How an edit flows

```text
app:    menu or stepper ─ confirm_losses ─ Persona::edit ─┐
                                                          ├─ core::edit::… ─ Character::settle_as ─ problems
agent:  edit_character ─ edits::apply ─ make ─────────────┘
```

1. **The change** is a function in `core::edit`. It sets the value and all that follows from it, such as free points that are spent first. Whether the whole still adds up is not its business: a character may be wrong for a while, and the problems say so.
2. **Settling** ends every edit. `Character::settle_as` compares the character with the one before: during creation it only works out which skills are bought as a group, in play it writes what was bought into the log, with its price. `InPlay` says how it came about where the edit alone doesn't: bought, given, sold for a price. Edits therefore know nothing about careers unless the rules in play differ.
3. **Losses** are what an edit drops besides the thing edited, such as spells that go with a magic type. `core::edit::losses` names them. The app asks first, an agent reads them in the answer. Not named is what only follows the edited value, such as points that no longer fit a lower rating.
4. **Undo** keeps `Changes`, the places in the document that differ, not copies of the character. `wording.rs` goes over the same document for the changes in words, so a new field is in both without further work.

### Agents

The server works on a `Desk` of open characters. On its own it keeps them itself and writes files. In the app, `http.rs` passes each call to the UI thread, which lends the characters in its windows for that one call and takes back the result as one step to undo. There, agents and the player thus never work on two copies.

An edit names the `revision` of the character the agent has read and is refused if the player has changed it since. Several edits in one call are made all or none.

### Languages

The language is a setting of the thread. Texts for the player are written in English inside `tr!`, with the German ones in `language/german.toml`. Another thread starts in English: work that gives texts there has to run in `Language::during`.

### Texts of the app

What both a tab and the play sheet say, or several tabs, is in `texts/<topic>.rs` of the app: functions from the rules and the character to words. These modules name each of their imports and know nothing of GPUI; a tab never borrows a text from another tab. Words that agents read too are in `core`, in `names.rs` and `described.rs`.

### The play sheet

`play_sheet/sheet.rs` collects what there is to show, `persona-sr5-print` runs the Rune script of the layout with it. Our own sheet has no shortcuts that another layout wouldn't have.

## Where to change what

| For | Change |
|---|---|
| an entry in the rules | the generator in `tools/` if the file has one, else the TOML; the texts in `data/lang` |
| a new kind of effect | `Effect`, the place in `character/` where it counts, its words in `described.rs` |
| a disputed rule | a file in `data/options/` and its text; a value in the data for the engine to read, if there is none yet |
| a new edit | the function in `core::edit`, its use in the app, the variant of `Edit` with its `kind` and its arm in `make`, and `losses.rs` if it can drop something |
| a text that several parts of the app show | `texts/<topic>.rs` |
| a new choice in a character | a field in `model.rs`, `check` and `creation_report`, an edit |

## Rulings that shaped the code

The books contradict each other and leave gaps. These are the decisions that hold everywhere; a ruling on a single rule stands as a comment where it applies, marked "ruling" and often with its date.

- **As written, with a page.** Every rule value needs a book page. Where the books are silent or unclear, nobody guesses by analogy or takes the value of another program: the maintainer decides, and the decision is written down as a ruling.
- **The German edition wins** where it differs from the English one, as it has the errata worked in. Exceptions are rulings and are noted at the entry.
- **No book text in the repository**, only values and page references. What an entry does is told in words made from its effects (`described.rs`) or in short notes of our own.
- **Supported means fully.** An entry gets its rule effects, not only its name and price. What is missing is marked, never left out quietly.
- **Not only creation.** Limits of creation are checked only until the career starts; elsewhere only printed maximums hold.
- **Point-buy goes by the result.** The final ratings alone tell which skills were bought as a group, whatever is cheapest, however the player got there (`settle_groups`). With the other methods the player says where group points go.
- **Lost Magic is a matter of order.** What Essence loss takes depends on what was bought before and after it, so Magic and initiate grades are worked out anew from the log after every edit in play (`relive_magic`).
- **Free points first.** Raising an attribute or a knowledge skill spends free points, then Karma; lowering it gives back Karma first. Skill points are spent only where the player says so, and points never move from one rating to another by themselves.
- **What is built in doesn't go in twice** (`Gear::has_built_in`), so a feature that equals an item names it with `same-as`.
- **No printed rule, and told so.** What a drone rolls without the fitting autosoft is in no book. The value is provisional, kept in one function (`without_autosoft`) and labelled as "no printed rule" wherever it is shown.
