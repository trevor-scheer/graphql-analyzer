//! # GraphQL Syntax Parsing
//!
//! This crate provides unified parsing for GraphQL documents, whether from pure
//! `.graphql` files or embedded in TypeScript/JavaScript.
//!
//! ## Unified Document Model
//!
//! All GraphQL content is represented as "blocks" - discrete GraphQL documents
//! with position information. Pure GraphQL files have a single block at offset 0,
//! while TS/JS files may have multiple blocks extracted from template literals.
//!
//! ```rust,ignore
//! // Always use documents() for iteration - works for all file types
//! for doc in parse.documents() {
//!     process(doc.tree, doc.ast, doc.line_offset);
//! }
//! ```
//!
//! ## Block Context
//!
//! Each `DocumentRef` provides:
//! - `tree`: CST for position/token information
//! - `ast`: AST for semantic analysis
//! - `line_offset`: Line number in original file (0 for pure GraphQL)
//! - `source`: The GraphQL source text

use graphql_base_db::{DocumentKind, FileContent, FileMetadata, Language};
pub use graphql_types::SourceSpan;
use std::sync::Arc;

/// A parse error with position information
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Error message
    pub message: String,
    /// Byte offset where the error occurred
    pub offset: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (at offset {})", self.message, self.offset)
    }
}

/// Result of parsing a file
///
/// All GraphQL content is represented uniformly as blocks. Pure GraphQL files
/// have a single block at offset 0. Use `documents()` to iterate over blocks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parse {
    /// GraphQL blocks (always at least one for valid files)
    blocks: Vec<ExtractedBlock>,
    /// Parse errors (syntax errors only, not validation)
    errors: Vec<ParseError>,
}

/// A GraphQL block extracted from a TypeScript/JavaScript file
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedBlock {
    /// The extracted GraphQL source code
    pub source: Arc<str>,
    /// The parsed syntax tree for this block (CST for position information)
    pub tree: Arc<apollo_parser::SyntaxTree>,
    /// The parsed AST for this block (AST for semantic analysis)
    pub ast: Arc<apollo_compiler::ast::Document>,
    /// Byte offset in the original file
    pub offset: usize,
    /// Line number in the original file (0-based)
    pub line: u32,
    /// Character offset in the line (0-based, UTF-16 code units)
    pub character: u32,
    /// File-level byte range of the enclosing TS/JS declaration, if applicable
    pub declaration_range: Option<(usize, usize)>,
}

/// A reference to a GraphQL document within a parsed file.
///
/// This provides a unified interface for accessing GraphQL documents,
/// whether from a pure `.graphql` file or extracted from TypeScript/JavaScript.
/// All documents have source text and position information.
#[derive(Debug, Clone, Copy)]
pub struct DocumentRef<'a> {
    /// The syntax tree for this document (CST for position/token information)
    pub tree: &'a apollo_parser::SyntaxTree,
    /// The AST for this document (for semantic analysis)
    pub ast: &'a apollo_compiler::ast::Document,
    /// Line offset in the original file (0 for pure GraphQL files)
    pub line_offset: u32,
    /// Column offset in the original file (0 for pure GraphQL files)
    pub column_offset: u32,
    /// Byte offset in the original file (0 for pure GraphQL files)
    pub byte_offset: usize,
    /// The GraphQL source text
    pub source: &'a str,
    /// File-level byte range of the enclosing TS/JS declaration, if applicable
    pub declaration_range: Option<(usize, usize)>,
}

impl DocumentRef<'_> {
    /// Create a [`SourceSpan`] with the correct block context for this document.
    ///
    /// For pure `.graphql` files, the block context fields are zero/`None`.
    /// For extracted TS/JS blocks, the span carries the block's position so
    /// downstream consumers (diagnostics, fixes) automatically have correct positions.
    #[must_use]
    pub fn span(&self, start: usize, end: usize) -> SourceSpan {
        SourceSpan {
            start,
            end,
            line_offset: self.line_offset,
            byte_offset: self.byte_offset,
            source: if self.byte_offset > 0 {
                Some(Arc::from(self.source))
            } else {
                None
            },
        }
    }
}

impl Parse {
    /// Returns an iterator over all GraphQL documents in this file.
    ///
    /// All files yield at least one document. Pure GraphQL files have a single
    /// document at offset 0, while TS/JS files may have multiple documents.
    ///
    /// # Example
    /// ```ignore
    /// for doc in parse.documents() {
    ///     validate_document(doc.tree, doc.ast, doc.line_offset);
    /// }
    /// ```
    pub fn documents(&self) -> impl Iterator<Item = DocumentRef<'_>> {
        self.blocks.iter().map(|block| DocumentRef {
            tree: &block.tree,
            ast: &block.ast,
            line_offset: block.line,
            column_offset: block.character,
            byte_offset: block.offset,
            source: &block.source,
            declaration_range: block.declaration_range,
        })
    }

    /// Returns the number of GraphQL documents in this file.
    #[must_use]
    pub fn document_count(&self) -> usize {
        self.blocks.len()
    }

    /// Returns true if there are no GraphQL documents (e.g., TS file with no gql tags).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Returns the parse errors.
    #[must_use]
    pub fn errors(&self) -> &[ParseError] {
        &self.errors
    }

    /// Returns true if there were any parse errors.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

/// Parse a file into a syntax tree
/// This is the foundation - all semantic analysis builds on this
#[salsa::tracked(returns(clone))]
pub fn parse(
    db: &dyn GraphQLSyntaxDatabase,
    content: FileContent,
    metadata: FileMetadata,
) -> Parse {
    #[cfg(feature = "extract")]
    if metadata.language(db).requires_extraction() {
        return extract_and_parse(db, content, metadata.uri(db).as_str());
    }
    // When the extract feature is off (wasm), all files parse as raw GraphQL.
    let ast = standalone_ast(db, content, metadata);
    parse_graphql(&content.text(db), Arc::clone(&ast.document))
}

