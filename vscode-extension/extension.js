const vscode = require("vscode");

const KEYWORDS = ["contract", "task", "use", "enum", "goal"];
const TYPES = ["bool", "int", "string"];
const LITERALS = ["true", "false"];

function activate(context) {
  const provider = vscode.languages.registerCompletionItemProvider("kettle", {
    provideCompletionItems(document) {
      const items = [];

      for (const word of KEYWORDS) {
        items.push(new vscode.CompletionItem(word, vscode.CompletionItemKind.Keyword));
      }
      for (const word of TYPES) {
        items.push(new vscode.CompletionItem(word, vscode.CompletionItemKind.TypeParameter));
      }
      for (const word of LITERALS) {
        items.push(new vscode.CompletionItem(word, vscode.CompletionItemKind.Constant));
      }

      // бонус: типи і варіанти, оголошені у цьому ж файлі (Session, Cookie, Authentication...)
      const declared = new Set();
      for (const m of document.getText().matchAll(/\b[A-Z][A-Za-z0-9_]*\b/g)) {
        declared.add(m[0]);
      }
      for (const name of declared) {
        const item = new vscode.CompletionItem(name, vscode.CompletionItemKind.Class);
        item.detail = "оголошено у цьому файлі";
        items.push(item);
      }

      return items;
    },
  });

  context.subscriptions.push(provider);
}

function deactivate() {}

module.exports = { activate, deactivate };