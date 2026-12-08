use super::*;
use std::io::Write;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn temp_docx(document: &str, core: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("ripple-docx-{}.docx", Uuid::new_v4()));
    let file = File::create(&path).expect("create docx");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    for (name, content) in [("word/document.xml", document), ("docProps/core.xml", core)] {
        writer.start_file(name, options).expect("zip entry");
        writer.write_all(content.as_bytes()).expect("write entry");
    }

    writer.finish().expect("finish zip");
    path
}

#[test]
fn parses_docx_headings_formatting_and_warnings() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:pPr><w:pStyle w:val="Heading1"/></w:pPr>
      <w:r><w:t>第一章</w:t></w:r>
    </w:p>
    <w:p>
      <w:r><w:rPr><w:b/></w:rPr><w:t>加粗</w:t></w:r>
      <w:r><w:t>正文</w:t></w:r>
    </w:p>
    <w:p>
      <w:pPr><w:pStyle w:val="Heading1"/></w:pPr>
      <w:r><w:t>第二章</w:t></w:r>
    </w:p>
    <w:p><w:r><w:t>正文二</w:t></w:r></w:p>
    <w:p><w:r><w:drawing/></w:r></w:p>
  </w:body>
</w:document>"#;
    let core = r#"<?xml version="1.0" encoding="UTF-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
  xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>Word 测试</dc:title>
  <dc:creator>作者</dc:creator>
</cp:coreProperties>"#;

    let path = temp_docx(document, core);
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.title, "Word 测试");
    assert_eq!(parsed.authors, vec!["作者".to_string()]);
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[0].markdown, "**加粗**正文");
    assert_eq!(parsed.chapters[1].title, "第二章");
    assert_eq!(parsed.chapters[1].markdown, "正文二");
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("图片")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn falls_back_to_one_chapter_without_headings() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>只有正文</w:t></w:r></w:p>
    <w:p><w:r><w:t>第二段</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].title, "全文");
    assert_eq!(parsed.chapters[0].markdown, "只有正文\n\n第二段");

    let _ = std::fs::remove_file(path);
}
