# Analysis Crate

Guidance for working with the validation and diagnostics engine.

---

## Validation Requirements

For each operation, follow these steps.

1. Include direct fragment dependencies
2. Recurse through fragment dependencies
3. Handle circular references
4. Validate against schema for all fragments in the chain

Operations can reference fragments defined in other files in the same project.

---

## Adding Validation

Follow the diagnostic patterns in `src/document_validation.rs` for operations and
fragments. Check the relevant GraphQL specification rule and add regression tests
for valid and invalid documents.
