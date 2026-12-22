//! Integration tests for graphql-analysis.
//!
//! These tests verify validation, schema merging, and document validation.

use graphql_analysis::{
    analyze_field_usage, file_diagnostics, file_validation_diagnostics, find_unused_fields,
    find_unused_fragments, lint_integration, merged_schema::merged_schema_with_diagnostics,
    validate_document_file, validate_file, FieldCoverageReport, TypeCoverage,
};
use graphql_base_db::{DocumentKind, FileContent, FileId, FileMetadata, FileUri, Language};
use graphql_test_utils::{create_project_files, TestDatabase, TestDatabaseWithProject};
use std::sync::Arc;

// ============================================================================
// file_diagnostics tests (from lib.rs)
// ============================================================================

#[test]
fn test_file_diagnostics_empty() {
    let db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("file:///test.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let diagnostics = file_diagnostics(&db, content, metadata, None);

    assert!(
        diagnostics.is_empty(),
        "Valid schema should have no diagnostics, got: {diagnostics:?}"
    );
}

// ============================================================================
// validation tests (from validation.rs)
// ============================================================================

#[test]
fn test_validate_file_no_schema() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(&db, Arc::from("query { hello }"));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(&mut db, &[], &[]);

    let diagnostics = validate_file(&db, content, metadata, project_files);
    assert_eq!(
        diagnostics.len(),
        0,
        "Expected no diagnostics when schema is missing"
    );
}

#[test]
fn test_validate_file_with_valid_fragment() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type User { id: ID! name: String! }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from("fragment UserFields on User { id name }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("fragment.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert_eq!(
        diagnostics.len(),
        0,
        "Expected no diagnostics for valid fragment. Fragments don't need operations in the same file."
    );
}

#[test]
fn test_validate_file_with_invalid_fragment() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type User { id: ID! name: String! }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from("fragment UserFields on User { invalidField }"),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("fragment.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected diagnostics for fragment with invalid field"
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("invalidField") || d.message.contains("field")),
        "Expected error message about invalid field 'invalidField'"
    );
}

#[test]
fn test_validate_file_invalid_field() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from("query { world }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected diagnostics for invalid field selection"
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("world") || d.message.contains("field")),
        "Expected error message about invalid field 'world'"
    );
}

#[test]
fn test_validate_file_valid_query() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from("query { hello }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert_eq!(
        diagnostics.len(),
        0,
        "Expected no diagnostics for valid query"
    );
}

#[test]
fn test_cross_file_fragment_resolution() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { user: User } type User { id: ID! name: String! }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let frag_id = FileId::new(1);
    let frag_content = FileContent::new(&db, Arc::from("fragment UserFields on User { id name }"));
    let frag_metadata = FileMetadata::new(
        &db,
        frag_id,
        FileUri::new("fragments.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let query_id = FileId::new(2);
    let query_content = FileContent::new(&db, Arc::from("query { user { ...UserFields } }"));
    let query_metadata = FileMetadata::new(
        &db,
        query_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (frag_id, frag_content, frag_metadata),
            (query_id, query_content, query_metadata),
        ],
    );

    let diagnostics = validate_file(&db, query_content, query_metadata, project_files);
    assert_eq!(
        diagnostics.len(),
        0,
        "Expected no diagnostics when fragment is defined in another file. Got: {diagnostics:?}"
    );
}

// ============================================================================
// schema_validation tests
// ============================================================================

#[test]
fn test_valid_schema() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let schema_content = r"
        type Query { search: [SearchResult!]! }
        interface Node { id: ID! }
        type User implements Node { id: ID! name: String! }
        type Post { id: ID! author: User! }
        union SearchResult = User | Post
        input CreateUserInput { name: String! }
    ";
    let content = FileContent::new(&db, Arc::from(schema_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let project_files = create_project_files(&mut db, &[(file_id, content, metadata)], &[]);
    let diagnostics = file_validation_diagnostics(&db, content, metadata, Some(project_files));

    assert_eq!(
        diagnostics.len(),
        0,
        "Expected no validation errors. Got: {diagnostics:?}"
    );
}

#[test]
fn test_duplicate_type_name() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let schema_content = r"
        type User { id: ID! }
        type User { name: String! }
    ";
    let content = FileContent::new(&db, Arc::from(schema_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let project_files = create_project_files(&mut db, &[(file_id, content, metadata)], &[]);
    let diagnostics = file_validation_diagnostics(&db, content, metadata, Some(project_files));

    assert!(!diagnostics.is_empty(), "Expected validation errors");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("User") || d.message.contains("duplicate")),
        "Expected error about duplicate type name. Got: {diagnostics:?}"
    );
}