/// A compiler AST and its position in the host file.
pub struct AstDocument {
    pub ast: Arc<apollo_compiler::ast::Document>,
    pub line_offset: u32,
    pub byte_offset: usize,
    pub source: Option<Arc<str>>,
}

/// Iterate over compiler ASTs without building a CST for standalone GraphQL.
pub fn ast_documents(
    db: &dyn GraphQLSyntaxDatabase,
    content: FileContent,
    metadata: FileMetadata,
) -> impl Iterator<Item = AstDocument> {
    let (standalone, blocks) = if metadata.requires_extraction(db) {
        (None, parse(db, content, metadata).blocks)
    } else {
        let doc = AstDocument {
            ast: Arc::clone(&standalone_ast(db, content, metadata).document),
            line_offset: 0,
            byte_offset: 0,
            source: None,
        };
        (Some(doc), Vec::new())
    };
    standalone
        .into_iter()
        .chain(blocks.into_iter().map(|block| AstDocument {
            ast: block.ast,
            line_offset: block.line,
            byte_offset: block.offset,
            source: (block.offset > 0).then_some(block.source),
        }))
}

/// Apollo can recover a partial document even when parsing fails.
pub struct StandaloneAst {
    pub document: Arc<apollo_compiler::ast::Document>,
    pub has_errors: bool,
}

/// Share the compiler AST with schema merging without forcing it to build a CST.
/// Apollo's structural equality ignores locations, so even whitespace edits
/// must invalidate consumers of the old source spans.
#[salsa::tracked(returns(ref), no_eq)]
pub fn standalone_ast(
    db: &dyn GraphQLSyntaxDatabase,
    content: FileContent,
    metadata: FileMetadata,
) -> StandaloneAst {
    parse_ast(&content.text(db), metadata.uri(db).as_str())
}

fn parse_ast(content: &str, uri: &str) -> StandaloneAst {
    let result = apollo_compiler::ast::Document::parse(content, uri);
    StandaloneAst {
        has_errors: result.is_err(),
        document: Arc::new(result.unwrap_or_else(|errors| errors.partial)),
    }
}

/// Parse pure GraphQL content into a single block at offset 0
fn parse_graphql(content: &str, ast: Arc<apollo_compiler::ast::Document>) -> Parse {
    let parser = apollo_parser::Parser::new(content);
    let tree = parser.parse();

    let errors: Vec<ParseError> = tree
        .errors()
        .map(|e| ParseError {
            message: e.message().to_string(),
            offset: e.index(),
        })
        .collect();

    // Create a single block representing the entire file at offset 0
    let block = ExtractedBlock {
        source: Arc::from(content),
        tree: Arc::new(tree),
        ast,
        offset: 0,
        line: 0,
        character: 0,
        declaration_range: None,
    };

    Parse {
        blocks: vec![block],
        errors,
    }
}

/// Extract GraphQL from TypeScript/JavaScript and parse each block
#[cfg(feature = "extract")]
fn extract_and_parse(db: &dyn GraphQLSyntaxDatabase, file: FileContent, uri: &str) -> Parse {
    use graphql_extract::{extract_from_source, ExtractConfig, Language};

    let content = file.text(db);
    tracing::debug!(content_len = content.len(), "extract_and_parse called");

    let config = db
        .extract_config()
        .map_or_else(ExtractConfig::default, |arc| (*arc).clone());

    tracing::debug!(
        global_gql_identifier_name = ?config.global_gql_identifier_name,
        modules = ?config.modules.iter().map(|m| m.name.as_str()).collect::<Vec<_>>(),
        "Using extract config"
    );

    let language = Language::TypeScript;
    let extracted = match extract_from_source(&content, language, &config, uri) {
        Ok(blocks) => {
            tracing::debug!(blocks_extracted = blocks.len(), "Extraction successful");
            blocks
        }
        Err(e) => {
            tracing::error!(path = uri, error = ?e, "Extraction failed");
            Vec::new()
        }
    };

    let mut blocks = Vec::new();
    let mut all_errors = Vec::new();

    for block in extracted {
        let parser = apollo_parser::Parser::new(&block.source);
        let tree = parser.parse();

        let block_offset = block.location.offset;
        all_errors.extend(tree.errors().map(|e| ParseError {
            message: e.message().to_string(),
            offset: line_index(db, file).host_offset(block_offset, e.index()),
        }));

        let ast = match apollo_compiler::ast::Document::parse(&block.source, uri) {
            Ok(doc) => doc,
            // apollo-parser already reports syntax errors with correct byte offsets;
            // apollo-compiler's parse errors are duplicates without usable positions
            Err(with_errors) => with_errors.partial,
        };

        blocks.push(ExtractedBlock {
            source: Arc::from(block.source.as_str()),
            tree: Arc::new(tree),
            ast: Arc::new(ast),
            offset: block.location.offset,
            line: block.location.range.start.line,
            character: block.location.range.start.character,
            declaration_range: block.declaration_range,
        });
    }

    Parse {
        blocks,
        errors: all_errors,
    }
}

/// Line index for a file (for position conversions)
/// Maps byte offsets to line/column positions and supports UTF-16 conversions
/// for LSP protocol compatibility.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    /// Byte offset of the start of each line
    line_starts: Vec<usize>,
    /// Byte offsets of the backslashes removed when extracting template literals.
    escaped_backticks: Vec<usize>,
    /// Source text, needed for UTF-16 column conversions
    source: String,
}

