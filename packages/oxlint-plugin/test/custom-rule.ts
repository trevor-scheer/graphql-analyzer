import { requireGraphQLSchema } from "@graphql-analyzer/custom-rules";
import { defineGraphQLRule } from "@graphql-analyzer/oxlint-plugin/custom-rules";

export const forbidField = defineGraphQLRule<[string]>({
  meta: { type: "problem", schema: [{ type: "string" }] },
  create(context) {
    const schema = requireGraphQLSchema("local/forbid-field", context);
    return {
      Field(node) {
        if (
          node.typeInfo().parentType === schema.getQueryType() &&
          node.name.value === context.options[0]
        ) {
          context.report({ node: node.name, message: "Forbidden query field" });
        }
      },
      "OperationDefinition:exit"(node) {
        void node.rawNode().selectionSet;
      },
    };
  },
});
