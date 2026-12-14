use super::chapters::split_chapter_slices;
use super::*;
use std::io::Write;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn temp_docx(document: &str, core: &str) -> std::path::PathBuf {
    temp_docx_with(document, core, &[])
}

fn temp_docx_with(document: &str, core: &str, extra: &[(&str, &str)]) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("ripple-docx-{}.docx", Uuid::new_v4()));
    let file = File::create(&path).expect("create docx");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let entries = [("word/document.xml", document), ("docProps/core.xml", core)]
        .into_iter()
        .chain(extra.iter().copied());

    for (name, content) in entries {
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
        .any(|warning| warning.contains("图形对象")));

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

#[test]
fn resolves_heading_style_from_based_on() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:pStyle w:val="CustomChapter"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文</w:t></w:r></w:p>
  </w:body>
</w:document>"#;
    let styles = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:styleId="1"><w:name w:val="heading 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style>
  <w:style w:type="paragraph" w:styleId="CustomChapter"><w:basedOn w:val="1"/></w:style>
</w:styles>"#;

    let path = temp_docx_with(
        document,
        "<cp:coreProperties/>",
        &[("word/styles.xml", styles)],
    );
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].title, "第一章");

    let _ = std::fs::remove_file(path);
}

#[test]
fn falls_back_to_heading_two_chapters() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文一</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>第二章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文二</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[1].title, "第二章");

    let _ = std::fs::remove_file(path);
}

#[test]
fn warns_about_footnotes_comments_and_embedded_content() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:r><w:t>正文</w:t></w:r>
      <w:r><w:footnoteReference w:id="1"/></w:r>
      <w:r><w:commentReference w:id="2"/></w:r>
      <w:altChunk r:id="rId9"/>
      <w:object/>
    </w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("脚注")));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("批注")));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("altChunk")));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("OLE")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn converts_tables_to_markdown() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:tbl>
      <w:tr>
        <w:tc><w:p><w:r><w:t>表头 A</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>表头 B</w:t></w:r></w:p></w:tc>
      </w:tr>
      <w:tr>
        <w:tc><w:p><w:r><w:t>单元 1</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>单元 2</w:t></w:r></w:p></w:tc>
      </w:tr>
    </w:tbl>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(
        parsed.chapters[0].markdown,
        "| 表头 A | 表头 B |\n| --- | --- |\n| 单元 1 | 单元 2 |"
    );

    let _ = std::fs::remove_file(path);
}

