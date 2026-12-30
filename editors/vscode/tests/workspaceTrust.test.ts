import { readFileSync } from "node:fs";
import { expect, it, vi } from "vitest";
import type { ExtensionContext } from "vscode";
import type { Executable } from "vscode-languageclient/node";
import { activate } from "../src/extension";

const { settings, workspace, launch } = vi.hoisted(() => {
  const settings = {
    "server.path": "tools/graphql-lsp",
    "server.env": { GRAPHQL_ANALYZER_TEST_OVERRIDE: "custom" },
  };
  return {
    settings,
    workspace: {
      isTrusted: false,
      getConfiguration: () => ({ get: (key: keyof typeof settings) => settings[key] }),
      createFileSystemWatcher: vi.fn(),
      registerTextDocumentContentProvider: vi.fn(),
      onDidChangeTextDocument: vi.fn(),
      onDidChangeConfiguration: vi.fn(),
    },
    launch: vi.fn<(run: Executable) => void>(),
  };
});

vi.mock("vscode", () => ({
  workspace,
  commands: { registerCommand: vi.fn() },
  EventEmitter: class {},
  ProgressLocation: { Notification: 1 },
  StatusBarAlignment: { Right: 1 },
  window: {
    createTextEditorDecorationType: vi.fn(),
    createOutputChannel: () => ({ appendLine: vi.fn() }),
    createStatusBarItem: () => ({ show: vi.fn() }),
    onDidChangeActiveTextEditor: vi.fn(),
    withProgress: vi.fn(),
  },
}));

vi.mock("../src/binaryManager", () => ({
  findServerBinary: (_context: unknown, _output: unknown, path?: string) => path || "bundled",
}));

vi.mock("vscode-languageclient/node", () => ({
  LanguageClient: class {
    constructor(_id: string, _name: string, options: { run: Executable }) {
      launch(options.run);
    }
    onDidChangeState = vi.fn();
  },
}));

it("marks both server overrides as restricted in the extension manifest", () => {
  const manifest = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8"));
  expect(manifest.capabilities.untrustedWorkspaces.restrictedConfigurations).toEqual(
    expect.arrayContaining(["graphql-analyzer.server.path", "graphql-analyzer.server.env"]),
  );
});

it.each([false, true])(
  "applies server overrides only with workspace trust (trusted=%s)",
  async (trusted) => {
    workspace.isTrusted = trusted;
    launch.mockClear();
    await activate({ subscriptions: [] } as unknown as ExtensionContext);

    expect(launch).toHaveBeenCalledOnce();
    const [run] = launch.mock.calls[0];
    expect.soft(run.command).toBe(trusted ? settings["server.path"] : "bundled");
    expect(run.options?.env?.GRAPHQL_ANALYZER_TEST_OVERRIDE).toBe(trusted ? "custom" : undefined);
  },
);
