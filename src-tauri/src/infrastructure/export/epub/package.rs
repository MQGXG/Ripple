//! EPUB 3 包结构：mimetype、container、OPF、导航、章节、样式与图片。

use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::AppError;

use super::xhtml::{escape_attr, escape_text};
use super::{EpubDocument, EpubImage};

const CONTAINER_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>
"#;

pub(super) const STYLE_CSS: &str = r#"body {
  margin: 0 1em;
  line-height: 1.7;
  text-align: justify;
}

h1, h2, h3, h4, h5, h6 {
  line-height: 1.3;
  margin: 1.2em 0 0.6em;
  text-align: left;
}

p {
  margin: 0 0 0.8em;
  text-indent: 2em;
}

blockquote {
  margin: 1em 1.5em;
  font-style: italic;
}

pre {
  white-space: pre-wrap;
  padding: 0.8em;
  border: 1px solid #cccccc;
}

code {
  font-family: monospace;
}

table {
  border-collapse: collapse;
  width: 100%;
  margin: 1em 0;
}

td, th {
  border: 1px solid #bbbbbb;
  padding: 0.4em;
  vertical-align: top;
}

td p {
  text-indent: 0;
}

img {
  max-width: 100%;
  height: auto;
}

figure {
  margin: 1em 0;
}

.align-left { text-align: left; }
.align-center { text-align: center; }
.align-right { text-align: right; }

.align-center img { margin-left: auto; margin-right: auto; }
.align-right img { margin-left: auto; }

.page-break { page-break-after: always; }
"#;

/// 书库导入 DOCX 时使用的阅读样式：标题与段落更紧凑，表格边框更浅。
///
/// 写作区导出继续使用 `STYLE_CSS`，不改动既有观感。
pub(super) const READER_STYLE_CSS: &str = r#"body {
  margin: 0 1em;
  line-height: 1.7;
  text-align: justify;
}

h1, h2, h3, h4, h5, h6 {
  line-height: 1.4;
  margin: 1em 0 0.8em;
  text-align: left;
  font-weight: 600;
}

h1 { font-size: 1.5em; }
h2 { font-size: 1.3em; }
h3 { font-size: 1.15em; }
h4, h5, h6 { font-size: 1em; }

p {
  margin: 0.25em 0;
  text-indent: 1em;
}

blockquote {
  margin: 1em 1.5em;
  font-style: italic;
}

pre {
  white-space: pre-wrap;
  padding: 0.8em;
  border: 1px solid #cccccc;
}

code {
  font-family: monospace;
}

table {
  border-collapse: collapse;
  width: 100%;
  margin: 1em 0;
}

td, th {
  border: 1px solid #d8d8d8;
  padding: 0.3em 0.45em;
  vertical-align: top;
}

td p {
  text-indent: 0;
  margin: 0.15em 0;
}

li p {
  text-indent: 0;
  margin: 0.1em 0;
}

img {
  max-width: 100%;
  height: auto;
}

figure {
  margin: 1em 0;
}

.align-left { text-align: left; }
.align-center { text-align: center; }
.align-right { text-align: right; }

.align-center img { margin-left: auto; margin-right: auto; }
.align-right img { margin-left: auto; }

.page-break { page-break-after: always; }
"#;

pub fn build(
    document: &EpubDocument,
    chapter_files: &[String],
    images: &[EpubImage],
    modified: &str,
    css: &str,
) -> Result<Vec<u8>, AppError> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    // EPUB 规范要求 mimetype 是第一个条目且不压缩。
    write_bytes(&mut writer, "mimetype", b"application/epub+zip", stored)?;
    write_text(
        &mut writer,
        "META-INF/container.xml",
        CONTAINER_XML,
        deflated,
    )?;
    write_text(
        &mut writer,
        "OEBPS/content.opf",
        &content_opf(document, chapter_files.len(), images, modified),
        deflated,
    )?;
    write_text(
        &mut writer,
        "OEBPS/nav.xhtml",
        &navigation(document),
        deflated,
    )?;
    write_text(&mut writer, "OEBPS/style.css", css, deflated)?;

    for (index, chapter) in chapter_files.iter().enumerate() {
        write_text(
            &mut writer,
            &format!("OEBPS/chapter-{:04}.xhtml", index + 1),
            chapter,
            deflated,
        )?;
    }

    for image in images {
        write_bytes(
            &mut writer,
            &format!("OEBPS/images/{}", image.file_name),
            &image.bytes,
            deflated,
        )?;
    }

    let cursor = writer
        .finish()
        .map_err(|error| export_error(format!("写入 EPUB 失败：{error}")))?;

    Ok(cursor.into_inner())
}

