import core from "@graphql-analyzer/core";

const projects = new Map();

export function getProject(cwd) {
  if (!projects.has(cwd)) projects.set(cwd, new core.GraphqlProject(cwd));
  return projects.get(cwd);
}
