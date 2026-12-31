use graphql_ide::{
    AnalysisHost, DiagnosticSeverity, DiscoveredFile, DocumentKind, FilePath, Language,
};
use std::time::Instant;

const EDIT_PAIRS: u32 = 500;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut host = AnalysisHost::new();
    host.add_file(
        &FilePath::new("schema.graphql"),
        &std::fs::read_to_string("schema.graphql")?,
        Language::GraphQL,
        DocumentKind::Schema,
    );
    let queries: std::num::NonZeroUsize = std::env::args()
        .nth(1)
        .ok_or("expected a query count")?
        .parse()?;
    let mut documents = Vec::with_capacity(queries.get());
    for i in 0..queries.get() {
        let name = format!("operations/lookup{i}.graphql");
        documents.push(DiscoveredFile {
            content: std::fs::read_to_string(&name)?,
            path: FilePath::new(name),
            language: Language::GraphQL,
            document_kind: DocumentKind::Executable,
        });
    }
    host.add_discovered_files(&documents);

    let file = &documents[0].path;
    let valid = &documents[0].content;
    let invalid = valid.replace("oldName", "oldNam");
    let mut edit = |text: &str| {
        let (is_new, snapshot) =
            host.update_file_and_snapshot(file, text, Language::GraphQL, DocumentKind::Executable);
        assert!(!is_new);
        snapshot.diagnostics(file)
    };

    let expected = edit(&invalid);
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].severity, DiagnosticSeverity::Error);
    assert_eq!(expected[0].code.as_deref(), Some("fields-on-correct-type"));
    assert!(expected[0].message.contains("oldNam"));
    assert!(edit(valid).is_empty());

    let start = Instant::now();
    for _ in 0..EDIT_PAIRS {
        assert_eq!(edit(&invalid), expected);
        assert!(edit(valid).is_empty());
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / f64::from(EDIT_PAIRS * 2);
    println!("{ms}");
    println!("{}", EDIT_PAIRS * 2);
    println!("{:?}", expected[0]);
    Ok(())
}