#[test]
fn test_invalid_syntax() {
    let db = TestDatabase::default();
    let file_id = FileId::new(0);

    let schema_content = "type User { invalid syntax here";
    let content = FileContent::new(&db, Arc::from(schema_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let diagnostics = file_validation_diagnostics(&db, content, metadata, None);

    assert!(!diagnostics.is_empty(), "Expected parse/validation errors");
}

#[test]
fn test_duplicate_field_in_extension() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let schema_content = r"
        type Query { user: User }
        type User { id: ID!, email: String! }
        extend type User { email: String! }
    ";
    let content = FileContent::new(&db, Arc::from(schema_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let project_files = create_project_files(&mut db, &[(file_id, content, metadata)], &[]);
    let diagnostics = file_validation_diagnostics(&db, content, metadata, Some(project_files));

    assert!(
        !diagnostics.is_empty(),
        "Expected error for duplicate field in extension"
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("email") || d.message.contains("duplicate")),
        "Expected error about duplicate field. Got: {diagnostics:?}"
    );
}

// ============================================================================
// document_validation tests (from document_validation.rs)
// ============================================================================

#[test]
fn test_unknown_variable_type() {
    let mut db = TestDatabaseWithProject::default();
    let file_id = FileId::new(0);

    let doc_content = "query GetUser($input: UserInput!) { user }";
    let content = FileContent::new(&db, Arc::from(doc_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(&mut db, &[], &[(file_id, content, metadata)]);
    db.set_project_files(Some(project_files));

    let diagnostics = validate_document_file(&db, content, metadata, project_files);

    let unknown_type_error = diagnostics
        .iter()
        .find(|d| d.message.contains("Unknown variable type: UserInput"));
    assert!(
        unknown_type_error.is_some(),
        "Expected error about unknown variable type"
    );
}

#[test]
fn test_fragment_unknown_type_condition() {
    let mut db = TestDatabaseWithProject::default();
    let file_id = FileId::new(0);

    let doc_content = "fragment UserFields on User { id }";
    let content = FileContent::new(&db, Arc::from(doc_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("fragment.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(&mut db, &[], &[(file_id, content, metadata)]);
    db.set_project_files(Some(project_files));

    let diagnostics = validate_document_file(&db, content, metadata, project_files);

    let unknown_type_error = diagnostics
        .iter()
        .find(|d| d.message.contains("has unknown type condition 'User'"));
    assert!(
        unknown_type_error.is_some(),
        "Expected error about unknown type condition"
    );
}

#[test]
fn test_missing_root_type() {
    let mut db = TestDatabaseWithProject::default();
    let file_id = FileId::new(0);

    let doc_content = "query { hello }";
    let content = FileContent::new(&db, Arc::from(doc_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(&mut db, &[], &[(file_id, content, metadata)]);
    db.set_project_files(Some(project_files));

    let diagnostics = validate_document_file(&db, content, metadata, project_files);

    let missing_root_error = diagnostics
        .iter()
        .find(|d| d.message.contains("does not define a 'Query' type"));
    assert!(
        missing_root_error.is_some(),
        "Expected error about missing Query root type"
    );
}

#[test]
fn test_valid_document() {
    let mut db = TestDatabaseWithProject::default();

    let schema_file_id = FileId::new(0);
    let schema_content = r"
        type Query { user(id: ID!): User }
        type User { id: ID! name: String! }
        input UserFilter { name: String }
    ";
    let schema_fc = FileContent::new(&db, Arc::from(schema_content));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_file_id = FileId::new(1);
    let doc_content = r"
        query GetUser($id: ID!, $filter: UserFilter) {
            user(id: $id) { id name }
        }
        fragment UserFields on User { id name }
    ";
    let doc_fc = FileContent::new(&db, Arc::from(doc_content));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_file_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_file_id, schema_fc, schema_metadata)],
        &[(doc_file_id, doc_fc, doc_metadata)],
    );
    db.set_project_files(Some(project_files));

    let diagnostics = validate_document_file(&db, doc_fc, doc_metadata, project_files);

    assert_eq!(diagnostics.len(), 0, "Expected no validation errors");
}

// ============================================================================
// merged_schema tests (from merged_schema.rs)
// ============================================================================

#[test]
fn test_merged_schema_single_file() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );
    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);
    let schema = merged_schema_with_diagnostics(&db, project_files).schema;
    assert!(
        schema.is_some(),
        "Expected schema to be merged successfully"
    );

    let schema = schema.unwrap();
    assert!(
        schema.types.contains_key("Query"),
        "Expected Query type to exist in merged schema"
    );
}

#[test]
fn test_merged_schema_multiple_files() {
    let mut db = TestDatabase::default();

    let file1_id = FileId::new(0);
    let content1 = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let metadata1 = FileMetadata::new(
        &db,
        file1_id,
        FileUri::new("schema1.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let file2_id = FileId::new(1);
    let content2 = FileContent::new(&db, Arc::from("type User { id: ID! name: String! }"));
    let metadata2 = FileMetadata::new(
        &db,
        file2_id,
        FileUri::new("schema2.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [
        (file1_id, content1, metadata1),
        (file2_id, content2, metadata2),
    ];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let schema = merged_schema_with_diagnostics(&db, project_files).schema;
    assert!(
        schema.is_some(),
        "Expected schema to be merged successfully"
    );

    let schema = schema.unwrap();
    assert!(
        schema.types.contains_key("Query"),
        "Expected Query type to exist in merged schema"
    );
    assert!(
        schema.types.contains_key("User"),
        "Expected User type to exist in merged schema"
    );
}

#[test]
fn test_merged_schema_with_extensions() {
    let mut db = TestDatabase::default();

    let file1_id = FileId::new(0);
    let content1 = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let metadata1 = FileMetadata::new(
        &db,
        file1_id,
        FileUri::new("schema1.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let file2_id = FileId::new(1);
    let content2 = FileContent::new(&db, Arc::from("extend type Query { world: String }"));
    let metadata2 = FileMetadata::new(
        &db,
        file2_id,
        FileUri::new("schema2.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [
        (file1_id, content1, metadata1),
        (file2_id, content2, metadata2),
    ];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let schema = merged_schema_with_diagnostics(&db, project_files).schema;
    assert!(
        schema.is_some(),
        "Expected schema to be merged successfully"
    );

    let schema = schema.unwrap();
    let query_type = schema.types.get("Query");
    assert!(query_type.is_some(), "Expected Query type to exist");

    if let Some(apollo_compiler::schema::ExtendedType::Object(obj)) = query_type {
        let field_names: Vec<&str> = obj
            .fields
            .keys()
            .map(apollo_compiler::Name::as_str)
            .collect();
        assert!(
            field_names.contains(&"hello"),
            "Expected hello field in Query type"
        );
        assert!(
            field_names.contains(&"world"),
            "Expected world field in Query type (from extension)"
        );
    } else {
        panic!("Expected Query to be an object type");
    }
}

#[test]
fn test_merged_schema_no_files() {
    let mut db = TestDatabase::default();

    let project_files = create_project_files(&mut db, &[], &[]);

    let schema = merged_schema_with_diagnostics(&db, project_files).schema;
    assert!(schema.is_none(), "Expected None when no schema files exist");
}

#[test]
fn test_merged_schema_invalid_syntax() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(&db, Arc::from("type Query { invalid syntax here"));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);
    assert!(
        result.schema.is_some(),
        "Expected partial schema even when schema has parse errors"
    );
    assert!(!result.diagnostics_by_file["schema.graphql"].is_empty());
}

#[test]
fn merged_schema_locations_follow_whitespace_edits() {
    use salsa::Setter;

    let mut db = TestDatabase::default();
    let id = FileId::new(0);
    let source = "type Query { field: Missing }";
    let content = FileContent::new(&db, Arc::from(source));
    let metadata = FileMetadata::new(
        &db,
        id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );
    let files = create_project_files(&mut db, &[(id, content, metadata)], &[]);
    let error_line = |db: &TestDatabase| {
        merged_schema_with_diagnostics(db, files).diagnostics_by_file["schema.graphql"][0]
            .range
            .start
            .line
    };
    assert_eq!(error_line(&db), 0);
    content
        .set_text(&mut db)
        .to(Arc::from(format!("\n{source}")));
    assert_eq!(error_line(&db), 1);
}

#[test]
fn test_merged_schema_validation_error() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(
        &db,
        Arc::from("type Query { hello: String }\ntype Query { world: String }"),
    );
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);
    assert!(
        result.schema.is_some(),
        "Expected partial schema even when schema has validation errors"
    );
}

#[test]
fn test_interface_implementation_missing_field() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(
        &db,
        Arc::from(
            r"
            interface Node { id: ID! name: String! }
            type User implements Node { id: ID! }
            type Query { user: User }
        ",
        ),
    );
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);

    assert!(
        result.schema.is_some(),
        "Expected schema to be present (with errors) for document validation"
    );
    assert!(
        !result.diagnostics_by_file.is_empty(),
        "Expected diagnostics for missing interface field"
    );
    let all_diagnostics: Vec<_> = result.diagnostics_by_file.values().flatten().collect();
    assert!(
        all_diagnostics
            .iter()
            .any(|d| d.message.to_lowercase().contains("name")
                || d.message.to_lowercase().contains("interface")),
        "Expected error about missing 'name' field. Got: {all_diagnostics:?}"
    );
}

#[test]
fn test_valid_interface_implementation() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(
        &db,
        Arc::from(
            r"
            interface Node { id: ID! }
            type User implements Node { id: ID! name: String! }
            type Query { user: User }
        ",
        ),
    );
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);

    assert!(
        result.schema.is_some(),
        "Expected valid schema for correct interface implementation"
    );
    assert!(
        result.diagnostics_by_file.is_empty(),
        "Expected no diagnostics. Got: {:?}",
        result.diagnostics_by_file
    );
}

#[test]
fn test_schema_diagnostics_attributed_to_correct_file() {
    let mut db = TestDatabase::default();

    let file_id1 = FileId::new(0);
    let content1 = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query { user: User }
            interface Node { id: ID! name: String! }
        ",
        ),
    );
    let metadata1 = FileMetadata::new(
        &db,
        file_id1,
        FileUri::new("types.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let file_id2 = FileId::new(1);
    let content2 = FileContent::new(
        &db,
        Arc::from(
            r"
            type User implements Node { id: ID! }
        ",
        ),
    );
    let metadata2 = FileMetadata::new(
        &db,
        file_id2,
        FileUri::new("user.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [
        (file_id1, content1, metadata1),
        (file_id2, content2, metadata2),
    ];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);

    assert!(
        result.schema.is_some(),
        "Expected schema to be present for document validation"
    );
    assert!(
        !result.diagnostics_by_file.is_empty(),
        "Expected diagnostics for missing interface field"
    );

    assert!(
        !result.diagnostics_by_file.contains_key("types.graphql"),
        "types.graphql should have no diagnostics. Got: {:?}",
        result.diagnostics_by_file
    );
    assert!(
        result.diagnostics_by_file.contains_key("user.graphql"),
        "user.graphql should have the missing field error. Got: {:?}",
        result.diagnostics_by_file
    );

    let diags_for_types = file_diagnostics(&db, content1, metadata1, Some(project_files));
    let diags_for_user = file_diagnostics(&db, content2, metadata2, Some(project_files));

    assert!(
        diags_for_types.is_empty(),
        "file_diagnostics for types.graphql should be empty. Got: {diags_for_types:?}"
    );
    assert!(
        !diags_for_user.is_empty(),
        "file_diagnostics for user.graphql should have errors. Got: {diags_for_user:?}"
    );
}

#[test]
fn test_schema_build_error_attributed_to_correct_file() {
    let mut db = TestDatabase::default();

    let file_id1 = FileId::new(0);
    let content1 = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let metadata1 = FileMetadata::new(
        &db,
        file_id1,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let file_id2 = FileId::new(1);
    let content2 = FileContent::new(&db, Arc::from("type Query { world: String }"));
    let metadata2 = FileMetadata::new(
        &db,
        file_id2,
        FileUri::new("duplicate.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let schema_files = [
        (file_id1, content1, metadata1),
        (file_id2, content2, metadata2),
    ];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);

    assert!(
        result.schema.is_some(),
        "Expected partial schema even with duplicate type errors"
    );
    assert!(
        !result.diagnostics_by_file.is_empty(),
        "Expected diagnostics for duplicate type"
    );

    let all_files_with_errors: Vec<_> = result.diagnostics_by_file.keys().collect();
    assert!(
        all_files_with_errors
            .iter()
            .all(|f| f.contains("query.graphql") || f.contains("duplicate.graphql")),
        "Diagnostics should only be for files involved in the error. Got: {all_files_with_errors:?}"
    );
}

// ============================================================================
// project_lints tests (from project_lints.rs) - public API only
// ============================================================================

#[test]
fn test_analyze_field_usage_basic() {
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query {
                user: User
            }

            type User {
                id: ID!
                name: String!
                email: String!
            }
            ",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUser {
                user {
                    id
                    name
                }
            }
            ",
        ),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    db.set_project_files(Some(project_files));

    let coverage = analyze_field_usage(&db, project_files);

    assert_eq!(coverage.total_fields, 4); // Query.user, User.id, User.name, User.email
    assert_eq!(coverage.used_fields, 3); // Query.user, User.id, User.name

    let user_id = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("id")));
    assert!(user_id.is_some());
    assert_eq!(user_id.unwrap().usage_count, 1);
    assert!(user_id.unwrap().operations.contains(&Arc::from("GetUser")));

    let user_email = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("email")));
    assert!(user_email.is_some());
    assert_eq!(user_email.unwrap().usage_count, 0);
}