#[test]
fn warns_about_merged_table_cells() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:tbl>
      <w:tr>
        <w:tc><w:tcPr><w:gridSpan w:val="2"/></w:tcPr><w:p><w:r><w:t>跨列</w:t></w:r></w:p></w:tc>
      </w:tr>
      <w:tr>
        <w:tc><w:p><w:r><w:t>A</w:t></w:r></w:p></w:tc>
        <w:tc><w:p><w:r><w:t>B</w:t></w:r></w:p></w:tc>
      </w:tr>
    </w:tbl>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("合并单元格")));
    assert!(parsed.chapters[0].markdown.contains("| 跨列 |"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn skips_toc_fields() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:fldSimple w:instr=" TOC \o 1-3 "><w:r><w:t>目录甲</w:t></w:r></w:fldSimple></w:p>
    <w:p>
      <w:r><w:fldChar w:fldCharType="begin"/></w:r>
      <w:r><w:instrText> TOC \o 1-3 </w:instrText></w:r>
      <w:r><w:fldChar w:fldCharType="separate"/></w:r>
      <w:r><w:t>目录乙</w:t></w:r>
      <w:r><w:fldChar w:fldCharType="end"/></w:r>
    </w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[0].markdown, "正文");
    assert!(!parsed.chapters[0].markdown.contains("目录"));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("目录")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn skips_textbox_without_losing_outer_paragraph() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:r><w:t>外层前</w:t></w:r>
      <w:r><w:drawing><w:txbxContent><w:p><w:r><w:t>框内文字</w:t></w:r></w:p></w:txbxContent></w:drawing></w:r>
      <w:r><w:t>外层后</w:t></w:r>
    </w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].markdown, "外层前外层后");
    assert!(!parsed.chapters[0].markdown.contains("框内文字"));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("文本框")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn warns_about_unsupported_inline_and_paragraph_formatting() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:pPr><w:jc w:val="center"/><w:ind w:firstLine="420"/></w:pPr>
      <w:r><w:rPr><w:u w:val="single"/><w:vertAlign w:val="superscript"/><w:color w:val="FF0000"/></w:rPr><w:t>格式</w:t></w:r>
    </w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("行内格式")));
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("段落格式")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn splits_volume_and_chapter_headings() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>第一卷</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文一</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>第二章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文二</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>第二卷</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading2"/></w:pPr><w:r><w:t>第三章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文三</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 3);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[0].volume_title.as_deref(), Some("第一卷"));
    assert_eq!(parsed.chapters[0].markdown, "正文一");
    assert_eq!(parsed.chapters[1].title, "第二章");
    assert_eq!(parsed.chapters[1].volume_title.as_deref(), Some("第一卷"));
    assert_eq!(parsed.chapters[2].title, "第三章");
    assert_eq!(parsed.chapters[2].volume_title.as_deref(), Some("第二卷"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn keeps_heading_only_chapters() {
    let paragraphs = vec![
        DocxParagraph {
            text: "第一卷".to_string(),
            outline_level: Some(0),
            ..DocxParagraph::default()
        },
        DocxParagraph {
            text: "第一章".to_string(),
            outline_level: Some(0),
            ..DocxParagraph::default()
        },
        DocxParagraph {
            text: "正文".to_string(),
            ..DocxParagraph::default()
        },
    ];

    let (slices, _, truncated) = split_chapter_slices(&paragraphs);

    assert!(!truncated);
    assert_eq!(slices.len(), 2);
    assert_eq!(slices[0].title, "第一卷");
    assert!(slices[0].body.is_empty());
    assert_eq!(slices[1].title, "第一章");
    assert_eq!(
        paragraphs[slices[1].body.clone()]
            .iter()
            .map(|paragraph| paragraph.text.as_str())
            .collect::<Vec<_>>(),
        vec!["正文"]
    );
}

#[test]
fn reports_chapter_truncation() {
    let paragraphs: Vec<DocxParagraph> = (0..MAX_CHAPTERS + 1)
        .map(|index| DocxParagraph {
            text: format!("第{index}章"),
            outline_level: Some(0),
            ..DocxParagraph::default()
        })
        .collect();

    let (slices, _, truncated) = split_chapter_slices(&paragraphs);

    assert!(truncated);
    assert_eq!(slices.len(), MAX_CHAPTERS);
}

#[test]
fn parses_real_word_sample() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/fixtures/docx/word-sample.docx");
    let parsed = parse_docx(&path).expect("parse real Word sample");

    assert_eq!(parsed.title, "真实 Word 样本");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "前言");
    assert_eq!(parsed.chapters[0].markdown, "前言段落");
    assert_eq!(parsed.chapters[1].title, "第一章");

    let body = &parsed.chapters[1].markdown;
    assert!(body.contains("普通正文"));
    assert!(body.contains("**加粗**"));
    assert!(body.contains("1. 第一项"));
    assert!(body.contains("1. 第二项"));
    assert!(
        body.contains("[链接文本](https://example.com"),
        "actual body: {body}"
    );
}

#[test]
fn preserves_front_matter_and_uses_title_style() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:pStyle w:val="Title"/></w:pPr><w:r><w:t>书名</w:t></w:r></w:p>
    <w:p><w:r><w:t>作者手记</w:t></w:r></w:p>
    <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文一</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.title, "书名");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "前言");
    assert_eq!(parsed.chapters[0].markdown, "作者手记");
    assert_eq!(parsed.chapters[1].title, "第一章");
    assert_eq!(parsed.chapters[1].markdown, "正文一");
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("前言")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn respects_disabled_format_toggles() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:r><w:rPr><w:b w:val="0"/><w:i w:val="off"/><w:strike w:val="false"/></w:rPr><w:t>普通</w:t></w:r>
      <w:r><w:rPr><w:b/><w:i/><w:strike/></w:rPr><w:t>强调</w:t></w:r>
    </w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].markdown, "普通***~~强调~~***");

    let _ = std::fs::remove_file(path);
}

