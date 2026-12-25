# Cobaltite for VS Code

Starts the language server `cobaltite-lsp`, which shows problems, the outline,
where names and programs are defined, declarations on hover, and completes names and
reserved words. What it can do is under "Language server" in the
README of the project.

It is plain JavaScript, so there is nothing to compile. In this folder:

```
npm install
npx @vscode/vsce package --allow-missing-repository --skip-license
code --install-extension cobaltite-0.1.0.vsix
```

The first two download packages from npm. To try it without installing it, do only
the first, and start `code --extensionDevelopmentPath=<full path of this folder>`.

The server has to be built as well, in the folder of the project:

```
cargo build --release -p cobaltite-lsp
```

Then set `cobaltite.server.path` in the settings of VS Code to the full path of
`target/release/cobaltite-lsp` (on Windows `cobaltite-lsp.exe`), unless its folder is
in the `PATH`.

Files with other extensions than `.cbl`, `.cob`, `.cobol`, `.pco`, `.cpy` and
`.copy` have to be given the language COBOL with `files.associations`. There is no
highlighting of syntax in it; extensions for COBOL which have that can be used
together with it.
