# GraphQL Analyzer for Codex

Use Codex to validate GraphQL operations against your schema, lint documents,
inspect types, and find definitions and references. The plugin runs the local
[GraphQL Analyzer MCP server](../../crates/mcp/README.md) over stdio.

## Install

1. [Install the GraphQL Analyzer CLI](../../README.md#cli-usage) and confirm that
   `graphql mcp --help` works on the same `PATH` as Codex.
2. Add the marketplace and install the plugin.

   ```sh
   codex plugin marketplace add trevor-scheer/graphql-analyzer
   codex plugin add graphql-mcp@graphql-analyzer
   ```

3. Start a new Codex session in a project with a [GraphQL configuration](../../crates/config/README.md)
   such as `.graphqlrc.yaml`. The server looks for that configuration in the
   session's working directory and its parents.

## Verify

Ask Codex to use `list_projects` to show the loaded GraphQL projects. Then ask it
to validate an operation with `validate_document` or find usages of a fragment
with `find_references`. For a multi-project configuration, specify the project name.

If the server fails to start, check that `graphql` is available and run
`graphql validate` in the same directory to check configuration and schema loading.

## Test a local checkout

Use `codex plugin marketplace add /absolute/path/to/graphql-analyzer` in place
of the GitHub command above. Open `test-workspace/eslint-migration/` in Codex.
Ask it to validate `query Test { version }` and `query Test { missingField }`.
Only the second query should report an unknown field.

Keep the server configuration in `.mcp.json` with no fixed working directory.
The portable `mcp.json` format starts the server in the plugin cache, where it
cannot discover the project's configuration.
