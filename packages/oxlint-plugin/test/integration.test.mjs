import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  realpathSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const require = createRequire(import.meta.url);
const oxlint = join(dirname(require.resolve("oxlint/package.json")), "bin/oxlint");

function project(t, files, rules, overrides = []) {
  const root = mkdtempSync(join(realpathSync(tmpdir()), "graphql-oxlint-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const scope = join(root, "node_modules/@graphql-analyzer");
  mkdirSync(scope, { recursive: true });
  symlinkSync(
    fileURLToPath(new URL("../", import.meta.url)),
    join(scope, "oxlint-plugin"),
    "junction",
  );
  const config = { jsPlugins: ["@graphql-analyzer/oxlint-plugin"], rules, overrides };
  writeFileSync(join(root, ".oxlintrc.json"), JSON.stringify(config));
  for (const [path, text] of Object.entries(files)) {
    const file = join(root, path);
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, text);
  }
  return root;
}

function lint(root, ...paths) {
  const result = spawnSync(process.execPath, [oxlint, "-f", "json", ...paths], {
    cwd: root,
    encoding: "utf8",
  });
  assert.ifError(result.error);
  assert.ok([0, 1].includes(result.status), result.stderr + result.stdout);
  assert.ok(result.stdout.trimStart().startsWith("{"), result.stderr + result.stdout);
  const { diagnostics, number_of_files } = JSON.parse(result.stdout);
  assert.ok(number_of_files > 0);
  return diagnostics.map(({ filename, code, message, labels, severity }) => {
    const { offset, length } = labels[0].span;
    const token = readFileSync(join(root, filename))
      .subarray(offset, offset + length)
      .toString();
    return { filename, code, message, token, severity };
  });
}

test("checks embedded schema and operations, including validation, without linting Relay", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": `schema: schema/**/*.graphql.ts
documents: client/**/*.{ts,tsx}
extensions:
  graphql-analyzer:
    extractConfig:
      modules: [{ name: graphql-modules, identifier: gql }]
      globalGqlIdentifierName: false
`,
      "schema/types.graphql.ts":
        'import {gql} from "graphql-modules";\nexport const schema = gql`\n  """Description"""\n  type Query { hello: String }\n`;',
      "client/query.ts":
        "// oxlint-disable-next-line no-unused-expressions\n/* GraphQL */ `\n  query UserQuery { hello badField }\n`;",
      "client/relay.tsx":
        'import {graphql} from "react-relay"; export const q = graphql`query RelayQuery { nope }`;',
      "client/valid.ts": "export const valid = /* GraphQL */ `query Hello { hello }`;",
      "outside.ts": "export const outside = /* GraphQL */ `query OutsideQuery { nope }`;",
    },
    {
      "graphql-analyzer/validation": "error",
      "graphql-analyzer/naming-convention": [
        "error",
        { OperationDefinition: { forbiddenSuffixes: ["Query"] } },
      ],
      "graphql-analyzer/description-style": ["warn", { style: "inline" }],
    },
  );
  const diagnostics = lint(root, "schema", "client", "outside.ts");
  assert.deepEqual(diagnostics.map((d) => [d.code, d.token, d.severity]).sort(), [
    ["graphql-analyzer(description-style)", '"""Description"""', "warning"],
    ["graphql-analyzer(naming-convention)", "UserQuery", "error"],
    ["graphql-analyzer(validation)", "badField", "error"],
  ]);
});

test("resolves unvisited sibling fragments and reports invalid inline fields", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": "schema: schema.graphql\ndocuments: src/**/*.js\n",
      "schema.graphql": "type Query { hello: String }",
      "src/fragment.js": "export const fragment = gql`fragment Fields on Query { hello }`;",
      "src/operation.js": "export const query = gql`query Get { ...Fields }`;",
      "src/bad.js": "export const query = gql`query Bad { missing }`;",
      "src/syntax.js": "export const query = gql`query Wrong { ) }`;",
    },
    { "graphql-analyzer/validation": "error" },
  );
  assert.deepEqual(lint(root, "src/operation.js"), []);
  const [invalid] = lint(root, "src/bad.js");
  assert.equal(invalid.token, "missing");
  assert.match(invalid.message, /does not have a field/);
  const [syntax] = lint(root, "src/syntax.js");
  assert.equal(syntax.code, "graphql-analyzer(validation)");
});

test("reports inline lint spans and scopes options to their matching files", (t) => {
  const files = {
    ".graphqlrc.yml": "schema: schema.graphql\ndocuments: '*.ts'\n",
    "schema.graphql": "type Query { hello: String }",
    "a.ts": "export const a = gql`query AQuery { hello hello }`;",
    "b.ts": "export const b = gql`query BQuery { hello hello }`;",
  };
  const root = project(
    t,
    files,
    { "graphql-analyzer/no-duplicate-fields": "error" },
    ["a.ts", "b.ts"].map((file, i) => ({
      files: [file],
      rules: {
        "graphql-analyzer/naming-convention": [
          "warn",
          { OperationDefinition: { forbiddenSuffixes: [i ? "Mutation" : "Query"] } },
        ],
      },
    })),
  );
  const diagnostics = lint(root, "a.ts", "b.ts");
  assert.deepEqual(diagnostics.map((d) => [d.filename, d.token]).sort(), [
    ["a.ts", "AQuery"],
    ["a.ts", "hello"],
    ["b.ts", "hello"],
  ]);
});

test("fails with a configuration error when the schema cannot be loaded", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": "schema: missing.graphql\ndocuments: '*.ts'\n",
      "query.ts": "export const doc = gql`query Hello { hello }`;",
    },
    { "graphql-analyzer/validation": "error" },
  );
  const result = spawnSync(process.execPath, [oxlint, "-f", "default", "query.ts"], {
    cwd: root,
    encoding: "utf8",
  });
  assert.equal(result.status, 1);
  assert.match(result.stdout + result.stderr, /No local schema files loaded/);
});

const customPlugin = `
import { defineGraphQLRule } from "@graphql-analyzer/oxlint-plugin/custom-rules";
export default {
  meta: { name: "local" },
  rules: {
    field: defineGraphQLRule({
      meta: { schema: [{ type: "string" }], messages: { found: "{{name}} on {{type}} ({{count}})" } },
      create(context) {
        const { schema, siblingOperations } = context.sourceCode.parserServices;
        return {
          Field(node) {
            if (node.name.value !== context.options[0]) return;
            if (node.parent.type !== "SelectionSet") throw Error("missing parent");
            if (node.typeInfo().parentType !== schema.getQueryType()) throw Error("wrong type");
            context.report({
              node: node.name, messageId: "found",
              data: { name: node.rawNode().name.value, type: node.typeInfo().parentType.name,
                count: siblingOperations.getFragment("Other").length },
            });
          },
        };
      },
    }),
    operation: defineGraphQLRule({
      meta: { schema: [] },
      create(context) {
        return { "OperationDefinition:exit"(node) {
          context.report({ node: node.name, message: "Check the operation" });
        } };
      },
    }),
  },
};`;

function customProject(t, files, rules) {
  const root = project(t, { "rules.mjs": customPlugin, ...files }, rules);
  const config = join(root, ".oxlintrc.json");
  const settings = JSON.parse(readFileSync(config));
  settings.jsPlugins.push("./rules.mjs");
  writeFileSync(config, JSON.stringify(settings));
  return root;
}

test("custom node visitors share schema, siblings and host positions with native rules", (t) => {
  const root = customProject(
    t,
    {
      ".graphqlrc.yml": `schema: schema.ts
documents: src/**/*.ts
extensions:
  graphql-analyzer:
    extractConfig:
      modules: [{ name: graphql-modules, identifier: gql }]
      globalGqlIdentifierName: false
`,
      "schema.ts":
        'import { gql } from "graphql-modules"; export const schema = gql`type Query { hello: String }`;',
      "src/sibling.ts": "export const f = /* GraphQL */ `fragment Other on Query { hello }`;",
      "src/relay.ts":
        'import {graphql} from "react-relay"; export const q = graphql`query Relay { hello }`;',
      "src/query.ts":
        "// 😀\r\nexport const a = /* GraphQL */ `query A { hello }`; export const b = /* GraphQL */ `query B {\r\n hello missing }`;",
      "outside.ts": "export const q = /* GraphQL */ `query Outside { hello }`;",
    },
    {
      "local/field": ["error", "hello"],
      "local/operation": "warn",
      "graphql-analyzer/validation": "error",
    },
  );
  const diagnostics = lint(root, "src/query.ts", "src/relay.ts", "outside.ts");
  assert.deepEqual(diagnostics.map(({ code, token }) => [code, token]).sort(), [
    ["graphql-analyzer(validation)", "missing"],
    ["local(field)", "hello"],
    ["local(field)", "hello"],
    ["local(operation)", "A"],
    ["local(operation)", "B"],
  ]);
  for (const d of diagnostics.filter((d) => d.code === "local(field)")) {
    assert.equal(d.message, "hello on Query (1)");
  }
});

test("a syntax error doesn't hide custom reports from another block", (t) => {
  const root = customProject(
    t,
    {
      ".graphqlrc.yml": "schema: schema.graphql\ndocuments: '*.ts'\n",
      "schema.graphql": "type Query { hello: String }",
      "src.ts":
        "export const q = gql`query Bad { ) }`; export const v = gql`query Valid { hello }`;",
    },
    { "graphql-analyzer/validation": "error", "local/operation": "error" },
  );
  const diagnostics = lint(root, "src.ts");
  assert.ok(diagnostics.some((d) => d.code === "graphql-analyzer(validation)"));
  assert.deepEqual(
    diagnostics.filter((d) => d.code === "local(operation)").map((d) => d.token),
    ["Valid"],
  );
});

test("custom rules keep project snapshots separate", (t) => {
  const root = customProject(
    t,
    {
      ".graphqlrc.yml": `projects:
  a:
    schema: a/schema.graphql
    documents: a/**/*.ts
  b:
    schema: b/schema.graphql
    documents: b/**/*.ts
`,
      "a/schema.graphql": "type Query { hello: String }",
      "b/schema.graphql": "schema { query: Root } type Root { hello: Int }",
      "a/query.ts": "export const a = gql`query First { hello }`;",
      "a/fragment.ts": "export const fragment = gql`fragment Other on Query { hello }`;",
      "b/query.ts": "export const b = gql`query Second { hello }`;",
    },
    { "local/field": ["error", "hello"] },
  );
  assert.deepEqual(
    lint(root, "a/query.ts", "b/query.ts")
      .map((d) => d.message)
      .sort(),
    ["hello on Query (1)", "hello on Root (0)"],
  );
});