/// Check if GraphQL content contains schema definitions
///
/// Returns true if the content contains any schema type definitions, extensions,
/// or directive definitions. Used to distinguish schema files from executable documents.
#[must_use]
pub fn content_has_schema_definitions(content: &str) -> bool {
    use apollo_compiler::parser::Parser;

    let mut parser = Parser::new();
    let ast = parser
        .parse_ast(content, "virtual.graphql")
        .unwrap_or_else(|e| e.partial);

    ast.definitions.iter().any(|def| {
        matches!(
            def,
            apollo_compiler::ast::Definition::SchemaDefinition(_)
                | apollo_compiler::ast::Definition::SchemaExtension(_)
                | apollo_compiler::ast::Definition::ObjectTypeDefinition(_)
                | apollo_compiler::ast::Definition::ObjectTypeExtension(_)
                | apollo_compiler::ast::Definition::InterfaceTypeDefinition(_)
                | apollo_compiler::ast::Definition::InterfaceTypeExtension(_)
                | apollo_compiler::ast::Definition::UnionTypeDefinition(_)
                | apollo_compiler::ast::Definition::UnionTypeExtension(_)
                | apollo_compiler::ast::Definition::ScalarTypeDefinition(_)
                | apollo_compiler::ast::Definition::ScalarTypeExtension(_)
                | apollo_compiler::ast::Definition::EnumTypeDefinition(_)
                | apollo_compiler::ast::Definition::EnumTypeExtension(_)
                | apollo_compiler::ast::Definition::InputObjectTypeDefinition(_)
                | apollo_compiler::ast::Definition::InputObjectTypeExtension(_)
                | apollo_compiler::ast::Definition::DirectiveDefinition(_)
        )
    })
}

/// Check if GraphQL content contains executable definitions (operations or fragments).
///
/// Returns true if the content contains any operation definitions (query, mutation,
/// subscription) or fragment definitions.
#[must_use]
pub fn content_has_executable_definitions(content: &str) -> bool {
    use apollo_compiler::parser::Parser;

    let mut parser = Parser::new();
    let ast = parser
        .parse_ast(content, "virtual.graphql")
        .unwrap_or_else(|e| e.partial);

    ast.definitions.iter().any(|def| {
        matches!(
            def,
            apollo_compiler::ast::Definition::OperationDefinition(_)
                | apollo_compiler::ast::Definition::FragmentDefinition(_)
        )
    })
}

/// Describes a mismatch between a file's expected `DocumentKind` (from config)
/// and what was actually found in the content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ContentMismatch {
    /// Expected schema definitions, found executable definitions
    ExpectedSchemaFoundExecutable {
        /// Names of the executable definitions found
        definitions: Vec<String>,
    },
    /// Expected executable definitions, found schema definitions
    ExpectedExecutableFoundSchema {
        /// Names of the schema definitions found
        definitions: Vec<String>,
    },
}

impl ContentMismatch {
    /// Returns a human-readable message describing the mismatch.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::ExpectedSchemaFoundExecutable { definitions } => {
                if definitions.is_empty() {
                    "File in schema config contains executable definitions (operations or fragments)".to_string()
                } else {
                    format!(
                        "File in schema config contains executable definitions: {}",
                        definitions.join(", ")
                    )
                }
            }
            Self::ExpectedExecutableFoundSchema { definitions } => {
                if definitions.is_empty() {
                    "File in documents config contains schema definitions".to_string()
                } else {
                    format!(
                        "File in documents config contains schema definitions: {}",
                        definitions.join(", ")
                    )
                }
            }
        }
    }
}

/// Validate that GraphQL content matches the expected `DocumentKind`.
///
/// Returns `None` if the content is consistent with the expected kind,
/// or `Some(ContentMismatch)` if there's a conflict.
///
/// # Arguments
///
/// * `content` - The GraphQL source content to validate
/// * `expected` - The expected `DocumentKind` from the config
///
/// # Rules
///
/// - Schema files should NOT contain operations or fragments
/// - Executable files should NOT contain type definitions
/// - Empty files or files with only comments are valid for any kind
#[must_use]
pub fn validate_content_matches_kind(
    content: &str,
    expected: DocumentKind,
) -> Option<ContentMismatch> {
    use apollo_compiler::parser::Parser;

    let mut parser = Parser::new();
    let ast = parser
        .parse_ast(content, "virtual.graphql")
        .unwrap_or_else(|e| e.partial);
    validate_ast_matches_kind(&ast, expected)
}

