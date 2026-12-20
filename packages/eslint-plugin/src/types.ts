import type { AST, Linter, Rule, SourceCode } from "eslint";
import type { ASTKindToNode } from "graphql";
import type { IGraphQLConfig } from "graphql-config";
import type { GraphQLESTreeNode, ParserServices } from "@graphql-analyzer/custom-rules";

export type {
  GraphQLESTreeNode,
  TypeInformation,
  FragmentSource,
  OperationSource,
  SiblingOperations,
  Schema,
  ParserServices,
} from "@graphql-analyzer/custom-rules";

export type ParserOptions = Linter.ParserOptions & {
  filePath?: string;
  graphQLConfig?: IGraphQLConfig;
  schemaSdl?: string;
};
export type GraphQLESLintParseResult = Linter.ESLintParseResult & { services: ParserServices };
export type ReportDescriptor = (
  | { loc: AST.SourceLocation | { line: number; column: number } }
  | { node: { loc: AST.SourceLocation } }
) &
  Rule.ReportDescriptorMessage &
  Rule.ReportDescriptorOptions;
export type GraphQLESLintRuleContext<Options = any[]> = Omit<
  Rule.RuleContext,
  "options" | "parserServices" | "report" | "sourceCode"
> & {
  options: Options;
  sourceCode: SourceCode & { parserServices: ParserServices };
  report(descriptor: ReportDescriptor): void;
};
export type GraphQLESLintRuleListener<W extends boolean = false> = Record<string, any> & {
  [K in keyof ASTKindToNode]?: (node: GraphQLESTreeNode<ASTKindToNode[K], W>) => void;
};
export type RuleDocsInfo<Options> = Omit<NonNullable<Rule.RuleMetaData["docs"]>, "category"> & {
  category: "Operations" | "Schema" | ("Operations" | "Schema")[];
  requiresSchema?: true;
  requiresSiblings?: true;
  examples?: { title: string; code: string; usage?: Options }[];
  configOptions?: Options | { schema?: Options; operations?: Options };
  graphQLJSRuleName?: string;
  isDisabledForAllConfig?: true;
  whenNotToUseIt?: string;
};
export type GraphQLESLintRule<Options = [], W extends boolean = false> = {
  meta: Omit<Rule.RuleMetaData, "docs"> & { docs?: RuleDocsInfo<Options> };
  create(context: GraphQLESLintRuleContext<Options>): GraphQLESLintRuleListener<W>;
};