fn content_opf(
    document: &EpubDocument,
    chapter_count: usize,
    images: &[EpubImage],
    modified: &str,
) -> String {
    let mut manifest = String::new();
    manifest.push_str(r#"    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#);
    manifest.push('\n');
    manifest.push_str(r#"    <item id="css" href="style.css" media-type="text/css"/>"#);
    manifest.push('\n');

    for index in 1..=chapter_count {
        manifest.push_str(&format!(
            "    <item id=\"chapter-{index}\" href=\"chapter-{index:04}.xhtml\" media-type=\"application/xhtml+xml\"/>\n"
        ));
    }

    for (index, image) in images.iter().enumerate() {
        manifest.push_str(&format!(
            "    <item id=\"image-{}\" href=\"images/{}\" media-type=\"{}\"/>\n",
            index + 1,
            escape_attr(&image.file_name),
            image.media_type,
        ));
    }

    let mut spine = String::new();

    for index in 1..=chapter_count {
        spine.push_str(&format!("    <itemref idref=\"chapter-{index}\"/>\n"));
    }

    let creator = document
        .author
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| format!("    <dc:creator>{}</dc:creator>\n", escape_text(value)))
        .unwrap_or_default();

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"book-id\" xml:lang=\"{language}\">\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         <dc:identifier id=\"book-id\">urn:uuid:{uuid}</dc:identifier>\n\
         <dc:title>{title}</dc:title>\n\
         <dc:language>{language}</dc:language>\n\
         {creator}<meta property=\"dcterms:modified\">{modified}</meta>\n\
         </metadata>\n\
         <manifest>\n{manifest}</manifest>\n\
         <spine>\n{spine}</spine>\n\
         </package>\n",
        language = escape_attr(&document.language),
        uuid = uuid::Uuid::new_v4(),
        title = escape_text(&document.title),
        creator = creator,
        modified = modified,
        manifest = manifest,
        spine = spine,
    )
}

fn navigation(document: &EpubDocument) -> String {
    let mut items = String::new();
    let mut open_volume: Option<String> = None;

    for (index, chapter) in document.chapters.iter().enumerate() {
        let link = format!(
            "<li><a href=\"chapter-{:04}.xhtml\">{}</a></li>\n",
            index + 1,
            escape_text(chapter.title.trim())
        );
        let volume = chapter
            .volume_title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty());

        match volume {
            Some(volume) if open_volume.as_deref() != Some(volume) => {
                if open_volume.is_some() {
                    items.push_str("</ol></li>\n");
                }

                items.push_str(&format!("<li><span>{}</span><ol>\n", escape_text(volume)));
                open_volume = Some(volume.to_string());
                items.push_str(&link);
            }
            Some(_) => items.push_str(&link),
            None => {
                if open_volume.take().is_some() {
                    items.push_str("</ol></li>\n");
                }

                items.push_str(&link);
            }
        }
    }

    if open_volume.is_some() {
        items.push_str("</ol></li>\n");
    }

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"{language}\" lang=\"{language}\">\n\
         <head><meta charset=\"utf-8\"/><title>目录</title></head>\n\
         <body>\n\
         <nav epub:type=\"toc\" id=\"toc\">\n\
         <h1>目录</h1>\n\
         <ol>\n{items}</ol>\n\
         </nav>\n\
         </body>\n\
         </html>\n",
        language = escape_attr(&document.language),
        items = items,
    )
}

fn write_text<W: Write + std::io::Seek>(
    writer: &mut ZipWriter<W>,
    name: &str,
    contents: &str,
    options: SimpleFileOptions,
) -> Result<(), AppError> {
    write_bytes(writer, name, contents.as_bytes(), options)
}

fn write_bytes<W: Write + std::io::Seek>(
    writer: &mut ZipWriter<W>,
    name: &str,
    contents: &[u8],
    options: SimpleFileOptions,
) -> Result<(), AppError> {
    writer
        .start_file(name, options)
        .map_err(|error| export_error(format!("写入 EPUB 条目失败：{error}")))?;
    writer
        .write_all(contents)
        .map_err(|error| export_error(format!("写入 EPUB 内容失败：{error}")))
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}
