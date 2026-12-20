import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

// One field on Query per entity keeps the graph shallow as the schema grows.
export function writeSchema(directory, size) {
  const fields = [];
  const types = [];
  for (let i = 0; i < size; i++) {
    fields.push(`  """Look up record ${i}."""
  record${i}(id: ID!): Record${i}`);
    types.push(`"""A record of kind ${i}."""
type Record${i} {
  id: ID!
  name: String!
  oldName: String @deprecated(reason: "Use name")
  active: Boolean!
  tags: [String!]!
  related(limit: Int): [Record${Math.floor(i / 2)}!]!
}`);
  }

  const schema = `"""Record lookups."""
type Query {
  """Legacy lookup."""
  legacy: String @deprecated
${fields.join("\n")}
}

${types.join("\n\n")}
`;
  writeFileSync(join(directory, "schema.graphql"), schema);
  writeFileSync(join(directory, ".graphqlrc.yaml"), "schema: schema.graphql\n");
  return Buffer.byteLength(schema);
}

export function writeOperations(directory, size, count, embedded) {
  const ext = embedded ? "js" : "graphql";
  writeFileSync(
    join(directory, ".graphqlrc.yaml"),
    `schema: schema.graphql\ndocuments: 'operations/*.${ext}'\n`,
  );
  mkdirSync(join(directory, "operations"));
  for (let i = 0; i < count; i++) {
    const record = Math.floor((i * size) / count);
    const query = `query Lookup${i}($id: ID!) {
  record${record}(id: $id) {
    id
    name
    oldName
    related(limit: 5) { id name tags }
  }
}
`;
    const source = embedded ? "export const query = gql`\n" + query + "`;\n" : query;
    writeFileSync(join(directory, "operations", `lookup${i}.${ext}`), source);
  }
}
