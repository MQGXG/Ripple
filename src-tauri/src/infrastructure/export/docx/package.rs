//! DOCX 包结构：Content Types、关系文件、核心属性、正文与媒体。

use std::io::{Cursor, Write};

use chrono::{SecondsFormat, Utc};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::domain::document_render::RenderDocument;
use crate::error::AppError;

use super::{xml, DocxOptions, RenderContext};

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Default Extension="png" ContentType="image/png"/>
  <Default Extension="jpg" ContentType="image/jpeg"/>
  <Default Extension="jpeg" ContentType="image/jpeg"/>
  <Default Extension="gif" ContentType="image/gif"/>
  <Default Extension="webp" ContentType="image/webp"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
  <Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
  <Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
  <Override PartName="/docProps/app.xml" ContentType="application/vnd.openxmlformats-officedocument.extended-properties+xml"/>
</Types>
"#;

const ROOT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
  <Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
  <Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties" Target="docProps/app.xml"/>
</Relationships>
"#;

const APP_PROPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Properties xmlns="http://schemas.openxmlformats.org/officeDocument/2006/extended-properties" xmlns:vt="http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes">
  <Application>Ripple</Application>
  <DocSecurity>0</DocSecurity>
  <ScaleCrop>false</ScaleCrop>
  <SharedDoc>false</SharedDoc>
  <HyperlinksChanged>false</HyperlinksChanged>
</Properties>
"#;

const FOOTER_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:ftr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p></w:ftr>"#;

const HEADER_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:hdr xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:p><w:pPr><w:jc w:val="center"/><w:pBdr><w:bottom w:val="single" w:sz="4" w:space="1" w:color="D0D0D0"/></w:pBdr></w:pPr><w:r><w:t xml:space="preserve">__HEADER_TITLE__</w:t></w:r></w:p></w:hdr>"#;

const SETTINGS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:updateFields w:val="true"/></w:settings>"#;

pub fn build(
    document: &RenderDocument,
    body: &str,
    context: &RenderContext,
    options: DocxOptions,
) -> Result<Vec<u8>, AppError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let header_title = options
        .header_title
        .then_some(document.title.as_deref())
        .flatten()
        .map(str::trim)
        .filter(|value| !value.is_empty());

    write_text(
        &mut writer,
        "[Content_Types].xml",
        &content_types(options),
        deflated,
    )?;
    write_text(&mut writer, "_rels/.rels", ROOT_RELS, deflated)?;
    write_text(
        &mut writer,
        "docProps/core.xml",
        &core_properties(document),
        deflated,
    )?;
    write_text(&mut writer, "docProps/app.xml", APP_PROPS, deflated)?;
    write_text(
        &mut writer,
        "word/document.xml",
        &document_xml(body, options, header_title.is_some()),
        deflated,
    )?;
    write_text(
        &mut writer,
        "word/styles.xml",
        &super::styles::styles_xml(options),
        deflated,
    )?;
    write_text(
        &mut writer,
        "word/numbering.xml",
        &super::numbering::numbering_xml(&context.ordered_lists),
        deflated,
    )?;
    write_text(
        &mut writer,
        "word/_rels/document.xml.rels",
        &document_relationships(context, options, header_title.is_some()),
        deflated,
    )?;

    if let Some(title) = header_title {
        write_text(
            &mut writer,
            "word/header1.xml",
            &header_xml(title),
            deflated,
        )?;
    }

    if options.page_numbers {
        write_text(&mut writer, "word/footer1.xml", FOOTER_XML, deflated)?;
    }

    if options.include_toc {
        write_text(&mut writer, "word/settings.xml", SETTINGS_XML, deflated)?;
    }

    for media in &context.media {
        write_bytes(
            &mut writer,
            &format!("word/media/{}", media.name),
            &media.bytes,
            stored,
        )?;
    }

    let cursor = writer
        .finish()
        .map_err(|error| export_error(format!("写入 DOCX 失败：{error}")))?;

    Ok(cursor.into_inner())
}

