# VS Code Extension

Architecture and guidance for the VS Code extension.

---

## Extension Architecture

Each system handles a different aspect of editor support.

| System             | Purpose                                     | Scope                                      |
| ------------------ | ------------------------------------------- | ------------------------------------------ |
| `documentSelector` | LSP features (diagnostics, hover, goto def) | Controls which files get IDE features      |
| Grammar injection  | Syntax highlighting only                    | Visual coloring, no semantic understanding |
| File watcher       | Disk events only                            | File creation, deletion, and renaming      |

## Extension changes

- Keep TS/JS in `documentSelector` for embedded GraphQL, including when optimizing performance.
- Minimize activation events and load features lazily where possible.
- Keep all user-facing strings localizable.
- Run the Playwright suite from the repository root with `pnpm --filter graphql-analyzer run test:e2e`.

---

## Key Files

| File                   | Purpose                     |
| ---------------------- | --------------------------- |
| `src/extension.ts`     | Extension entry point       |
| `src/binaryManager.ts` | LSP binary lifecycle        |
| `syntaxes/`            | TextMate grammars           |
| `package.json`         | Extension manifest          |
| `e2e/`                 | Playwright end-to-end tests |