#[test]
fn test_analyze_field_usage_multiple_operations() {
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query {
                user: User
            }

            type User {
                id: ID!
                name: String!
            }
            ",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUser {
                user {
                    id
                    name
                }
            }

            query GetUserName {
                user {
                    name
                }
            }
            ",
        ),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    db.set_project_files(Some(project_files));

    let coverage = analyze_field_usage(&db, project_files);

    let user_name = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("name")));
    assert!(user_name.is_some());
    assert_eq!(user_name.unwrap().usage_count, 2);
    assert_eq!(user_name.unwrap().operations.len(), 2);

    let user_id = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("id")));
    assert!(user_id.is_some());
    assert_eq!(user_id.unwrap().usage_count, 1);
}

#[test]
fn test_analyze_field_usage_with_fragments() {
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query {
                user: User
            }

            type User {
                id: ID!
                name: String!
                email: String!
            }
            ",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUser {
                user {
                    ...UserFields
                }
            }

            fragment UserFields on User {
                id
                email
            }
            ",
        ),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    db.set_project_files(Some(project_files));

    let coverage = analyze_field_usage(&db, project_files);

    let user_email = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("email")));
    assert!(user_email.is_some());
    assert_eq!(user_email.unwrap().usage_count, 1);

    let user_name = coverage
        .field_usages
        .get(&(Arc::from("User"), Arc::from("name")));
    assert!(user_name.is_some());
    assert_eq!(user_name.unwrap().usage_count, 0);
}

#[test]
fn test_field_coverage_report_percentage() {
    let report = FieldCoverageReport {
        total_fields: 10,
        used_fields: 7,
        ..FieldCoverageReport::default()
    };

    assert!((report.coverage_percentage() - 70.0).abs() < 0.01);
}

#[test]
fn test_type_coverage_percentage() {
    let coverage = TypeCoverage {
        total_fields: 5,
        used_fields: 4,
    };

    assert!((coverage.coverage_percentage() - 80.0).abs() < 0.01);
}

// ============================================================================
// TypeScript schema file tests
// ============================================================================

/// Test that diagnostics from TypeScript schema files have correct line offsets.
///
/// When GraphQL is embedded in TypeScript template literals, diagnostics should
/// report positions relative to the original file, not the extracted GraphQL content.
#[test]
fn test_typescript_schema_diagnostics_have_correct_line_offset() {
    let mut db = TestDatabase::default();

    // TypeScript file with GraphQL starting on line 3 (0-indexed: line 2)
    // The GraphQL content itself starts on line 4 (0-indexed: line 3)
    let ts_content = r#"import { gql } from "graphql-tag";

export const schema = gql`
  type Query {
    user: User
  }

  type User implements Node {
    id: ID!
  }
`;
"#;

    let file_id = FileId::new(0);
    let content = FileContent::new(&db, Arc::from(ts_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("file:///schema.ts"),
        Language::TypeScript,
        DocumentKind::Schema,
    );

    let schema_files = [(file_id, content, metadata)];
    let project_files = create_project_files(&mut db, &schema_files, &[]);

    let result = merged_schema_with_diagnostics(&db, project_files);

    // Should have diagnostics for "User implements Node" - Node is not defined
    assert!(
        !result.diagnostics_by_file.is_empty(),
        "Expected diagnostics for missing Node interface"
    );

    // Get diagnostics for this file
    let file_diagnostics = result
        .diagnostics_by_file
        .get("file:///schema.ts")
        .expect("Expected diagnostics for schema.ts");

    assert!(
        !file_diagnostics.is_empty(),
        "Expected at least one diagnostic"
    );

    // The error should be on line 7 (0-indexed) where "type User implements Node" is
    // In the original TS file:
    // Line 0: import { gql } from "graphql-tag";
    // Line 1: (empty)
    // Line 2: export const schema = gql`
    // Line 3:   type Query {
    // Line 4:     user: User
    // Line 5:   }
    // Line 6:   (empty)
    // Line 7:   type User implements Node {
    // Line 8:     id: ID!
    // Line 9:   }
    // Line 10: `;

    let diag = &file_diagnostics[0];
    // The diagnostic should point to line 7 (0-indexed) in the original TS file,
    // NOT line 4 (which would be the position in the extracted GraphQL content)
    assert!(
        diag.range.start.line >= 7,
        "Diagnostic line should be >= 7 (in original TS file), got line {}. \
         If this is ~4-5, the line offset from extraction is not being applied. \
         Diagnostic: {:?}",
        diag.range.start.line,
        diag
    );
}

/// Test that TypeScript files with multiple gql blocks where fragments are
/// shared between blocks don't produce false "fragment defined multiple times" errors.
///
/// This is a regression test for a bug where:
/// 1. Block A defines fragments F1, F2, F3
/// 2. Block B defines fragment F4 which spreads ...F1, ...F2, ...F3
/// 3. When validating Block B, we add F1's AST, F2's AST, F3's AST to the builder
/// 4. But F1, F2, F3 are all in the SAME AST (Block A), so we'd add it 3 times
/// 5. Apollo-compiler then reports "fragment defined multiple times"
#[test]
fn test_typescript_multi_block_no_duplicate_fragment_errors() {
    let mut db = TestDatabase::default();

    // Schema with types needed for the fragments
    let schema_content = r"
        type Query { repository(owner: String!, name: String!): Repository }
        type Repository {
            id: ID!
            name: String!
            stargazerCount: Int!
            forkCount: Int!
        }
    ";
    let schema_id = FileId::new(0);
    let schema_fc = FileContent::new(&db, Arc::from(schema_content));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // TypeScript file with multiple gql blocks
    // Block 1: Defines RepoBasic, RepoStats fragments
    // Block 2: Defines RepoFull fragment that spreads ...RepoBasic, ...RepoStats
    // Block 3: Query that uses ...RepoFull
    let ts_content = r#"import { gql } from "@apollo/client";

export const REPO_FRAGMENTS = gql`
  fragment RepoBasic on Repository {
    id
    name
  }

  fragment RepoStats on Repository {
    stargazerCount
    forkCount
  }
`;

export const REPO_FULL = gql`
  fragment RepoFull on Repository {
    ...RepoBasic
    ...RepoStats
  }
`;

export const GET_REPO = gql`
  query GetRepo($owner: String!, $name: String!) {
    repository(owner: $owner, name: $name) {
      ...RepoFull
    }
  }
`;
"#;

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from(ts_content));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///components/Repo.tsx"),
        Language::TypeScript,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_fc, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);

    // Filter for "defined multiple times" errors
    let duplicate_errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.message.contains("defined multiple times"))
        .collect();

    assert!(
        duplicate_errors.is_empty(),
        "Should not have 'fragment defined multiple times' errors when fragments are \
         defined once but referenced from multiple blocks in the same file. \
         Got {} duplicate errors: {:?}",
        duplicate_errors.len(),
        duplicate_errors
    );
}

/// Regression test: CLI validates document files correctly.
///
/// This tests that `file_validation_diagnostics` (used by CLI's validate command)
/// correctly reports validation errors from document files. Previously, there was
/// a bug where document files were registered with raw paths but looked up with
/// file:// URIs, causing all document validation to silently fail.
///
/// Uses a nullable variable for a non-nullable argument as an example validation error.
#[test]
fn test_cli_validates_document_files() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { user(id: ID!): User }\ntype User { id: ID! name: String! }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    // TypeScript file with embedded GraphQL containing a validation error
    // (nullable variable $id: ID used where non-nullable ID! is required)
    let ts_content = r#"import { gql } from "@apollo/client";