#[test]
fn fails_on_malformed_document_xml() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>未闭合"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let error = parse_docx(&path).expect_err("must fail");

    assert!(error.to_string().contains("word/document.xml"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn ignores_foreign_namespace_text() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
  xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
  <w:body>
    <w:p>
      <w:r><w:t>正文</w:t></w:r>
      <m:r><m:t>公式</m:t></m:r>
    </w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(parsed.chapters[0].markdown, "正文");
    assert!(!parsed.chapters[0].markdown.contains("公式"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn imports_images_as_placeholders() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
  xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"
  xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
  xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
  xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
  <w:body>
    <w:p><w:r><w:drawing><wp:inline><wp:extent cx="100" cy="100"/><wp:docPr id="1" name="图" descr="示意图"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="1" name="image1.png"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rId5"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr/></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>
  </w:body>
</w:document>"#;
    let relationships = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/>
</Relationships>"#;

    let path = temp_docx_with(
        document,
        "<cp:coreProperties/>",
        &[("word/_rels/document.xml.rels", relationships)],
    );
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert!(parsed.chapters[0]
        .markdown
        .contains("![示意图](attachments/__docx_import__/rId5.png)"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn warns_about_graphics_without_image_relationship() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>正文</w:t></w:r><w:r><w:drawing/></w:r></w:p>
  </w:body>
</w:document>"#;

    let path = temp_docx(document, "<cp:coreProperties/>");
    let parsed = parse_docx(&path).expect("parse docx");

    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("图形对象")));

    let _ = std::fs::remove_file(path);
}

#[test]
fn imports_ordered_and_bullet_lists_from_numbering() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>第一项</w:t></w:r></w:p>
    <w:p><w:pPr><w:ind w:left="420"/></w:pPr><w:r><w:t>续段</w:t></w:r></w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="2"/></w:numPr></w:pPr><w:r><w:t>第二项</w:t></w:r></w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>项目</w:t></w:r></w:p>
    <w:p><w:pPr><w:numPr><w:ilvl w:val="1"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>子项目</w:t></w:r></w:p>
  </w:body>
</w:document>"#;
    let numbering = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="bullet"/></w:lvl><w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/></w:lvl></w:abstractNum>
  <w:abstractNum w:abstractNumId="1"><w:lvl w:ilvl="0"><w:start w:val="5"/><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum>
  <w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>
  <w:num w:numId="2"><w:abstractNumId w:val="1"/></w:num>
</w:numbering>"#;

    let path = temp_docx_with(
        document,
        "<cp:coreProperties/>",
        &[("word/numbering.xml", numbering)],
    );
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(parsed.chapters.len(), 1);
    assert_eq!(
        parsed.chapters[0].markdown,
        "5. 第一项\n    续段\n5. 第二项\n\n- 项目\n    - 子项目"
    );

    let _ = std::fs::remove_file(path);
}

#[test]
fn imports_external_hyperlinks_and_degrades_unsafe_links() {
    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
  xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p>
      <w:hyperlink r:id="rId1"><w:r><w:t>安全</w:t></w:r></w:hyperlink>
      <w:r><w:t>与</w:t></w:r>
      <w:hyperlink r:id="rId2"><w:r><w:t>危险</w:t></w:r></w:hyperlink>
    </w:p>
  </w:body>
</w:document>"#;
    let relationships = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://example.com/a(b)" TargetMode="External"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="javascript:alert(1)" TargetMode="External"/>
</Relationships>"#;

    let path = temp_docx_with(
        document,
        "<cp:coreProperties/>",
        &[("word/_rels/document.xml.rels", relationships)],
    );
    let parsed = parse_docx(&path).expect("parse docx");

    assert_eq!(
        parsed.chapters[0].markdown,
        "[安全](https://example.com/a%28b%29)与危险"
    );
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("协议不受支持")));

    let _ = std::fs::remove_file(path);
}
