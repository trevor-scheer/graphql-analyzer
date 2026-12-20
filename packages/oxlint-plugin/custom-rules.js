import { GraphQLError, parse, Source, visit } from "graphql";
import {
  convertDocument,
  getSiblings,
  schemaFromDocuments,
  visitorKeys,
} from "@graphql-analyzer/custom-rules";
import { getProject } from "./project.js";

const projects = new WeakMap();
const files = new WeakMap();

function parseBlock(text, filename) {
  try {
    return parse(new Source(text, filename));
  } catch (error) {
    // The native validation rule owns syntax reports. Visit other blocks as usual.
    if (error instanceof GraphQLError) return null;
    throw error;
  }
}

function servicesFor(project, id) {
  if (!projects.has(project)) projects.set(project, new Map());
  const services = projects.get(project);
  if (!services.has(id)) {
    let sources, schema, siblings;
    const snapshot = () => (sources ??= project.projectSources(id));
    services.set(id, {
      get schema() {
        return (schema ??= schemaFromDocuments(
          snapshot()
            .filter((s) => s.schema)
            .map((s) => parse(new Source(s.source, s.path))),
        ));
      },
      get siblingOperations() {
        return (siblings ??= getSiblings(
          snapshot().flatMap((s) => {
            if (s.schema) return [];
            const document = parseBlock(s.source, s.path);
            return document ? [{ location: s.path, document }] : [];
          }),
        ));
      },
    });
  }
  return services.get(id);
}

function documentsFor({ cwd, filename, sourceCode }) {
  if (files.has(sourceCode)) return files.get(sourceCode);
  const project = getProject(cwd);
  const file = project.extractFile(filename, sourceCode.text);
  const documents = [];
  if (file) {
    const services = servicesFor(project, file.project);
    for (const { source, offset } of file.blocks) {
      const document = parseBlock(source, filename);
      if (!document) continue;
      const { root } = convertDocument(document, () => services.schema);
      documents.push({ root, offset, source, services });
    }
  }
  files.set(sourceCode, documents);
  return documents;
}

function runRule(rule, context, { root, offset, source, services }) {
  const listeners = rule.create({
    filename: context.filename,
    options: context.options,
    sourceCode: { text: source, parserServices: services },
    report({ node, message, messageId, data }) {
      const [start, end] = node.range;
      const loc = {
        start: context.sourceCode.getLocFromIndex(offset + start),
        end: context.sourceCode.getLocFromIndex(offset + end),
      };
      context.report(messageId ? { loc, messageId, data } : { loc, message, data });
    },
  });
  for (const selector of Object.keys(listeners)) {
    const kind = selector.replace(/:exit$/, "");
    if (!Object.hasOwn(visitorKeys, kind) || kind === "Program") {
      throw new Error(
        `Unsupported GraphQL visitor "${selector}". Use a GraphQL node kind or Kind:exit.`,
      );
    }
  }
  const parents = [{ type: "Program", body: [root] }];
  visit(
    root,
    {
      enter(node) {
        node.parent = parents.at(-1);
        parents.push(node);
        listeners[node.type]?.(node);
      },
      leave(node) {
        listeners[`${node.type}:exit`]?.(node);
        parents.pop();
      },
    },
    visitorKeys,
  );
}

export function defineGraphQLRule(rule) {
  return {
    meta: rule.meta,
    create(context) {
      if (!/\.(?:[cm]?js|jsx|tsx?)$/i.test(context.filename)) return {};
      return {
        Program() {
          for (const document of documentsFor(context)) runRule(rule, context, document);
        },
      };
    },
  };
}