/// Check the definitions Apollo recovered, even for a partially parsed document.
#[must_use]
pub fn validate_ast_matches_kind(
    ast: &apollo_compiler::ast::Document,
    expected: DocumentKind,
) -> Option<ContentMismatch> {
    match expected {
        DocumentKind::Schema => {
            // Check for executable definitions (operations, fragments)
            let executable_defs: Vec<String> = ast
                .definitions
                .iter()
                .filter_map(|def| match def {
                    apollo_compiler::ast::Definition::OperationDefinition(op) => {
                        Some(op.name.as_ref().map_or_else(
                            || format!("anonymous {}", op.operation_type),
                            ToString::to_string,
                        ))
                    }
                    apollo_compiler::ast::Definition::FragmentDefinition(frag) => {
                        Some(format!("fragment {}", frag.name))
                    }
                    _ => None,
                })
                .collect();

            if executable_defs.is_empty() {
                None
            } else {
                Some(ContentMismatch::ExpectedSchemaFoundExecutable {
                    definitions: executable_defs,
                })
            }
        }
        DocumentKind::Executable => {
            // Check for schema definitions
            let schema_defs: Vec<String> = ast
                .definitions
                .iter()
                .filter_map(|def| match def {
                    apollo_compiler::ast::Definition::SchemaDefinition(_) => {
                        Some("schema".to_string())
                    }
                    apollo_compiler::ast::Definition::SchemaExtension(_) => {
                        Some("extend schema".to_string())
                    }
                    apollo_compiler::ast::Definition::ObjectTypeDefinition(t) => {
                        Some(format!("type {}", t.name))
                    }
                    apollo_compiler::ast::Definition::ObjectTypeExtension(t) => {
                        Some(format!("extend type {}", t.name))
                    }
                    apollo_compiler::ast::Definition::InterfaceTypeDefinition(t) => {
                        Some(format!("interface {}", t.name))
                    }
                    apollo_compiler::ast::Definition::InterfaceTypeExtension(t) => {
                        Some(format!("extend interface {}", t.name))
                    }
                    apollo_compiler::ast::Definition::UnionTypeDefinition(t) => {
                        Some(format!("union {}", t.name))
                    }
                    apollo_compiler::ast::Definition::UnionTypeExtension(t) => {
                        Some(format!("extend union {}", t.name))
                    }
                    apollo_compiler::ast::Definition::ScalarTypeDefinition(t) => {
                        Some(format!("scalar {}", t.name))
                    }
                    apollo_compiler::ast::Definition::ScalarTypeExtension(t) => {
                        Some(format!("extend scalar {}", t.name))
                    }
                    apollo_compiler::ast::Definition::EnumTypeDefinition(t) => {
                        Some(format!("enum {}", t.name))
                    }
                    apollo_compiler::ast::Definition::EnumTypeExtension(t) => {
                        Some(format!("extend enum {}", t.name))
                    }
                    apollo_compiler::ast::Definition::InputObjectTypeDefinition(t) => {
                        Some(format!("input {}", t.name))
                    }
                    apollo_compiler::ast::Definition::InputObjectTypeExtension(t) => {
                        Some(format!("extend input {}", t.name))
                    }
                    apollo_compiler::ast::Definition::DirectiveDefinition(d) => {
                        Some(format!("directive @{}", d.name))
                    }
                    _ => None,
                })
                .collect();

            if schema_defs.is_empty() {
                None
            } else {
                Some(ContentMismatch::ExpectedExecutableFoundSchema {
                    definitions: schema_defs,
                })
            }
        }
    }
}

/// Check if a path has a given extension (case-insensitive)
fn has_extension(path: &str, ext: &str) -> bool {
    path.len() > ext.len()
        && path.as_bytes()[path.len() - ext.len()..].eq_ignore_ascii_case(ext.as_bytes())
}

/// Determine `Language` and `DocumentKind` for files opened/changed in the editor.
///
/// For TypeScript/JavaScript files, determines Language from extension and defaults
/// to `DocumentKind::Executable` (config can override this if schema patterns match).
///
/// For .graphql/.gql files, inspects the content to determine if it contains schema
/// definitions or executable documents.
///
/// This is used as a fallback when no config is available or when a file is opened
/// that doesn't match any configured patterns.
#[must_use]
pub fn determine_file_kind_from_content(path: &str, content: &str) -> (Language, DocumentKind) {
    // Determine language from extension
    let language = if has_extension(path, ".ts") || has_extension(path, ".tsx") {
        Language::TypeScript
    } else if has_extension(path, ".js") || has_extension(path, ".jsx") {
        Language::JavaScript
    } else {
        Language::GraphQL
    };

    // For TS/JS files, default to Executable (operations/fragments)
    // For GraphQL files, inspect content to determine kind
    let document_kind = if language.requires_extraction() {
        DocumentKind::Executable
    } else if content_has_schema_definitions(content) {
        DocumentKind::Schema
    } else {
        DocumentKind::Executable
    };

    (language, document_kind)
}

impl LineIndex {
    /// Create a new line index from source text
    #[must_use]
    pub fn new(text: &str) -> Self {
        let mut line_starts = vec![0];
        let mut escaped_backticks = Vec::new();

        for (i, c) in text.char_indices() {
            if c == '\n' {
                line_starts.push(i + 1);
            } else if c == '`' && i > 0 && text.as_bytes()[i - 1] == b'\\' {
                escaped_backticks.push(i - 1);
            }
        }

        Self {
            line_starts,
            escaped_backticks,
            source: text.to_string(),
        }
    }

    /// Whether the block starts immediately after a JS template delimiter.
    #[must_use]
    fn is_template(&self, block_offset: usize) -> bool {
        block_offset > 0 && self.source.as_bytes().get(block_offset - 1) == Some(&b'`')
    }

    /// Escape the template delimiter when inserting GraphQL into the host.
    #[must_use]
    pub fn host_replacement(&self, block_offset: usize, text: &str) -> String {
        if self.is_template(block_offset) {
            text.replace('`', "\\`")
        } else {
            text.to_owned()
        }
    }

    /// Map a byte offset in extracted GraphQL back to the original file.
    /// Every decoded backtick occupies two bytes in the host template.
    #[must_use]
    pub fn host_offset(&self, block_offset: usize, relative: usize) -> usize {
        let mut offset = block_offset + relative;
        if !self.escaped_backticks.is_empty() && self.is_template(block_offset) {
            let first = self
                .escaped_backticks
                .partition_point(|&pos| pos < block_offset);
            for &pos in &self.escaped_backticks[first..] {
                if pos >= offset {
                    break;
                }
                offset += 1;
            }
        }
        offset
    }

