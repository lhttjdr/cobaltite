# Rule files of users

What a user adds to the built-in data on releases, rules and directives. For the user: [docs/using/rule-files.md](../docs/using/rule-files.md). Cases: [cases/user-rule-files.tsv](cases/user-rule-files.tsv).

## Purpose and limits

- A rule file of `--rules` or `rules = [...]` can have `vendor`, `[release]`, `[since]`, `[directive]` and `[why]`, with the keys of the built-in files.
- `[directive]` is only for Micro Focus: the other vendors have no directives as data.
- The reserved words and the syntax of a release cannot be given.

## Parts

| File | Part |
| --- | --- |
| `crates/cobaltite-rules/src/layers.rs` | `Layers`: what each file says of each rule; the release of a name (`named_release`); the values of a release (`for_release`); where a value is from (`origins`) |
| `crates/cobaltite-rules/src/file.rs` | reads the files in their order into `Rules` and `Layers` |
| `crates/cobaltite-rules/src/releases.rs` | `Vendor::with_release`, `built_in`, `before_patch` |
| `crates/cobaltite-rules/src/directive_files.rs` | `Directives::of_user` |
| `crates/cobaltite-rules/src/options/mf.rs` | asks the directives of the user before the built-in ones |
| `apps/cobaltite-cli/src/main.rs`, `crates/cobaltite-project/src/lib.rs` | the name of a release in `--dialect` and in a project |
| `apps/cobaltite-cli/src/rules.rs` | `rules --why` |

`Rules` goes to all users: run, compiled programs, Java, check, lint, the graph and the language server. None of them asks the files.

## Data and states

- `Rules.syntax` is the name which the code and the built-in data know; `Rules.own_release` is the name of the user's release, where there is one.
- `Layers` is kept in `Rules`, not for the whole process: two projects of the language server can add different releases with one name.
- A `Step` is what one file says of one rule: its value for the first release and those of its `since`, each with line and comment.

## Steps

1. The files are read in order. Each `[release]` is added to the releases of the vendor before the `since` of the same file is read.
2. After the last file the vendor is compared with the syntax, and the rules get the values of the release of that syntax.
3. `--dialect` or the project names a release: `named_release` finds it, and `for_release` gives each rule which differs by release its value there. A rule whose value is not the one of the release before was changed by an option, and stays.

## Decisions

- **A release of a user is its nearest built-in ancestor for the code.** The code and the grammars name releases, so a name of its own would have to be known at each of these places; one which was missed would do something else without a message.
- **Of a directive which Cobaltite knows, a file says only where it is there.** The grammars read directives too, so another outcome would hold in one half only.
- **A value without `since` holds at every release**, also where it equals the built-in one: the file says it.
- **A patch which is not listed is the release before it, with a warning.** Updates are not taken so, as they change rules (`2.3` and its updates differ in directives).

## Refusals

- Mistakes in a file: with file and line, when it is read (`file.rs`, `layers.rs`, `directive_files.rs`).
- An unknown release: `parse_args` for `--dialect`; for a project `Config::check`, or, where the project has a rule file, `rules_of`, which every command asks before it reads a source.

## Known limits

- `rules --why` does not take `--project`: the files of a project can have different rules.
- The language server does not show the warning on a patch which is not listed. The commands with a document keep what they told of the settings (`reading::tell_setting`), each text once, and give it as diagnostics without a position.
- One rule spelled in two ways is one rule by its `known_key`; twice outside `since` or twice in one `since` is an error, so that each release has one value and `--why` one place for it.
