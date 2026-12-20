# @graphql-analyzer/custom-rules

Shared GraphQL nodes and services for JavaScript lint rules. The ESLint plugin
re-exports the rule helpers and types. Most ESLint users can keep their existing
imports.

```js
import { requireGraphQLSchema } from "@graphql-analyzer/custom-rules";

export const noDeprecatedFields = {
  meta: { type: "problem", schema: [] },
  create(context) {
    requireGraphQLSchema("local/no-deprecated-fields", context);
    return {
      Field(node) {
        const field = node.typeInfo().fieldDef;
        if (field?.deprecationReason != null) {
          context.report({ node: node.name, message: field.deprecationReason });
        }
      },
    };
  },
};
```

Use `requireGraphQLOperations(ruleId, context)` for sibling operations and
fragments. Both helpers read `context.sourceCode.parserServices` and throw
when the requested service is unavailable.

## Adapter API

- `convertDocument(document, getSchema)` converts a graphql-js document with
  locations into a root node, tokens, comments and visitor keys. The runner
  assigns parent links during traversal. Locations use one-based lines and
  zero-based UTF-16 columns within the GraphQL document.
- `schemaFromDocuments(documents)` merges schema documents, including Apollo
  Federation subgraphs.
- `getSiblings(sources)` indexes operations and fragments from
  `{ location, document }` entries.

The package requires `graphql@^16.5.0`. It has no dependency on a lint runner.
