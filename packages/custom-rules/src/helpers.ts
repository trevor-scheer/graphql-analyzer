import type { ParserServices } from "./types";

type RuleContext = { sourceCode: { parserServices: ParserServices } };

function services(context: RuleContext): ParserServices {
  return context.sourceCode.parserServices;
}

export function requireGraphQLSchema(ruleId: string, context: RuleContext) {
  const schema = services(context)?.schema;
  if (!schema)
    throw new Error(
      `Rule \`${ruleId}\` requires graphql-config \`schema\` field to be set and loaded.`,
    );
  return schema;
}

export function requireGraphQLOperations(ruleId: string, context: RuleContext) {
  const siblings = services(context)?.siblingOperations;
  if (!siblings?.available)
    throw new Error(
      `Rule \`${ruleId}\` requires graphql-config \`documents\` field to be set and loaded.`,
    );
  return siblings;
}
