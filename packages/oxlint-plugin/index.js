import core from "@graphql-analyzer/core";

const projects = new Map();
const files = new WeakMap();

function getProject(cwd) {
  if (!projects.has(cwd)) projects.set(cwd, new core.GraphqlProject(cwd));
  return projects.get(cwd);
}

function makeRule(name, description) {
  return {
    meta: {
      type: "problem",
      docs: { description },
      schema: name ? [{ type: "object" }] : [],
    },
    create(context) {
      if (!/\.(?:[cm]?js|jsx|tsx?)$/i.test(context.filename)) return {};

      // All enabled rules register before Program runs. Share one analysis
      // per file so that overrides in one glob never affect another.
      const { sourceCode } = context;
      if (!files.has(sourceCode)) files.set(sourceCode, { overrides: {} });
      const file = files.get(sourceCode);
      if (name === "known-directives") {
        file.ignoredDirectives = new Set(context.options[0]?.ignoreClientDirectives);
      } else if (name) {
        const [options] = context.options;
        file.overrides[name] = options ? ["warn", options] : "warn";
      }

      return {
        Program() {
          file.diagnostics ??= getProject(context.cwd).lintFile(
            context.filename,
            sourceCode.text,
            JSON.stringify(file.overrides),
          );
          for (const d of file.diagnostics) {
            let rule = d.source === "graphql-linter" ? d.rule : null;
            if (d.rule === "known-directives" && file.ignoredDirectives) {
              rule = d.rule;
              const line = sourceCode.lines[d.line - 1];
              const directive = line.slice(d.column - 1).match(/^@[A-Za-z_][A-Za-z_0-9]*/)?.[0];
              if (file.ignoredDirectives.has(directive)) continue;
            }
            if (rule !== name) continue;
            context.report({
              message: d.message,
              loc: {
                start: { line: d.line, column: d.column - 1 },
                end: { line: d.endLine, column: d.endColumn - 1 },
              },
            });
          }
        },
      };
    },
  };
}

const rules = {
  "known-directives": makeRule("known-directives", "Check directive names and locations"),
  validation: makeRule(null, "Check GraphQL syntax and validate against the schema"),
};
for (const { name, description } of core.getRules()) {
  const kebab = name.replace(/([a-z])([A-Z])/g, "$1-$2").toLowerCase();
  rules[kebab] = makeRule(name, description);
}

export default { meta: { name: "graphql-analyzer" }, rules };
