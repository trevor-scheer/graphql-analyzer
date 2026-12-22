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

test("the native project applies each override set to the original lint config", (t) => {
  const source = "query Hello { hello hello }";
  const root = project(
    t,
    {
      ".graphqlrc.yml": `schema: schema.graphql
documents: query.graphql
extensions:
  graphql-analyzer:
    lint:
      rules:
        noDuplicateFields: warn
`,
      "schema.graphql": "type Query { hello: String }",
      "query.graphql": source,
    },
    {},
  );
  const { GraphqlProject } = require("@graphql-analyzer/core");
  const analyzer = new GraphqlProject(root);
  function duplicateCount(overrides) {
    return analyzer
      .lintFile(join(root, "query.graphql"), source, JSON.stringify(overrides))
      .filter((d) => d.rule === "noDuplicateFields").length;
  }

  assert.equal(duplicateCount(), 1);
  assert.equal(duplicateCount({ noDuplicateFields: "off" }), 0);
  assert.equal(duplicateCount({ noDuplicateFields: "off" }), 0);
  assert.equal(duplicateCount({ noAnonymousOperations: "warn" }), 1);
  assert.equal(duplicateCount({ noDuplicateFields: "off" }), 0);
  assert.equal(duplicateCount(), 1);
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

test("checks extension members at their original template locations", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": "schema: schema/*.ts\ndocuments: client/*.ts\n",
      "schema/types.ts": `import { gql } from "graphql-modules"; export const schema = gql\`
        type Query { one: Int }
        input Filter { id: ID }
        enum Color { RED }
        interface Item { id: ID }
      \`;`,
      "schema/extensions.ts": `import { gql } from "graphql-modules"; export const first = gql\`extend type Query { two: Int }\`;
        export const more = gql\`
          extend type Query {
            """Field"""
            getThree("""Argument""" filter: Filter): Int
          }
          extend input Filter { """Input""" color: Color }
          extend enum Color { """Value""" BLUE }
          extend interface Item { """Interface field""" label: String }
        \`;`,
    },
    {
      "graphql-analyzer/validation": "error",
      "graphql-analyzer/description-style": ["error", { style: "inline" }],
      "graphql-analyzer/naming-convention": [
        "error",
        {
          FieldDefinition: "camelCase",
          "FieldDefinition[parent.name.value=Query]": { forbiddenPrefixes: ["get"] },
        },
      ],
    },
  );
  const diagnostics = lint(root, "schema/extensions.ts");
  assert.deepEqual(diagnostics.map((d) => d.token).sort(), [
    '"""Argument"""',
    '"""Field"""',
    '"""Input"""',
    '"""Interface field"""',
    '"""Value"""',
    "getThree",
  ]);
});

test("configures known directives without losing or duplicating other validation errors", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": "schema: schema.graphql\ndocuments: '*.ts'\n",
      "schema.graphql": "type Query { hello: String }",
      "query.ts": "export const query = gql`query Hello { hello @local @unexpected }`;",
      "bad.ts": "export const query = gql`query Bad { missing }`;",
    },
    {
      "graphql-analyzer/validation": "error",
      "graphql-analyzer/known-directives": ["warn", { ignoreClientDirectives: ["@local"] }],
    },
  );
  assert.deepEqual(
    lint(root, "query.ts", "bad.ts")
      .map((d) => [d.code, d.token, d.severity])
      .sort(),
    [
      ["graphql-analyzer(known-directives)", "@unexpected", "warning"],
      ["graphql-analyzer(validation)", "missing", "error"],
    ],
  );
});

test("checks a split schema and sibling fragments with GraphQL ESLint migration options", (t) => {
  const root = project(
    t,
    {
      ".graphqlrc.yml": `schema: server/**/*.graphql.ts
documents: client/**/*.{ts,tsx}
extensions:
  graphql-analyzer:
    extractConfig:
      modules: [{ name: graphql-modules, identifier: gql }]
      globalGqlIdentifierName: false
`,
      "server/base.graphql.ts": `import { gql } from "graphql-modules";
        export const schema = gql\`
          interface Charge { id: ID! }
          type Card implements Charge { id: ID! text: String }
          type Query { "Health" ping: Boolean }
        \`;`,
      "server/charges.graphql.ts": `import { gql } from "graphql-modules";
        export const schema = gql\`
          extend type Query {
            "Look up a \\\`charge\\\`"
            charge: Charge
            missingDescription: Summary
          }
          "Totals"
          # eslint-disable-next-line @graphql-eslint/strict-id-in-types -- aggregate
          type Summary { count: Int }
        \`;`,
      "client/charges.ts":
        "export const query = /* GraphQL */ `query Charges { charge { ...Details missingField } }`;",
      "client/details.tsx":
        "export const fragment = /* GraphQL */ `fragment Details on Charge { id ... on Card { text } }`;",
    },
    { "graphql-analyzer/validation": "error" },
    [
      {
        files: ["server/**/*.graphql.ts"],
        rules: {
          "graphql-analyzer/description-style": ["error", { style: "inline" }],
          "graphql-analyzer/require-description": ["error", { rootField: true }],
          "graphql-analyzer/strict-id-in-types": "error",
        },
      },
      {
        files: ["client/**/*.{ts,tsx}"],
        rules: {
          "graphql-analyzer/require-selections": "error",
          "graphql-analyzer/unique-names": "error",
        },
      },
    ],
  );
  assert.deepEqual(
    lint(root, "server", "client")
      .map((d) => [d.filename.replaceAll("\\", "/"), d.code, d.token])
      .sort(),
    [
      ["client/charges.ts", "graphql-analyzer(validation)", "missingField"],
      ["server/charges.graphql.ts", "graphql-analyzer(require-description)", "missingDescription"],
    ],
  );
});