    /// Convert a byte offset to a line/column position (0-based).
    ///
    /// Columns are measured in UTF-16 code units, matching the LSP specification.
    /// For byte-based columns (internal use), see [`line_col_bytes`](Self::line_col_bytes).
    ///
    /// # Resilience to stale offsets
    ///
    /// LSP code paths can hand this function a byte offset that was computed
    /// against an older revision of the source — for example, a Salsa-cached
    /// diagnostic span that survived a content edit. Rather than panicking,
    /// we clamp the offset to the end of the source and snap to the nearest
    /// preceding char boundary. The returned position is "the closest valid
    /// position to where you asked", which is the right answer for downstream
    /// LSP position conversion.
    ///
    /// A `tracing::warn!` is emitted whenever clamping or snapping occurs,
    /// because it indicates a bug somewhere upstream (the offsets *should*
    /// always be valid for the source). The warn lets us notice the bug
    /// without crashing the server.
    #[must_use]
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let safe_offset = self.clamp_offset_to_source(offset);
        let (line, byte_col) = self.line_col_bytes(safe_offset);
        let line_start = self.line_starts[line];
        let line_text = &self.source[line_start..line_start + byte_col];
        let utf16_col: usize = line_text.chars().map(char::len_utf16).sum();
        (line, utf16_col)
    }

    /// Clamp a byte offset into a value that is guaranteed to be in-bounds and
    /// on a char boundary of `self.source`.
    ///
    /// Logs a warning if the input was already invalid, since that points to
    /// a bug in whichever upstream code produced the offset (typically a
    /// stale diagnostic span computed against an older source revision).
    fn clamp_offset_to_source(&self, offset: usize) -> usize {
        let len = self.source.len();
        if offset > len {
            tracing::warn!(
                offset,
                source_len = len,
                "LineIndex::line_col offset is past end of source — clamping. \
                 This usually means a diagnostic span was computed against an \
                 older revision of the file."
            );
            return len;
        }
        if !self.source.is_char_boundary(offset) {
            // Walk backwards to the nearest char boundary. This always
            // terminates because byte 0 is always a char boundary.
            let mut snapped = offset;
            while !self.source.is_char_boundary(snapped) {
                snapped -= 1;
            }
            tracing::warn!(
                offset,
                snapped,
                "LineIndex::line_col offset landed mid-character — snapping back to char boundary. \
                 This usually means a diagnostic span was computed against an older revision of the file."
            );
            return snapped;
        }
        offset
    }

    /// Convert a byte offset to a line/column position with byte-based columns
    ///
    /// Used internally for byte offset arithmetic. Most callers should use
    /// [`line_col`](Self::line_col) which returns UTF-16 columns.
    #[must_use]
    fn line_col_bytes(&self, offset: usize) -> (usize, usize) {
        let line = self
            .line_starts
            .binary_search(&offset)
            .unwrap_or_else(|i| i.saturating_sub(1));

        let col = offset - self.line_starts[line];
        (line, col)
    }

    /// Convert a line number and UTF-16 column offset to a byte offset
    ///
    /// Used to convert LSP positions (which use UTF-16 code units) to byte
    /// offsets for internal CST operations.
    #[must_use]
    pub fn utf16_to_offset(&self, line: usize, utf16_col: u32) -> Option<usize> {
        let line_start = self.line_start(line)?;
        let line_end = self.line_start(line + 1).unwrap_or(self.source.len());
        let line_text = &self.source[line_start..line_end];

        let mut byte_offset = 0;
        let mut utf16_count = 0u32;
        for c in line_text.chars() {
            if utf16_count >= utf16_col {
                break;
            }
            utf16_count += c.len_utf16() as u32;
            byte_offset += c.len_utf8();
        }

        Some(line_start + byte_offset)
    }

    /// Get the byte offset of the start of a line
    #[must_use]
    pub fn line_start(&self, line: usize) -> Option<usize> {
        self.line_starts.get(line).copied()
    }

    /// Get the number of lines
    #[must_use]
    pub const fn line_count(&self) -> usize {
        self.line_starts.len()
    }
}

/// Compute line index for a file (for position conversions)
#[salsa::tracked(returns(clone))]
pub fn line_index(db: &dyn GraphQLSyntaxDatabase, content: FileContent) -> Arc<LineIndex> {
    Arc::new(LineIndex::new(&content.text(db)))
}