export const GET_USER = gql`
  query GetUser($id: ID) {
    user(id: $id) {
      id
      name
    }
  }
`;
"#;
    let doc_content = FileContent::new(&db, Arc::from(ts_content));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///components/UserPanel.tsx"),
        Language::TypeScript,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    // file_validation_diagnostics is what CLI's validate command uses
    let diagnostics =
        file_validation_diagnostics(&db, doc_content, doc_metadata, Some(project_files));

    assert!(
        !diagnostics.is_empty(),
        "CLI validate should report validation errors from document files. Got none."
    );
}

#[test]
fn test_relay_arguments_directive_errors_suppressed() {
    // Relay's @arguments and @argumentDefinitions accept dynamic arguments
    // that mirror the target fragment's definitions. These can't be statically
    // declared, so we suppress "argument X is not supported by @arguments" errors.
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { viewer: Viewer }\ntype Viewer { user: User }\ntype User { id: ID! name: String }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("file:///schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // Add Relay's @arguments directive with no arguments (dynamic)
    let builtins_id = FileId::new(1);
    let builtins_content = FileContent::new(
        &db,
        Arc::from("directive @arguments on FRAGMENT_SPREAD\ndirective @argumentDefinitions on FRAGMENT_DEFINITION"),
    );
    let builtins_metadata = FileMetadata::new(
        &db,
        builtins_id,
        FileUri::new("file:///builtins.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // Fragment definition (needed for the spread)
    let frag_id = FileId::new(2);
    let frag_content = FileContent::new(
        &db,
        Arc::from("fragment UserFields on User @argumentDefinitions(showName: {type: \"Boolean\", defaultValue: true}) { id }"),
    );
    let frag_metadata = FileMetadata::new(
        &db,
        frag_id,
        FileUri::new("file:///fragment.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    // Query using @arguments with dynamic args
    let doc_id = FileId::new(3);
    let doc_content = FileContent::new(
        &db,
        Arc::from("query Test { viewer { user { ...UserFields @arguments(showName: false) } } }"),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[
            (schema_id, schema_content, schema_metadata),
            (builtins_id, builtins_content, builtins_metadata),
        ],
        &[
            (frag_id, frag_content, frag_metadata),
            (doc_id, doc_content, doc_metadata),
        ],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);

    // Should NOT contain "is not supported by @arguments" errors
    let arg_errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.message.contains("is not supported by `@arguments`"))
        .collect();

    assert!(
        arg_errors.is_empty(),
        "Relay @arguments dynamic args should be suppressed, but got: {:?}",
        arg_errors.iter().map(|d| &d.message).collect::<Vec<_>>()
    );

    // Also verify @argumentDefinitions suppression on the fragment file
    let frag_diagnostics = validate_file(&db, frag_content, frag_metadata, project_files);

    let arg_def_errors: Vec<_> = frag_diagnostics
        .iter()
        .filter(|d| {
            d.message
                .contains("is not supported by `@argumentDefinitions`")
        })
        .collect();

    assert!(
        arg_def_errors.is_empty(),
        "Relay @argumentDefinitions dynamic args should be suppressed, but got: {:?}",
        arg_def_errors
            .iter()
            .map(|d| &d.message)
            .collect::<Vec<_>>()
    );
}

#[test]
fn test_non_relay_unknown_directive_args_still_reported() {
    // Without Relay builtins, unknown directive args should still be reported
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { user: User }\ntype User { id: ID! name: String }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("file:///schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from("query Test { user { name @skip(badArg: true) } }"),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);

    let arg_errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.message.contains("is not supported by `@skip`"))
        .collect();

    assert!(
        !arg_errors.is_empty(),
        "Unknown args on non-Relay directives should still be reported"
    );
}

// ============================================================================
// Semantic query validation tests
// ============================================================================

/// Test that field selection validation produces errors for non-existent fields
/// when using a TypeScript file with embedded GraphQL.
///
/// This is a regression test for the issue where semantic query validation
/// errors (like referencing a renamed/removed field) don't show up at all.
#[test]
fn test_ts_embedded_graphql_invalid_field_produces_errors() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    // Schema with `group` (singular) field on IdpFetchConfig
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            "type Query { idpFetchConfig: IdpFetchConfig }\n\
             type IdpFetchConfig { id: ID! group: [IdpGroup!]! scopingEnabled: Boolean! }\n\
             type IdpGroup { id: ID! name: String! }",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("file:///schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    // TypeScript file with embedded GraphQL that references "groups" (old name, now "group")
    let ts_content = r#"import { gql } from "@apollo/client";

export const QUERY = gql`
  query GetIdpFetchConfig {
    idpFetchConfig {
      id
      groups {
        id
        name
      }
      scopingEnabled
    }
  }
`;
"#;
    let doc_content = FileContent::new(&db, Arc::from(ts_content));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///components/idp-scoping-row.tsx"),
        Language::TypeScript,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    // Test via validate_file (what file_validation_diagnostics_impl calls)
    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected validation errors for query referencing non-existent field 'groups' \
         (renamed to 'group' in schema). Got no diagnostics."
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("groups") || d.message.contains("field")),
        "Expected error about invalid field 'groups', got: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

/// Test that field selection validation works for pure GraphQL files too.
/// This is the base case to verify `validate_file` catches renamed fields.
#[test]
fn test_graphql_invalid_field_after_rename_produces_errors() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            "type Query { idpFetchConfig: IdpFetchConfig }\n\
             type IdpFetchConfig { id: ID! group: [IdpGroup!]! scopingEnabled: Boolean! }\n\
             type IdpGroup { id: ID! name: String! }",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("file:///schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from(
            "query GetIdpFetchConfig { idpFetchConfig { id groups { id name } scopingEnabled } }",
        ),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected validation errors for query referencing non-existent field 'groups'. Got none."
    );
}

/// Test that `file_diagnostics` (the full LSP diagnostic path) also reports
/// semantic query validation errors for TS files.
#[test]
fn test_file_diagnostics_reports_semantic_errors_for_ts() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            "type Query { idpFetchConfig: IdpFetchConfig }\n\
             type IdpFetchConfig { id: ID! group: [IdpGroup!]! scopingEnabled: Boolean! }\n\
             type IdpGroup { id: ID! name: String! }",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("file:///schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let ts_content = r#"import { gql } from "@apollo/client";

export const QUERY = gql`
  query GetIdpFetchConfig {
    idpFetchConfig {
      id
      groups {
        id
        name
      }
      scopingEnabled
    }
  }
`;
"#;
    let doc_content = FileContent::new(&db, Arc::from(ts_content));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///components/idp-scoping-row.tsx"),
        Language::TypeScript,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    // Test via file_diagnostics (the actual LSP code path)
    let diagnostics = file_diagnostics(&db, doc_content, doc_metadata, Some(project_files));
    assert!(
        !diagnostics.is_empty(),
        "file_diagnostics should report semantic validation errors for TS files with \
         invalid field references. Got no diagnostics."
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("groups") || d.message.contains("field")),
        "Expected error about invalid field 'groups', got: {:?}",
        diagnostics.iter().map(|d| &d.message).collect::<Vec<_>>()
    );
}

/// Test that duplicate type definitions in the schema don't prevent document validation.
///
/// This is the key regression test: when schema files have duplicate type definitions
/// (which happens in real projects like Vanta's obsidian monorepo), `merged_schema_with_diagnostics`
/// might return `None` for the schema, causing `validate_file` to silently skip all
/// semantic validation. This means "semantic query validation errors don't show up at all."
#[test]
fn test_document_validation_works_despite_duplicate_schema_types() {
    let mut db = TestDatabase::default();

    // Schema file 1: defines Foo
    let schema1_id = FileId::new(0);
    let schema1_content = FileContent::new(
        &db,
        Arc::from("type Query { foo: Foo }\ntype Foo { id: ID! name: String! }"),
    );
    let schema1_metadata = FileMetadata::new(
        &db,
        schema1_id,
        FileUri::new("file:///schema1.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // Schema file 2: also defines Foo (duplicate!)
    let schema2_id = FileId::new(1);
    let schema2_content = FileContent::new(
        &db,
        Arc::from("type Foo { id: ID! name: String! email: String }"),
    );
    let schema2_metadata = FileMetadata::new(
        &db,
        schema2_id,
        FileUri::new("file:///schema2.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // Document that references a non-existent field
    let doc_id = FileId::new(2);
    let doc_content = FileContent::new(&db, Arc::from("query { foo { id nonExistentField } }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("file:///query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[
            (schema1_id, schema1_content, schema1_metadata),
            (schema2_id, schema2_content, schema2_metadata),
        ],
        &[(doc_id, doc_content, doc_metadata)],
    );

    // First, verify the merged schema has errors (duplicate Foo)
    let schema_result = merged_schema_with_diagnostics(&db, project_files);
    let has_schema_errors = !schema_result.diagnostics_by_file.is_empty();

    // The critical assertion: even with schema errors, the schema should still
    // be available (not None) so document validation can proceed.
    assert!(
        schema_result.schema.is_some(),
        "Merged schema should be available (Some) even with duplicate type errors. \
         If it's None, all document validation is silently skipped. \
         Schema errors: {:?}",
        schema_result.diagnostics_by_file
    );

    // Now validate the document - should catch the invalid field
    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected validation errors for query referencing non-existent field \
         'nonExistentField'. Got no diagnostics. This means document validation \
         was silently skipped (likely because merged_schema returned None). \
         Schema had errors: {has_schema_errors}"
    );
}

// ============================================================================
// Conditional index dependency tests (issue #644)
// ============================================================================

/// Helper for issue #644 tests: creates `ProjectFiles` using the `TrackedDatabase`
/// so that Salsa query execution counts can be observed.
fn create_tracked_project_files(
    db: &graphql_test_utils::tracking::TrackedDatabase,
    schema_files: &[(FileId, FileContent, FileMetadata)],
    document_files: &[(FileId, FileContent, FileMetadata)],
) -> graphql_base_db::ProjectFiles {
    use graphql_base_db::{DocumentFileIds, FileEntry, FileEntryMap, SchemaFileIds};
    use std::collections::HashMap;

    let schema_ids: Vec<FileId> = schema_files.iter().map(|(id, _, _)| *id).collect();
    let doc_ids: Vec<FileId> = document_files.iter().map(|(id, _, _)| *id).collect();

    let mut entries = HashMap::new();
    for (id, content, metadata) in schema_files {
        let entry = FileEntry::new(db, *content, *metadata);
        entries.insert(*id, entry);
    }
    for (id, content, metadata) in document_files {
        let entry = FileEntry::new(db, *content, *metadata);
        entries.insert(*id, entry);
    }

    let schema_file_ids = SchemaFileIds::new(db, Arc::new(schema_ids));
    let document_file_ids = DocumentFileIds::new(db, Arc::new(doc_ids));
    let file_entry_map = FileEntryMap::new(db, Arc::new(entries));

    graphql_base_db::ProjectFiles::new(
        db,
        schema_file_ids,
        document_file_ids,
        graphql_base_db::ResolvedSchemaFileIds::new(db, std::sync::Arc::new(vec![])),
        file_entry_map,
        graphql_base_db::FilePathMap::new(
            db,
            std::sync::Arc::new(std::collections::HashMap::new()),
            std::sync::Arc::new(std::collections::HashMap::new()),
        ),
    )
}

#[test]
#[allow(clippy::similar_names)]
fn test_issue_644_body_edit_does_not_revalidate_other_files() {
    use graphql_test_utils::tracking::{queries, TrackedDatabase};
    use salsa::Setter;

    let mut db = TrackedDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // File A: a query
    let file_a_id = FileId::new(1);
    let file_a_content = FileContent::new(&db, Arc::from("query Hello { hello }"));
    let file_a_metadata = FileMetadata::new(
        &db,
        file_a_id,
        FileUri::new("a.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    // File B: another query
    let file_b_id = FileId::new(2);
    let file_b_content = FileContent::new(&db, Arc::from("query World { hello }"));
    let file_b_metadata = FileMetadata::new(
        &db,
        file_b_id,
        FileUri::new("b.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_tracked_project_files(
        &db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (file_a_id, file_a_content, file_a_metadata),
            (file_b_id, file_b_content, file_b_metadata),
        ],
    );

    // Initial validation - both files validated
    let _diag_a = validate_document_file(&db, file_a_content, file_a_metadata, project_files);
    let _diag_b = validate_document_file(&db, file_b_content, file_b_metadata, project_files);

    let checkpoint = db.checkpoint();

    // Edit file A body only (change selection set, not name)
    file_a_content
        .set_text(&mut db)
        .to(Arc::from("query Hello { hello hello }"));

    // Re-validate file A - should execute
    let _diag_a2 = validate_document_file(&db, file_a_content, file_a_metadata, project_files);

    // Re-validate file B - should NOT re-execute (body edit in A doesn't affect B)
    let _diag_b2 = validate_document_file(&db, file_b_content, file_b_metadata, project_files);

    let total_revalidations = db.count_since(queries::VALIDATE_DOCUMENT_FILE, checkpoint);
    // We expect at most 1 execution (for file A). File B should be cached.
    // count_since tracks all executions of the query, so we check that
    // file A was re-validated but the total is low (ideally 1, just file A).
    // A more precise check: we re-validate A, then B. If B was cached,
    // validate_document_file executed only once (for A).
    assert!(
        total_revalidations <= 1,
        "File B should not be re-validated when file A's body changes. \
         Expected at most 1 validate_document_file execution (for file A), got {total_revalidations}"
    );
}

#[test]
#[allow(clippy::similar_names)]
fn test_issue_644_structural_edit_only_affects_dependent_files() {
    use graphql_test_utils::tracking::{queries, TrackedDatabase};
    use salsa::Setter;

    let mut db = TrackedDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content =
        FileContent::new(&db, Arc::from("type Query { hello: String, name: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // File A: just a query, no fragments
    let file_a_id = FileId::new(1);
    let file_a_content = FileContent::new(&db, Arc::from("query GetHello { hello }"));
    let file_a_metadata = FileMetadata::new(
        &db,
        file_a_id,
        FileUri::new("a.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    // File B: has a fragment
    let file_b_id = FileId::new(2);
    let file_b_content = FileContent::new(&db, Arc::from("fragment F on Query { name }"));
    let file_b_metadata = FileMetadata::new(
        &db,
        file_b_id,
        FileUri::new("b.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    // File C: has a different fragment
    let file_c_id = FileId::new(3);
    let file_c_content = FileContent::new(&db, Arc::from("fragment G on Query { hello }"));
    let file_c_metadata = FileMetadata::new(
        &db,
        file_c_id,
        FileUri::new("c.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_tracked_project_files(
        &db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (file_a_id, file_a_content, file_a_metadata),
            (file_b_id, file_b_content, file_b_metadata),
            (file_c_id, file_c_content, file_c_metadata),
        ],
    );

    // Initial validation - all files validated
    let _diag_a = validate_document_file(&db, file_a_content, file_a_metadata, project_files);
    let _diag_b = validate_document_file(&db, file_b_content, file_b_metadata, project_files);
    let _diag_c = validate_document_file(&db, file_c_content, file_c_metadata, project_files);

    let checkpoint = db.checkpoint();

    // Structural edit to file B: rename the fragment (changes fragment name index)
    file_b_content
        .set_text(&mut db)
        .to(Arc::from("fragment F2 on Query { name }"));

    // Re-validate all files
    let _diag_a2 = validate_document_file(&db, file_a_content, file_a_metadata, project_files);
    let _diag_b2 = validate_document_file(&db, file_b_content, file_b_metadata, project_files);
    let _diag_c2 = validate_document_file(&db, file_c_content, file_c_metadata, project_files);

    // Count total re-validations since checkpoint
    let total_revalidations = db.count_since(queries::VALIDATE_DOCUMENT_FILE, checkpoint);

    // File B was edited so must be re-validated.
    // File C has fragments so depends on the fragment name index and will be re-validated.
    // File A has NO fragments, so with conditional indexing it should NOT depend on the
    // fragment name index and should NOT be re-validated.
    // Therefore we expect at most 2 re-validations (B and C), not 3.
    assert!(
        total_revalidations <= 2,
        "File A (no fragments) should not be re-validated when fragment names change. \
         Expected at most 2 re-validations (B edited + C has fragments), got {total_revalidations}"
    );

    // Verify that at least B and C were re-validated (sanity check)
    assert!(
        total_revalidations >= 2,
        "Files B (edited) and C (has fragments) should be re-validated. \
         Expected at least 2 re-validations, got {total_revalidations}"
    );
}

#[test]
#[allow(clippy::similar_names)]
fn test_issue_644_operation_name_change_does_not_cascade_to_fragment_only_file() {
    use graphql_test_utils::tracking::{queries, TrackedDatabase};
    use salsa::Setter;

    let mut db = TrackedDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // File A: only a fragment definition (no operations)
    let file_a_id = FileId::new(1);
    let file_a_content = FileContent::new(&db, Arc::from("fragment F on Query { hello }"));
    let file_a_metadata = FileMetadata::new(
        &db,
        file_a_id,
        FileUri::new("a.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    // File B: a named operation
    let file_b_id = FileId::new(2);
    let file_b_content = FileContent::new(&db, Arc::from("query GetHello { hello }"));
    let file_b_metadata = FileMetadata::new(
        &db,
        file_b_id,
        FileUri::new("b.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_tracked_project_files(
        &db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (file_a_id, file_a_content, file_a_metadata),
            (file_b_id, file_b_content, file_b_metadata),
        ],
    );

    // Initial validation
    let _diag_a = validate_document_file(&db, file_a_content, file_a_metadata, project_files);
    let _diag_b = validate_document_file(&db, file_b_content, file_b_metadata, project_files);

    let checkpoint = db.checkpoint();

    // Structural edit to file B: rename the operation (changes operation name index)
    file_b_content
        .set_text(&mut db)
        .to(Arc::from("query GetWorld { hello }"));

    // Re-validate file A only
    let _diag_a2 = validate_document_file(&db, file_a_content, file_a_metadata, project_files);

    let total_revalidations = db.count_since(queries::VALIDATE_DOCUMENT_FILE, checkpoint);

    // File A has no operations, so it should not depend on the operation name index.
    // Renaming an operation in file B should not cause file A to be re-validated.
    assert_eq!(
        total_revalidations, 0,
        "File A (fragment-only) should not be re-validated when operation names change. \
         Expected 0 re-validations for file A, got {total_revalidations}"
    );
}

// ============================================================================
// HashMap-based lookup tests (issue #650)
// ============================================================================

#[test]
fn test_issue_650_linear_lookup_in_field_usage() {
    // This test verifies that analyze_field_usage works correctly with
    // HashMap-based document_files lookup instead of linear Vec scan.
    // The HashMap provides O(1) file lookup vs O(n) linear scan.
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query {
                user: User
            }

            type User {
                id: ID!
                name: String!
                email: String!
            }
            ",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    // Create multiple document files to exercise the lookup
    let doc1_id = FileId::new(1);
    let doc1_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUser {
                user {
                    id
                    name
                }
            }
            ",
        ),
    );
    let doc1_metadata = FileMetadata::new(
        &db,
        doc1_id,
        FileUri::new("query1.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let doc2_id = FileId::new(2);
    let doc2_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUserEmail {
                user {
                    email
                }
            }
            ",
        ),
    );
    let doc2_metadata = FileMetadata::new(
        &db,
        doc2_id,
        FileUri::new("query2.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (doc1_id, doc1_content, doc1_metadata),
            (doc2_id, doc2_content, doc2_metadata),
        ],
    );
    db.set_project_files(Some(project_files));

    let report = analyze_field_usage(&db, project_files);

    // All User fields should have usage data
    let user_coverage = report
        .type_coverage
        .get(&Arc::from("User") as &Arc<str>)
        .expect("User type coverage should exist");

    // id and name are used in query1, email in query2
    assert_eq!(
        user_coverage.used_fields, 3,
        "All three User fields should be covered"
    );
    assert_eq!(
        user_coverage.total_fields, 3,
        "User type should have 3 fields total"
    );
}

// ============================================================================
// Issue #646: Per-file aggregation for linting
// ============================================================================

#[test]
#[allow(clippy::similar_names)]
fn test_issue_646_find_unused_fields_avoids_full_reanalysis() {
    use graphql_test_utils::tracking::{queries, TrackedDatabase};
    use salsa::Setter;

    let mut db = TrackedDatabase::new();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { hello: String, world: String }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_a_id = FileId::new(1);
    let doc_a_content = FileContent::new(&db, Arc::from("query A { hello }"));
    let doc_a_metadata = FileMetadata::new(
        &db,
        doc_a_id,
        FileUri::new("a.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let doc_b_id = FileId::new(2);
    let doc_b_content = FileContent::new(&db, Arc::from("query B { world }"));
    let doc_b_metadata = FileMetadata::new(
        &db,
        doc_b_id,
        FileUri::new("b.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_tracked_project_files(
        &db,
        &[(schema_id, schema_content, schema_metadata)],
        &[
            (doc_a_id, doc_a_content, doc_a_metadata),
            (doc_b_id, doc_b_content, doc_b_metadata),
        ],
    );

    // Initial call to populate cache
    let _unused = find_unused_fields(&db, project_files);

    let checkpoint = db.checkpoint();

    // Edit file A only
    doc_a_content
        .set_text(&mut db)
        .to(Arc::from("query A { hello world }"));

    // Re-query after editing file A
    let _unused2 = find_unused_fields(&db, project_files);

    // After the fix, find_unused_fields should use per-file aggregation,
    // so operation_body for file B should NOT be re-fetched.
    // This test FAILS on the current code because find_unused_fields
    // manually walks all operations and fetches operation_body for each.
    let body_b = db.count_since(queries::OPERATION_BODY, checkpoint);

    // The current (buggy) code calls operation_body for ALL files on re-query.
    // After the fix, operation_body should not be called at all because the
    // new implementation uses per-file aggregation queries instead.
    // We check that operation_body is NOT re-executed for the unchanged file.
    // Since the tracking counts all operation_body calls (not per-file), we need
    // a different approach: the fixed code should call operation_body ZERO times
    // because it uses all_used_schema_coordinates instead.
    assert_eq!(
        body_b, 0,
        "find_unused_fields should NOT call operation_body after fix. \
         Current code walks all operations directly instead of using per-file aggregation. \
         Got {body_b} operation_body call(s)."
    );
}

// ============================================================================
// Issue #645: Targeted field_usage_for_type
// ============================================================================

#[test]
fn test_issue_645_field_usage_for_type_is_targeted() {
    use graphql_test_utils::tracking::{queries, TrackedDatabase};
    use salsa::Setter;

    let mut db = TrackedDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from(
            r"
            type Query {
                user: User
                post: Post
            }

            type User {
                id: ID!
                name: String!
            }

            type Post {
                id: ID!
                title: String!
            }
            ",
        ),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from(
            r"
            query GetUser {
                user {
                    id
                    name
                }
            }
            ",
        ),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_tracked_project_files(
        &db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    // Query usage for User type only
    let user_usage = graphql_analysis::field_usage_for_type(&db, project_files, Arc::from("User"));
    assert_eq!(user_usage.len(), 2); // id and name

    // Take a checkpoint, then edit the document and re-query just User.
    // The targeted function should NOT call analyze_field_usage
    // (the whole-project analysis). If it does, the function is not truly
    // targeted and is doing unnecessary work for hover.
    let checkpoint = db.checkpoint();

    // Edit the document and re-query just User
    doc_content.set_text(&mut db).to(Arc::from(
        r"
            query GetUser {
                user {
                    id
                }
            }
            ",
    ));

    let user_usage2 = graphql_analysis::field_usage_for_type(&db, project_files, Arc::from("User"));

    // After removing `name` from the query, its usage_count should be 0
    assert_eq!(
        user_usage2
            .get(&Arc::<str>::from("name"))
            .unwrap()
            .usage_count,
        0,
        "name field should have usage_count of 0 after being removed from the query"
    );
    // `id` is still selected, so its usage_count should be > 0
    assert!(
        user_usage2
            .get(&Arc::<str>::from("id"))
            .unwrap()
            .usage_count
            > 0,
        "id field should still have usage_count > 0"
    );

    // After the fix, field_usage_for_type should NOT call analyze_field_usage.
    // This fails in the stub because the stub delegates to the full analysis.
    let full_analysis_count = db.count_since(queries::ANALYZE_FIELD_USAGE, checkpoint);
    assert_eq!(
        full_analysis_count, 0,
        "field_usage_for_type should NOT trigger full analyze_field_usage. \
         It should use its own targeted analysis that only examines the target type."
    );
}

// ============================================================================
// Lint diagnostics tests
// ============================================================================

/// Test database with recommended lint config enabled.
#[salsa::db]
#[derive(Clone, Default)]
struct LintTestDatabase {
    storage: salsa::Storage<Self>,
}

#[salsa::db]
impl salsa::Database for LintTestDatabase {}

#[salsa::db]
impl graphql_syntax::GraphQLSyntaxDatabase for LintTestDatabase {}

#[salsa::db]
impl graphql_hir::GraphQLHirDatabase for LintTestDatabase {}

#[salsa::db]
impl graphql_analysis::GraphQLAnalysisDatabase for LintTestDatabase {
    fn lint_config(&self) -> Arc<graphql_linter::LintConfig> {
        Arc::new(graphql_linter::LintConfig::recommended())
    }
}

fn embedded_diagnostics(source: &str) -> Arc<Vec<graphql_analysis::Diagnostic>> {
    use graphql_test_utils::{file_content, file_metadata};

    let mut db = LintTestDatabase::default();
    let schema = file_content(&db, "type Query { hello: String }");
    let schema_metadata = file_metadata(
        &db,
        0,
        "schema.graphql",
        Language::GraphQL,
        DocumentKind::Schema,
    );
    let content = file_content(&db, source);
    let metadata = file_metadata(
        &db,
        1,
        "query.ts",
        Language::TypeScript,
        DocumentKind::Executable,
    );
    let files = create_project_files(
        &mut db,
        &[(FileId::new(0), schema, schema_metadata)],
        &[(FileId::new(1), content, metadata)],
    );

    file_diagnostics(&db, content, metadata, Some(files))
}

#[test]
fn test_embedded_lint_and_edits_use_host_columns() {
    use graphql_analysis::{DiagnosticRange, Position};

    // The emoji before the template takes two UTF-16 code units.
    let diagnostics = embedded_diagnostics(
        "import gql from 'graphql-tag';\n/* 🚀 */ const doc = gql`query Q { hello hello }`;",
    );
    let rule = |name| {
        diagnostics
            .iter()
            .find(|d| d.code.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("Expected {name} in {diagnostics:?}"))
    };
    let expected = DiagnosticRange::new(Position::new(1, 41), Position::new(1, 46));
    let duplicate = rule("noDuplicateFields");
    assert_eq!(duplicate.range, expected);
    assert_eq!(duplicate.suggestions[0].fix.edits[0].range, expected);
    let redundant = rule("redundantFields");
    assert_eq!(
        redundant.fix.as_ref().map(|fix| fix.edits[0].range),
        Some(expected)
    );
}

#[test]
fn escaped_backticks_keep_validation_and_edits_on_host_tokens() {
    let source = r#"/* GraphQL */ `query Q { hello(arg: "\`x\`") missing hello hello }`;"#;
    let diagnostics = embedded_diagnostics(source);
    assert!(
        !diagnostics.iter().any(|d| d.source.as_ref() == "syntax"),
        "{diagnostics:?}"
    );
    let invalid = diagnostics
        .iter()
        .find(|d| d.message.contains("missing"))
        .unwrap();
    assert_eq!(
        invalid.range.start.character as usize,
        source.find("missing").unwrap()
    );
    let redundant = diagnostics
        .iter()
        .find(|d| d.code.as_deref() == Some("redundantFields"))
        .unwrap();
    let edit = &redundant.fix.as_ref().unwrap().edits[0];
    let range = edit.range.start.character as usize..edit.range.end.character as usize;
    assert_eq!(&source[range], "hello");
}

#[test]
fn escaped_backticks_in_schema_descriptions_preserve_error_columns() {
    let mut db = TestDatabase::default();
    let source = r#"const schema = gql`"A \`field\`" type Query { hello: Missing }`;"#;
    let id = FileId::new(0);
    let content = FileContent::new(&db, Arc::from(source));
    let metadata = FileMetadata::new(
        &db,
        id,
        FileUri::new("file:///schema.ts"),
        Language::TypeScript,
        DocumentKind::Schema,
    );
    let files = create_project_files(&mut db, &[(id, content, metadata)], &[]);
    let diagnostics = file_diagnostics(&db, content, metadata, Some(files));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(
        diagnostics[0].message.contains("Missing"),
        "{diagnostics:?}"
    );
    assert_eq!(
        diagnostics[0].range.start.character as usize,
        source.find("Missing").unwrap()
    );
}

#[test]
fn test_embedded_validation_adjusts_columns_only_on_the_first_line() {
    use graphql_analysis::{DiagnosticRange, Position};

    let diagnostics = embedded_diagnostics(
        "import gql from 'graphql-tag';\n/* 🚀 */ const doc = gql`query Q { missing\n  unknown }`;",
    );
    let range = |field: &str| {
        diagnostics
            .iter()
            .find(|d| d.message.contains(field))
            .unwrap_or_else(|| panic!("Expected an error for {field} in {diagnostics:?}"))
            .range
    };
    assert_eq!(
        range("unknown"),
        DiagnosticRange::new(Position::new(2, 2), Position::new(2, 9))
    );
    assert_eq!(
        range("missing"),
        DiagnosticRange::new(Position::new(1, 35), Position::new(1, 42))
    );
}

#[test]
fn test_embedded_validation_reports_fragment_error_only_at_its_definition() {
    let diagnostics = embedded_diagnostics(
        "import gql from 'graphql-tag';\n\
         const f = gql`fragment F on Query { missing }`;\n\
         const q = gql`query Q { ...F }`;",
    );
    let errors: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.message.contains("missing"))
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].range.start.line, 1);
}

#[test]
fn test_eslint_disable_in_embedded_schema_is_local_to_its_template() {
    use graphql_test_utils::{file_content, file_metadata};

    let mut db = LintTestDatabase::default();
    let content = file_content(
        &db,
        r#"import gql from 'graphql-tag';
const first = gql`
  type Query {
    # eslint-disable-next-line @graphql-eslint/no-typename-prefix
    queryName: String
  }
  "Placeholder" # eslint-disable @graphql-eslint/no-unreachable-types -- intentional
  scalar Hidden
`;
const second = gql`
  scalar Visible
`;"#,
    );
    let metadata = file_metadata(
        &db,
        0,
        "types.ts",
        Language::TypeScript,
        DocumentKind::Schema,
    );
    let files = create_project_files(&mut db, &[(FileId::new(0), content, metadata)], &[]);
    let diagnostics = lint_integration::lint_file(&db, content, metadata, Some(files));
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(
        diagnostics[0].message.contains("Visible"),
        "{diagnostics:?}"
    );
    assert_eq!(diagnostics[0].range.start.line, 10);
}

fn lint_test_file(db: &LintTestDatabase, source: &str) -> Vec<graphql_analysis::Diagnostic> {
    let mut db_mut = db.clone();
    let file_id = FileId::new(0);
    let content = FileContent::new(db, Arc::from(source));
    let metadata = FileMetadata::new(
        db,
        file_id,
        FileUri::new("test.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );
    let project_files = create_project_files(&mut db_mut, &[], &[(file_id, content, metadata)]);

    lint_integration::lint_file(db, content, metadata, Some(project_files))
        .iter()
        .cloned()
        .collect()
}

#[test]
fn test_ignore_comment_suppresses_all_rules() {
    let db = LintTestDatabase::default();

    // Without ignore: should produce anonymous operation warning
    let source_no_ignore = "query { user { id } }";
    let diags = lint_test_file(&db, source_no_ignore);
    assert!(
        diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Expected noAnonymousOperations diagnostic without ignore comment"
    );

    // With ignore: should suppress all diagnostics on the next line
    let source_with_ignore = "# graphql-analyzer-ignore\nquery { user { id } }";
    let diags = lint_test_file(&db, source_with_ignore);
    assert!(
        !diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Expected noAnonymousOperations to be suppressed by ignore comment, got: {diags:?}"
    );
}

#[test]
fn test_ignore_comment_suppresses_specific_rule() {
    let db = LintTestDatabase::default();

    let source = "# graphql-analyzer-ignore: noAnonymousOperations\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    assert!(
        !diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Expected noAnonymousOperations to be suppressed, got: {diags:?}"
    );
}

#[test]
fn test_ignore_comment_does_not_suppress_other_rules() {
    let db = LintTestDatabase::default();

    // Ignore only targets a different rule, so noAnonymousOperations should still fire
    let source = "# graphql-analyzer-ignore: noDeprecated\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    assert!(
        diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Expected noAnonymousOperations to NOT be suppressed when a different rule is ignored"
    );
}

#[test]
fn test_ignore_comment_only_affects_next_line() {
    let db = LintTestDatabase::default();

    // Ignore on line 0, but the anonymous query is on line 2 (gap between them)
    let source = "# graphql-analyzer-ignore\n\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    assert!(
        diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Ignore comment should only affect the immediately following line"
    );
}

#[test]
fn test_multiple_ignore_comments() {
    let db = LintTestDatabase::default();

    let source = "\
# graphql-analyzer-ignore
query { user { id } }
# graphql-analyzer-ignore
mutation { updateUser { id } }";
    let diags = lint_test_file(&db, source);
    let anon_count = diags
        .iter()
        .filter(|d| d.code.as_deref() == Some("noAnonymousOperations"))
        .count();
    assert_eq!(
        anon_count, 0,
        "Both anonymous operations should be suppressed, got: {diags:?}"
    );
}

#[test]
fn test_unused_ignore_produces_warning() {
    let db = LintTestDatabase::default();

    // Named operation doesn't trigger noAnonymousOperations, so the ignore is unused
    let source = "# graphql-analyzer-ignore\nquery GetUser { user { id } }";
    let diags = lint_test_file(&db, source);
    let unused = diags
        .iter()
        .filter(|d| d.code.as_deref() == Some("unused_ignore"))
        .collect::<Vec<_>>();
    assert_eq!(
        unused.len(),
        1,
        "Expected one unused_ignore diagnostic, got: {diags:?}"
    );
    assert_eq!(unused[0].severity, graphql_analysis::Severity::Warning);
}

#[test]
fn test_used_ignore_no_unused_warning() {
    let db = LintTestDatabase::default();

    // Anonymous operation triggers noAnonymousOperations, so the ignore IS used
    let source = "# graphql-analyzer-ignore\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    assert!(
        !diags
            .iter()
            .any(|d| d.code.as_deref() == Some("unused_ignore")),
        "Used ignore should not produce unused_ignore warning, got: {diags:?}"
    );
}

#[test]
fn test_unused_ignore_specific_rule_wrong_target() {
    let db = LintTestDatabase::default();

    // Ignoring noDeprecated, but the actual diagnostic is noAnonymousOperations
    let source = "# graphql-analyzer-ignore: noDeprecated\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    let unused = diags
        .iter()
        .filter(|d| d.code.as_deref() == Some("unused_ignore"))
        .collect::<Vec<_>>();
    assert_eq!(
        unused.len(),
        1,
        "Ignore targeting wrong rule should produce unused_ignore warning, got: {diags:?}"
    );
}

#[test]
fn test_unused_ignore_not_adjacent() {
    let db = LintTestDatabase::default();

    // Ignore on line 0, anonymous query on line 2 (gap) - ignore is unused
    let source = "# graphql-analyzer-ignore\n\nquery { user { id } }";
    let diags = lint_test_file(&db, source);
    assert!(
        diags
            .iter()
            .any(|d| d.code.as_deref() == Some("unused_ignore")),
        "Non-adjacent ignore should produce unused_ignore warning"
    );
    assert!(
        diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "Non-adjacent ignore should not suppress the lint"
    );
}

#[test]
fn test_unused_ignore_partial_multi_rule() {
    let db = LintTestDatabase::default();

    // noAnonymousOperations fires (anonymous query), noDeprecated does NOT (no deprecated fields).
    let source =
        "# graphql-analyzer-ignore: noAnonymousOperations, noDeprecated\nquery { user { id } }";
    let diags = lint_test_file(&db, source);

    // The anonymous operation should be suppressed
    assert!(
        !diags
            .iter()
            .any(|d| d.code.as_deref() == Some("noAnonymousOperations")),
        "noAnonymousOperations should be suppressed"
    );

    // But we should get a warning about noDeprecated being unused
    let unused: Vec<_> = diags
        .iter()
        .filter(|d| d.code.as_deref() == Some("unused_ignore"))
        .collect();
    assert_eq!(
        unused.len(),
        1,
        "Expected one unused_ignore for noDeprecated, got: {diags:?}"
    );
    assert!(
        unused[0].message.contains("noDeprecated"),
        "Message should mention the unused rule name, got: {}",
        unused[0].message
    );

    // The diagnostic range should underline just "noDeprecated", not the whole comment.
    // "# graphql-analyzer-ignore: noAnonymousOperations, " is 50 chars,
    // so "noDeprecated" starts at col 50 and ends at col 62.
    assert_eq!(
        unused[0].range.start.character, 50,
        "Unused rule diagnostic should start at the rule name, got: {:?}",
        unused[0].range
    );
    assert_eq!(
        unused[0].range.end.character, 62,
        "Unused rule diagnostic should end at the rule name, got: {:?}",
        unused[0].range
    );
}

// ============================================================================
// diagnostic source tests
//
// Diagnostics carry a `source` field that surfaces in editors as the origin of
// each problem. The values are part of the public LSP contract, so changes
// here are visible to users and downstream tooling. Tests below pin them.
// ============================================================================

#[test]
fn test_syntax_error_source_is_syntax() {
    let db = TestDatabase::default();
    let file_id = FileId::new(0);

    let content = FileContent::new(&db, Arc::from("type User { invalid syntax here"));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let diagnostics = file_validation_diagnostics(&db, content, metadata, None);

    assert!(!diagnostics.is_empty(), "Expected syntax errors");
    for diag in diagnostics.iter() {
        assert_eq!(
            diag.source.as_ref(),
            "syntax",
            "Syntax error should have source 'syntax', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_validation_error_source_is_validation() {
    let mut db = TestDatabase::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(&db, Arc::from("type Query { hello: String }"));
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from("query { unknownField }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );

    let diagnostics = validate_file(&db, doc_content, doc_metadata, project_files);
    assert!(!diagnostics.is_empty(), "Expected validation error");
    for diag in diagnostics.iter() {
        assert_eq!(
            diag.source.as_ref(),
            "validation",
            "Validation error should have source 'validation', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_schema_validation_error_source_is_validation() {
    let mut db = TestDatabase::default();
    let file_id = FileId::new(0);

    // Two type definitions with the same name → schema validation error.
    let schema_content = r"
        type Query { hello: String }
        type User { id: ID! }
        type User { name: String! }
    ";
    let content = FileContent::new(&db, Arc::from(schema_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let project_files = create_project_files(&mut db, &[(file_id, content, metadata)], &[]);
    let result = merged_schema_with_diagnostics(&db, project_files);

    let file_diags = result
        .diagnostics_by_file
        .get("schema.graphql")
        .expect("Expected schema validation diagnostics for the duplicate User type");
    assert!(!file_diags.is_empty(), "Expected schema validation errors");
    for diag in file_diags {
        assert_eq!(
            diag.source.as_ref(),
            "validation",
            "Schema validation error should have source 'validation', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_document_validation_error_source_is_validation() {
    let mut db = TestDatabaseWithProject::default();
    let file_id = FileId::new(0);

    let doc_content = "query GetUser($input: UserInput!) { user }";
    let content = FileContent::new(&db, Arc::from(doc_content));
    let metadata = FileMetadata::new(
        &db,
        file_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(&mut db, &[], &[(file_id, content, metadata)]);
    db.set_project_files(Some(project_files));

    let diagnostics = validate_document_file(&db, content, metadata, project_files);
    assert!(
        !diagnostics.is_empty(),
        "Expected document validation diagnostics"
    );
    for diag in diagnostics.iter() {
        assert_eq!(
            diag.source.as_ref(),
            "validation",
            "Document validation error should have source 'validation', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_unused_fragment_source_is_graphql_linter() {
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { user: User } type User { id: ID! name: String! }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(
        &db,
        Arc::from("fragment Orphan on User { id } query { user { id } }"),
    );
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );
    db.set_project_files(Some(project_files));

    let unused = find_unused_fragments(&db, project_files);
    assert!(!unused.is_empty(), "Expected unused fragment diagnostic");
    for diag in unused.iter() {
        assert_eq!(
            diag.source.as_ref(),
            "graphql-linter",
            "Unused-fragment warning should have source 'graphql-linter', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_unused_field_source_is_graphql_linter() {
    let mut db = TestDatabaseWithProject::default();

    let schema_id = FileId::new(0);
    let schema_content = FileContent::new(
        &db,
        Arc::from("type Query { user: User } type User { id: ID! unused: String }"),
    );
    let schema_metadata = FileMetadata::new(
        &db,
        schema_id,
        FileUri::new("schema.graphql"),
        Language::GraphQL,
        DocumentKind::Schema,
    );

    let doc_id = FileId::new(1);
    let doc_content = FileContent::new(&db, Arc::from("query { user { id } }"));
    let doc_metadata = FileMetadata::new(
        &db,
        doc_id,
        FileUri::new("query.graphql"),
        Language::GraphQL,
        DocumentKind::Executable,
    );

    let project_files = create_project_files(
        &mut db,
        &[(schema_id, schema_content, schema_metadata)],
        &[(doc_id, doc_content, doc_metadata)],
    );
    db.set_project_files(Some(project_files));

    let unused = find_unused_fields(&db, project_files);
    assert!(!unused.is_empty(), "Expected unused field diagnostic");
    for diag in unused.iter() {
        assert_eq!(
            diag.source.as_ref(),
            "graphql-linter",
            "Unused-field warning should have source 'graphql-linter', got: {:?}",
            diag.source
        );
    }
}

#[test]
fn test_unused_ignore_all_rules_unused_in_multi_rule() {
    let db = LintTestDatabase::default();

    // Named query, no deprecated fields -> both rules unused -> entire directive flagged
    let source =
        "# graphql-analyzer-ignore: noAnonymousOperations, noDeprecated\nquery Named { user { id } }";
    let diags = lint_test_file(&db, source);

    let unused: Vec<_> = diags
        .iter()
        .filter(|d| d.code.as_deref() == Some("unused_ignore"))
        .collect();
    assert_eq!(
        unused.len(),
        1,
        "Expected one unused_ignore for entire directive, got: {diags:?}"
    );
    assert!(
        unused[0]
            .message
            .contains("Unused graphql-analyzer-ignore directive"),
        "All-unused should use the whole-directive message, got: {}",
        unused[0].message
    );
}
