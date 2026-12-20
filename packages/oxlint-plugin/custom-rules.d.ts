import type { ASTKindToNode } from "graphql";
import type { GraphQLESTreeNode, ParserServices } from "@graphql-analyzer/custom-rules";
import type { RuleTester } from "oxlint/plugins-dev";

type OxlintRule = Parameters<RuleTester["run"]>[1];
type Listener<K extends keyof ASTKindToNode> = (
  node: GraphQLESTreeNode<ASTKindToNode[K], true>,
) => void;
type Visitors = {
  [K in keyof ASTKindToNode as K | `${K}:exit`]?: Listener<K>;
};
type Report = {
  node: { range: [number, number] };
  data?: Record<string, unknown>;
} & ({ message: string } | { messageId: string });

export interface GraphQLRuleContext<Options> {
  filename: string;
  options: Options;
  sourceCode: { text: string; parserServices: ParserServices };
  report(descriptor: Report): void;
}

export function defineGraphQLRule<Options extends unknown[] = []>(rule: {
  meta?: OxlintRule["meta"];
  create(context: GraphQLRuleContext<Options>): Visitors;
}): OxlintRule;