/// The salsa database trait for syntax queries
#[salsa::db]
pub trait GraphQLSyntaxDatabase: salsa::Database {
    /// Get the extract configuration for TypeScript/JavaScript extraction
    /// Returns None by default, which means use `ExtractConfig::default()`
    /// Implementations can override to provide custom configuration
    #[cfg(feature = "extract")]
    fn extract_config(&self) -> Option<Arc<graphql_extract::ExtractConfig>> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escaped_backticks_are_local_to_each_template() {
        let text = r#"gql`"\`a\`"`; gql`"\`b\`" type Query { hello: String }`;"#;
        let index = LineIndex::new(text);
        let block = text.find(r#""\`b"#).unwrap();
        let description = r#""`b`""#;
        let end = index.host_offset(block, description.len());
        assert_eq!(
            &text[block..end],
            index.host_replacement(block, description)
        );
        assert_eq!(index.host_offset(0, end), end);
        assert_eq!(index.host_replacement(0, description), description);
    }

    #[test]
    fn test_line_index_new() {
        let text = "line 1\nline 2\nline 3";
        let index = LineIndex::new(text);

        assert_eq!(index.line_count(), 3);
        assert_eq!(index.line_start(0), Some(0));
        assert_eq!(index.line_start(1), Some(7));
        assert_eq!(index.line_start(2), Some(14));
    }

    #[test]
    fn test_line_index_line_col() {
        let text = "line 1\nline 2\nline 3";
        let index = LineIndex::new(text);

        assert_eq!(index.line_col(0), (0, 0));
        assert_eq!(index.line_col(5), (0, 5));
        assert_eq!(index.line_col(7), (1, 0));
        assert_eq!(index.line_col(10), (1, 3));
        assert_eq!(index.line_col(14), (2, 0));
    }

    #[test]
    fn test_parse_graphql() {
        let content = "type User { id: ID! }";
        let parse = parse_graphql(content, parse_ast(content, "test.graphql").document);

        assert!(!parse.has_errors());
        assert_eq!(parse.document_count(), 1);

        let docs: Vec<_> = parse.documents().collect();
        assert_eq!(docs[0].tree.document().definitions().count(), 1);
        assert_eq!(docs[0].line_offset, 0);
        assert_eq!(docs[0].source, content);
    }

    #[test]
    fn test_parse_graphql_with_error() {
        let content = "type User {";
        let parse = parse_graphql(content, parse_ast(content, "test.graphql").document);

        assert!(parse.has_errors());
    }

    #[test]
    fn test_line_index_empty() {
        let index = LineIndex::new("");
        assert_eq!(index.line_count(), 1);
        assert_eq!(index.line_col(0), (0, 0));
    }

    #[test]
    fn test_line_index_single_line() {
        let index = LineIndex::new("hello");
        assert_eq!(index.line_count(), 1);
        assert_eq!(index.line_col(0), (0, 0));
        assert_eq!(index.line_col(3), (0, 3));
    }

    /// Regression test for the panic that crashed the LSP during rapid edits.
    ///
    /// `line_col` used to `assert!(offset <= self.source.len())`. When a
    /// Salsa-cached lint diagnostic span survived a content edit and was then
    /// converted via a freshly-built `LineIndex`, the cached offset could
    /// point past the end of the new (shorter) source, panicking the
    /// `spawn_blocking` worker. The host would then either deadlock (old
    /// `RwLock` architecture) or just lose the request (new architecture).
    ///
    /// Defensive behavior: clamp the offset to the end of the source and
    /// return the position there, plus a `tracing::warn!` so the upstream
    /// bug remains visible.
    #[test]
    fn test_line_col_offset_past_end_does_not_panic() {
        let text = "type Query {\n  hello: String\n}";
        let index = LineIndex::new(text);
        let len = text.len();

        // Exactly at the end is valid (returns the end position).
        let end_pos = index.line_col(len);
        assert_eq!(end_pos, (2, 1));

        // One past the end clamps to the end position.
        assert_eq!(index.line_col(len + 1), end_pos);

        // Way past the end (simulating a stale offset from a much-larger
        // previous revision) also clamps.
        assert_eq!(index.line_col(len + 100), end_pos);
        assert_eq!(index.line_col(usize::MAX / 2), end_pos);
    }

    /// Regression test: an offset landing mid-character must not panic.
    ///
    /// Without the snap-to-boundary defensive code, slicing
    /// `&source[line_start..line_start + byte_col]` panics with "byte index N
    /// is not a char boundary" when the offset (e.g., from a stale diagnostic)
    /// happens to fall inside a multi-byte UTF-8 sequence.
    #[test]
    fn test_line_col_mid_character_offset_does_not_panic() {
        // 🚀 is 4 bytes (F0 9F 9A 80) starting at byte index 0.
        let text = "\u{1F680}xy";
        let index = LineIndex::new(text);

        // Offset 0 is the start of the rocket — fine.
        assert_eq!(index.line_col(0), (0, 0));

        // Offsets 1, 2, 3 land *inside* the rocket's UTF-8 bytes. Without
        // snap-to-boundary, slicing the source there panics. With the
        // defensive snap, all three return (0, 0) — the position of the
        // nearest preceding char boundary.
        assert_eq!(index.line_col(1), (0, 0));
        assert_eq!(index.line_col(2), (0, 0));
        assert_eq!(index.line_col(3), (0, 0));

        // Offset 4 is the start of 'x' — fine, returns (0, 2) because the
        // rocket is 2 UTF-16 code units.
        assert_eq!(index.line_col(4), (0, 2));
    }

    #[test]
    fn test_line_col_with_emoji() {
        // 🚀 is 4 bytes in UTF-8, 2 code units in UTF-16
        let text = "# \u{1F680} Launch\nquery";
        let index = LineIndex::new(text);

        // Byte offset 7 = 'L' in "Launch"
        // UTF-16 col: '#'(1) + ' '(1) + 🚀(2) + ' '(1) = 5
        assert_eq!(index.line_col(7), (0, 5));

        // Byte offset 0 = '#'
        assert_eq!(index.line_col(0), (0, 0));

        // Second line (after \n)
        let line1_start = text.find('\n').unwrap() + 1;
        assert_eq!(index.line_col(line1_start), (1, 0));
    }

    #[test]
    fn test_line_col_with_cjk() {
        // CJK chars: 3 bytes in UTF-8, 1 code unit in UTF-16
        let text = "# \u{7528}\u{6237}\u{67E5}\u{8BE2}\nquery";
        let index = LineIndex::new(text);

        // Byte offset 5 = start of '户'
        // UTF-16 col: '#'(1) + ' '(1) + 用(1) = 3
        assert_eq!(index.line_col(5), (0, 3));
    }

    #[test]
    fn test_utf16_to_offset_with_emoji() {
        let text = "# \u{1F680} Launch\nquery";
        let index = LineIndex::new(text);

        // UTF-16 col 5 on line 0 = byte offset 7
        assert_eq!(index.utf16_to_offset(0, 5), Some(7));
        // UTF-16 col 0 on line 0 = byte offset 0
        assert_eq!(index.utf16_to_offset(0, 0), Some(0));
        // UTF-16 col 0 on line 1
        let line1_start = text.find('\n').unwrap() + 1;
        assert_eq!(index.utf16_to_offset(1, 0), Some(line1_start));
    }

    #[test]
    fn test_utf16_to_offset_with_cjk() {
        let text = "# \u{7528}\u{6237}\u{67E5}\u{8BE2}\nquery";
        let index = LineIndex::new(text);

        // UTF-16 col 3 on line 0 = byte offset 5
        assert_eq!(index.utf16_to_offset(0, 3), Some(5));
    }

    #[test]
    fn test_line_col_ascii_same_as_byte() {
        let text = "query {\n  user\n}";
        let index = LineIndex::new(text);

        // For ASCII, UTF-16 and byte columns are identical
        assert_eq!(index.line_col(0), (0, 0));
        assert_eq!(index.line_col(5), (0, 5));
        assert_eq!(index.utf16_to_offset(0, 5), Some(5));
        assert_eq!(index.utf16_to_offset(1, 2), Some(10));
    }

    #[test]
    fn test_content_has_schema_definitions_true() {
        let schema_content = "type User { id: ID! }";
        assert!(content_has_schema_definitions(schema_content));

        let interface_content = "interface Node { id: ID! }";
        assert!(content_has_schema_definitions(interface_content));

        let enum_content = "enum Status { ACTIVE INACTIVE }";
        assert!(content_has_schema_definitions(enum_content));
    }

    #[test]
    fn test_content_has_schema_definitions_false() {
        let query_content = "query GetUser { user { id } }";
        assert!(!content_has_schema_definitions(query_content));

        let fragment_content = "fragment UserFields on User { id name }";
        assert!(!content_has_schema_definitions(fragment_content));

        let mutation_content = "mutation UpdateUser { updateUser { id } }";
        assert!(!content_has_schema_definitions(mutation_content));
    }

    #[test]
    fn test_content_has_schema_definitions_mixed() {
        let mixed_content = "type User { id: ID! }\nquery GetUser { user { id } }";
        assert!(content_has_schema_definitions(mixed_content));
    }

    #[test]
    fn test_content_has_executable_definitions_true() {
        let query_content = "query GetUser { user { id } }";
        assert!(content_has_executable_definitions(query_content));

        let fragment_content = "fragment UserFields on User { id name }";
        assert!(content_has_executable_definitions(fragment_content));

        let mutation_content = "mutation UpdateUser { updateUser { id } }";
        assert!(content_has_executable_definitions(mutation_content));

        let subscription_content = "subscription OnUserChange { userChanged { id } }";
        assert!(content_has_executable_definitions(subscription_content));
    }

    #[test]
    fn test_content_has_executable_definitions_false() {
        let schema_content = "type User { id: ID! }";
        assert!(!content_has_executable_definitions(schema_content));

        let interface_content = "interface Node { id: ID! }";
        assert!(!content_has_executable_definitions(interface_content));

        let enum_content = "enum Status { ACTIVE INACTIVE }";
        assert!(!content_has_executable_definitions(enum_content));
    }

    #[test]
    fn test_content_has_executable_definitions_mixed() {
        // Mixed files have both schema and executable definitions
        let mixed_content = "type User { id: ID! }\nquery GetUser { user { id } }";
        assert!(content_has_executable_definitions(mixed_content));
    }

    #[test]
    fn test_validate_content_matches_kind_schema_valid() {
        // Schema file with only schema definitions - valid
        let content = "type User { id: ID! }\ninterface Node { id: ID! }";
        assert!(validate_content_matches_kind(content, DocumentKind::Schema).is_none());
    }

    #[test]
    fn test_validate_content_matches_kind_schema_invalid() {
        // Schema file with executable definitions - invalid
        let content = "type User { id: ID! }\nquery GetUser { user { id } }";
        let mismatch = validate_content_matches_kind(content, DocumentKind::Schema);
        assert!(mismatch.is_some());

        let mismatch = mismatch.unwrap();
        match &mismatch {
            ContentMismatch::ExpectedSchemaFoundExecutable { definitions } => {
                assert!(definitions.iter().any(|d| d.contains("GetUser")));
            }
            ContentMismatch::ExpectedExecutableFoundSchema { .. } => {
                panic!("Expected ExpectedSchemaFoundExecutable")
            }
        }
        // Check message generation
        assert!(mismatch.message().contains("GetUser"));
    }

    #[test]
    fn test_validate_content_matches_kind_executable_valid() {
        // Executable file with only operations and fragments - valid
        let content = "query GetUser { user { id } }\nfragment UserFields on User { id }";
        assert!(validate_content_matches_kind(content, DocumentKind::Executable).is_none());
    }

    #[test]
    fn test_validate_content_matches_kind_executable_invalid() {
        // Executable file with schema definitions - invalid
        let content = "query GetUser { user { id } }\ntype User { id: ID! }";
        let mismatch = validate_content_matches_kind(content, DocumentKind::Executable);
        assert!(mismatch.is_some());

        let mismatch = mismatch.unwrap();
        match &mismatch {
            ContentMismatch::ExpectedExecutableFoundSchema { definitions } => {
                assert!(definitions.iter().any(|d| d.contains("User")));
            }
            ContentMismatch::ExpectedSchemaFoundExecutable { .. } => {
                panic!("Expected ExpectedExecutableFoundSchema")
            }
        }
        // Check message generation
        assert!(mismatch.message().contains("type User"));
    }

    #[test]
    fn test_validate_content_matches_kind_empty() {
        // Empty content is valid for any kind
        assert!(validate_content_matches_kind("", DocumentKind::Schema).is_none());
        assert!(validate_content_matches_kind("", DocumentKind::Executable).is_none());
    }

    #[test]
    fn test_validate_content_matches_kind_only_comments() {
        // Content with only comments is valid for any kind
        let content = "# This is a comment\n# Another comment";
        assert!(validate_content_matches_kind(content, DocumentKind::Schema).is_none());
        assert!(validate_content_matches_kind(content, DocumentKind::Executable).is_none());
    }

    #[test]
    fn test_validate_content_anonymous_operation() {
        // Anonymous operations should be detected
        let content = "{ user { id } }";
        let mismatch = validate_content_matches_kind(content, DocumentKind::Schema);
        assert!(mismatch.is_some());

        match mismatch.unwrap() {
            ContentMismatch::ExpectedSchemaFoundExecutable { definitions } => {
                assert!(definitions.iter().any(|d| d.contains("anonymous")));
            }
            ContentMismatch::ExpectedExecutableFoundSchema { .. } => {
                panic!("Expected ExpectedSchemaFoundExecutable")
            }
        }
    }

    #[test]
    fn test_determine_file_kind_typescript() {
        let content = "const query = gql`query { user { id } }`;";
        assert_eq!(
            determine_file_kind_from_content("file.ts", content),
            (Language::TypeScript, DocumentKind::Executable)
        );
        assert_eq!(
            determine_file_kind_from_content("file.tsx", content),
            (Language::TypeScript, DocumentKind::Executable)
        );
    }

    #[test]
    fn test_determine_file_kind_javascript() {
        let content = "const query = gql`query { user { id } }`;";
        assert_eq!(
            determine_file_kind_from_content("file.js", content),
            (Language::JavaScript, DocumentKind::Executable)
        );
        assert_eq!(
            determine_file_kind_from_content("file.jsx", content),
            (Language::JavaScript, DocumentKind::Executable)
        );
    }

    #[test]
    fn test_determine_file_kind_schema() {
        let content = "type User { id: ID! }";
        assert_eq!(
            determine_file_kind_from_content("schema.graphql", content),
            (Language::GraphQL, DocumentKind::Schema)
        );
    }

    #[test]
    fn test_determine_file_kind_executable() {
        let content = "query GetUser { user { id } }";
        assert_eq!(
            determine_file_kind_from_content("query.graphql", content),
            (Language::GraphQL, DocumentKind::Executable)
        );
    }

    #[test]
    fn test_apollo_parser_error_info() {
        let content = "type User {"; // Invalid GraphQL
        let parser = apollo_parser::Parser::new(content);
        let tree = parser.parse();
        assert!(tree.errors().next().is_some());
    }

    #[test]
    fn test_documents_iterator_pure_graphql() {
        let content = "type User { id: ID! }\ntype Post { id: ID! }";
        let parse = parse_graphql(content, parse_ast(content, "test.graphql").document);

        let docs: Vec<_> = parse.documents().collect();
        assert_eq!(docs.len(), 1);

        let doc = &docs[0];
        assert_eq!(doc.line_offset, 0);
        assert_eq!(doc.column_offset, 0);
        assert_eq!(doc.source, content);
        assert_eq!(doc.tree.document().definitions().count(), 2);
    }

    #[test]
    fn test_documents_iterator_with_blocks() {
        let parse = Parse {
            blocks: vec![
                ExtractedBlock {
                    source: Arc::from("query Q1 { user { id } }"),
                    tree: Arc::new(apollo_parser::Parser::new("query Q1 { user { id } }").parse()),
                    ast: Arc::new(
                        apollo_compiler::ast::Document::parse("query Q1 { user { id } }", "test")
                            .unwrap(),
                    ),
                    offset: 100,
                    line: 5,
                    character: 10,
                    declaration_range: None,
                },
                ExtractedBlock {
                    source: Arc::from("query Q2 { post { id } }"),
                    tree: Arc::new(apollo_parser::Parser::new("query Q2 { post { id } }").parse()),
                    ast: Arc::new(
                        apollo_compiler::ast::Document::parse("query Q2 { post { id } }", "test")
                            .unwrap(),
                    ),
                    offset: 200,
                    line: 10,
                    character: 15,
                    declaration_range: None,
                },
            ],
            errors: vec![],
        };

        let docs: Vec<_> = parse.documents().collect();
        assert_eq!(docs.len(), 2);

        assert_eq!(docs[0].line_offset, 5);
        assert_eq!(docs[0].column_offset, 10);
        assert_eq!(docs[0].source, "query Q1 { user { id } }");

        assert_eq!(docs[1].line_offset, 10);
        assert_eq!(docs[1].column_offset, 15);
        assert_eq!(docs[1].source, "query Q2 { post { id } }");
    }

    #[test]
    fn test_documents_iterator_single_block() {
        let content = "type User { id: ID! }";
        let parse = parse_graphql(content, parse_ast(content, "test.graphql").document);

        assert_eq!(parse.document_count(), 1);
        assert!(!parse.is_empty());

        let docs: Vec<_> = parse.documents().collect();
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].line_offset, 0);
        assert_eq!(docs[0].source, content);
    }

    #[test]
    fn test_empty_ts_file_no_graphql() {
        // Simulates a TS file with no gql tags
        let parse = Parse {
            blocks: vec![],
            errors: vec![],
        };

        assert!(parse.is_empty());
        assert_eq!(parse.document_count(), 0);
        assert_eq!(parse.documents().count(), 0);
    }
}
