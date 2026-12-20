import { buildASTSchema, Kind } from "graphql";
import type { DocumentNode } from "graphql";
import { mergeTypeDefs } from "@graphql-tools/merge";

export function schemaFromDocuments(definitions: DocumentNode[]) {
  const typeDefs = mergeTypeDefs(definitions);
  const federation = typeDefs.definitions.some(
    (node) =>
      (node.kind === Kind.SCHEMA_EXTENSION || node.kind === Kind.SCHEMA_DEFINITION) &&
      node.directives?.some(
        (directive) =>
          directive.name.value === "link" &&
          directive.arguments?.some(
            (argument) =>
              argument.name.value === "url" &&
              argument.value.kind === Kind.STRING &&
              argument.value.value.includes("specs.apollo.dev/federation/"),
          ),
      ),
  );
  if (federation) {
    const { buildSubgraphSchema } =
      require("@apollo/subgraph") as typeof import("@apollo/subgraph");
    return buildSubgraphSchema(typeDefs);
  }
  return buildASTSchema(typeDefs);
}