fn content_types(options: DocxOptions) -> String {
    let mut extra = String::new();

    if options.page_numbers {
        extra.push_str(r#"  <Override PartName="/word/footer1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footer+xml"/>"#);
        extra.push('\n');
    }

    if options.include_toc {
        extra.push_str(r#"  <Override PartName="/word/settings.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.settings+xml"/>"#);
        extra.push('\n');
    }

    if options.header_title {
        extra.push_str(r#"  <Override PartName="/word/header1.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.header+xml"/>"#);
        extra.push('\n');
    }

    CONTENT_TYPES.replace("</Types>", &format!("{extra}</Types>"))
}

fn document_xml(body: &str, options: DocxOptions, has_header: bool) -> String {
    let header_reference = if has_header {
        r#"<w:headerReference w:type="default" r:id="rIdHeader1"/>"#
    } else {
        ""
    };
    let footer_reference = if options.page_numbers {
        r#"<w:footerReference w:type="default" r:id="rIdFooter1"/>"#
    } else {
        ""
    };
    let margin = options.margin_twips.clamp(720, 2_880);

    format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
<w:body>{body}<w:sectPr>{header_reference}{footer_reference}<w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="{margin}" w:right="{margin}" w:bottom="{margin}" w:left="{margin}" w:header="851" w:footer="992" w:gutter="0"/></w:sectPr></w:body>
</w:document>"#
    )
}

fn document_relationships(
    context: &RenderContext,
    options: DocxOptions,
    has_header: bool,
) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rIdStyles" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
  <Relationship Id="rIdNumbering" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/numbering" Target="numbering.xml"/>"#,
    );

    if has_header {
        xml.push_str(
            r#"<Relationship Id="rIdHeader1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/header" Target="header1.xml"/>"#,
        );
    }

    if options.include_toc {
        xml.push_str(
            r#"<Relationship Id="rIdSettings" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/settings" Target="settings.xml"/>"#,
        );
    }

    if options.page_numbers {
        xml.push_str(
            r#"<Relationship Id="rIdFooter1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/footer" Target="footer1.xml"/>"#,
        );
    }

    for (index, media) in context.media.iter().enumerate() {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdImage{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/{}"/>"#,
            index + 1,
            media.name
        ));
    }

    for (index, url) in context.hyperlinks.iter().enumerate() {
        xml.push_str(&format!(
            r#"<Relationship Id="rIdLink{}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="{}" TargetMode="External"/>"#,
            index + 1,
            super::xml::escape(url)
        ));
    }

    xml.push_str("</Relationships>");
    xml
}

fn header_xml(title: &str) -> String {
    HEADER_TEMPLATE.replace("__HEADER_TITLE__", &xml::escape(title))
}

fn core_properties(document: &RenderDocument) -> String {
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/" xmlns:dcmitype="http://purl.org/dc/dcmitype/" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">"#,
    );

    if let Some(title) = document
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        xml.push_str(&format!("<dc:title>{}</dc:title>", xml::escape(title)));
    }

    if let Some(author) = document
        .author
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        xml.push_str(&format!("<dc:creator>{}</dc:creator>", xml::escape(author)));
    }

    xml.push_str(&format!(
        r#"<cp:lastModifiedBy>Ripple</cp:lastModifiedBy><dcterms:created xsi:type="dcterms:W3CDTF">{now}</dcterms:created><dcterms:modified xsi:type="dcterms:W3CDTF">{now}</dcterms:modified></cp:coreProperties>"#
    ));

    xml
}

fn write_text(
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    content: &str,
    options: SimpleFileOptions,
) -> Result<(), AppError> {
    write_bytes(writer, name, content.as_bytes(), options)
}

fn write_bytes(
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    content: &[u8],
    options: SimpleFileOptions,
) -> Result<(), AppError> {
    writer
        .start_file(name, options)
        .map_err(|error| export_error(format!("写入 DOCX 条目失败：{error}")))?;
    writer
        .write_all(content)
        .map_err(|error| export_error(format!("写入 DOCX 内容失败：{error}")))?;
    Ok(())
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}
