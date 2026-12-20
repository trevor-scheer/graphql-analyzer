import { parseForESLint, fastParser } from "./parser";
import { processor, fastProcessor } from "./processor";
import { buildRules } from "./rules";
import { configs } from "./configs";
import { name, version } from "./meta";

export const parser = { meta: { name: `${name}/parser`, version }, parseForESLint };
export { parseForESLint, fastParser, processor, fastProcessor, configs };
export {
  requireGraphQLSchema,
  requireGraphQLOperations,
} from "@graphql-analyzer/custom-rules/helpers";
export type * from "./types";
export const processors = { graphql: processor };
export const rules = buildRules();

const plugin = {
  parser,
  fastParser,
  processor,
  fastProcessor,
  processors,
  rules,
  configs,
};

export default plugin;
