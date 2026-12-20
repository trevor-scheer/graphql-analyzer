---
graphql-analyzer-oxlint-plugin: minor
graphql-analyzer-core: minor
---

Run custom GraphQL visitors on embedded JavaScript and TypeScript documents through `defineGraphQLRule`. Install `@graphql-analyzer/custom-rules` and `graphql` to opt in. Native rules keep their existing dependencies. ([#1159](https://github.com/trevor-scheer/graphql-analyzer/pull/1159))

Expose `GraphqlProject.extractFile` and `projectSources` for project-scoped block positions, schema and sibling documents.
