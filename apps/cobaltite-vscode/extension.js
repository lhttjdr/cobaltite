// Starts the language server of Cobaltite (apps/cobaltite-lsp), which does all of
// the work. It finds its settings in cobaltite.toml files, and asks itself to be
// told about changes to files.

const vscode = require("vscode");
const { LanguageClient } = require("vscode-languageclient/node");

let client;

async function start() {
  const command = vscode.workspace.getConfiguration("cobaltite").get("server.path");
  const documentSelector = ["file", "untitled"].map((scheme) => ({ scheme, language: "cobol" }));
  client = new LanguageClient("cobaltite", "Cobaltite", { command }, { documentSelector });
  try {
    await client.start();
  } catch (e) {
    client = undefined;
    const message = `The language server ${command} cannot be started: ${e.message ?? e}`;
    const settings = "Open Settings";
    // Not awaited, as it stays until it is closed.
    vscode.window.showErrorMessage(message, settings).then((chosen) => {
      if (chosen === settings) {
        vscode.commands.executeCommand("workbench.action.openSettings", "cobaltite.server.path");
      }
    });
  }
}

async function stop() {
  const old = client;
  client = undefined;
  await old?.dispose();
}

let last = Promise.resolve();

/** One after the other, also if it is asked for again before it is done. */
function restart() {
  last = last.then(stop, stop).then(start);
  return last;
}

exports.activate = (context) => {
  context.subscriptions.push(
    vscode.commands.registerCommand("cobaltite.restart", restart),
    vscode.workspace.onDidChangeConfiguration((e) => {
      if (e.affectsConfiguration("cobaltite.server.path")) {
        restart();
      }
    }),
  );
  return restart();
};

exports.deactivate = stop;
