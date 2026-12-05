use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::Reader;
use zip::result::ZipError;
use zip::ZipArchive;

use crate::error::AppError;

const MAX_ZIP_ENTRIES: usize = 10_000;
const MAX_TOTAL_UNCOMPRESSED: u64 = 2 * 1024 * 1024 * 1024;
const MAX_XML_BYTES: u64 = 8 * 1024 * 1024;
const MAX_CHAPTERS: usize = 5_000;

#[derive(Debug, Clone, Default)]
pub struct ParsedEpub {
    pub title: String,
    pub authors: Vec<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub publisher: Option<String>,
    pub published_at: Option<String>,
    pub chapters: Vec<ParsedChapter>,
}

#[derive(Debug, Clone)]
pub struct ParsedChapter {
    pub title: String,
    pub href: Option<String>,
    pub level: usize,
}

/// 解析 EPUB 元数据与目录。只读取容器、OPF、导航文件，
/// 不解析正文，也不执行任何脚本。
pub fn parse_epub(path: &Path) -> Result<ParsedEpub, AppError> {
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    ensure_limits(&mut archive)?;

    let container = read_entry(&mut archive, "META-INF/container.xml")?;
    let opf_path = normalize_entry_name(&find_rootfile(&container)?);
    let opf = read_entry(&mut archive, &opf_path)?;
    let package = parse_opf(&opf)?;
    let opf_dir = opf_path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");

    let mut chapters = Vec::new();

    if let Some(nav_item) = package
        .manifest
        .values()
        .find(|item| has_property(&item.properties, "nav"))
    {
        let nav_path = resolve_zip_path(opf_dir, &nav_item.href);

        if let Ok(nav) = read_entry(&mut archive, &nav_path) {
            let mut nodes = parse_nav(&nav, true)?;

            if nodes.is_empty() {
                nodes = parse_nav(&nav, false)?;
            }

            flatten(&nodes, 0, &mut chapters);
        }
    }

    if chapters.is_empty() {
        if let Some(ncx_href) = package.ncx_href() {
            let ncx_path = resolve_zip_path(opf_dir, &ncx_href);

            if let Ok(ncx) = read_entry(&mut archive, &ncx_path) {
                let nodes = parse_ncx(&ncx)?;
                flatten(&nodes, 0, &mut chapters);
            }
        }
    }

    if chapters.is_empty() {
        chapters = chapters_from_spine(&package);
    }

    chapters.truncate(MAX_CHAPTERS);

    let title = package
        .title
        .as_deref()
        .map(clean_text)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            path.file_stem()
                .and_then(|stem| stem.to_str())
                .map(clean_text)
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| "未命名书籍".to_string());

    let mut authors = Vec::new();

    for creator in &package.creators {
        let name = truncate_chars(clean_text(creator), 200);

        if !name.is_empty() && !authors.iter().any(|existing| existing == &name) {
            authors.push(name);
        }
    }

    let description = package
        .description
        .as_deref()
        .map(strip_tags)
        .filter(|value| !value.is_empty())
        .map(|value| truncate_chars(value, 20_000));

    Ok(ParsedEpub {
        title: truncate_chars(title, 500),
        authors,
        language: package
            .language
            .as_deref()
            .map(clean_text)
            .filter(|value| !value.is_empty())
            .map(|value| truncate_chars(value, 35)),
        description,
        publisher: package
            .publisher
            .as_deref()
            .map(clean_text)
            .filter(|value| !value.is_empty())
            .map(|value| truncate_chars(value, 200)),
        published_at: package
            .published_at
            .as_deref()
            .map(clean_text)
            .filter(|value| !value.is_empty())
            .map(|value| truncate_chars(value, 32)),
        chapters,
    })
}

fn ensure_limits(archive: &mut ZipArchive<File>) -> Result<(), AppError> {
    if archive.len() > MAX_ZIP_ENTRIES {
        return Err(parse_error("EPUB 条目数量超过上限"));
    }

    let mut total = 0u64;

    for index in 0..archive.len() {
        let entry = archive.by_index(index).map_err(zip_error)?;
        total = total.saturating_add(entry.size());
    }

    if total > MAX_TOTAL_UNCOMPRESSED {
        return Err(parse_error("EPUB 解压后体积超过上限"));
    }

    Ok(())
}

fn read_entry(archive: &mut ZipArchive<File>, name: &str) -> Result<String, AppError> {
    let normalized = normalize_entry_name(name);

    let resolved = if archive.by_name(name).is_ok() {
        name.to_string()
    } else {
        normalized
    };

    let mut entry = archive
        .by_name(&resolved)
        .map_err(|error| parse_error(format!("缺少或无法读取 {resolved}（{error}）")))?;

    if entry.size() > MAX_XML_BYTES {
        return Err(parse_error(format!("{resolved} 超过解析上限")));
    }

    let mut bytes = Vec::new();
    entry
        .by_ref()
        .take(MAX_XML_BYTES + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 > MAX_XML_BYTES {
        return Err(parse_error(format!("{resolved} 超过解析上限")));
    }

    String::from_utf8(bytes).map_err(|_| parse_error(format!("{resolved} 不是 UTF-8")))
}

fn find_rootfile(container: &str) -> Result<String, AppError> {
    let mut reader = Reader::from_str(container);

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                if is_tag(event.name().as_ref(), b"rootfile") {
                    if let Some(path) = attr_value(&event, "full-path") {
                        if !path.trim().is_empty() {
                            return Ok(path);
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(parse_error(format!("container.xml 解析失败：{error}")));
            }
            _ => {}
        }
    }

    Err(parse_error("container.xml 缺少 rootfile"))
}

#[derive(Default)]
struct OpfPackage {
    title: Option<String>,
    creators: Vec<String>,
    language: Option<String>,
    description: Option<String>,
    publisher: Option<String>,
    published_at: Option<String>,
    toc_id: Option<String>,
    manifest: HashMap<String, ManifestItem>,
    spine: Vec<String>,
}

struct ManifestItem {
    href: String,
    media_type: String,
    properties: String,
}

impl OpfPackage {
    fn ncx_href(&self) -> Option<String> {
        if let Some(id) = &self.toc_id {
            if let Some(item) = self.manifest.get(id) {
                return Some(item.href.clone());
            }
        }

        self.manifest
            .values()
            .find(|item| {
                item.media_type
                    .eq_ignore_ascii_case("application/x-dtbncx+xml")
            })
            .map(|item| item.href.clone())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    None,
    Metadata,
    Manifest,
    Spine,
}

enum Field {
    Title,
    Creator,
    Language,
    Description,
    Publisher,
    Date,
}

fn parse_opf(xml: &str) -> Result<OpfPackage, AppError> {
    let mut reader = Reader::from_str(xml);
    let mut package = OpfPackage::default();
    let mut section = Section::None;
    let mut field: Option<Field> = None;
    let mut buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"metadata") {
                    section = Section::Metadata;
                } else if is_tag(name, b"manifest") {
                    section = Section::Manifest;
                } else if is_tag(name, b"spine") {
                    section = Section::Spine;

                    if let Some(toc) = attr_value(&event, "toc") {
                        package.toc_id = Some(toc);
                    }
                } else if is_tag(name, b"item") && section == Section::Manifest {
                    insert_manifest_item(&mut package, &event);
                } else if is_tag(name, b"itemref") && section == Section::Spine {
                    if let Some(idref) = attr_value(&event, "idref") {
                        package.spine.push(idref);
                    }
                } else if section == Section::Metadata {
                    if let Some(kind) = metadata_field(name) {
                        field = Some(kind);
                        buffer.clear();
                    }
                }
            }
            Ok(Event::Empty(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"item") && section == Section::Manifest {
                    insert_manifest_item(&mut package, &event);
                } else if is_tag(name, b"itemref") && section == Section::Spine {
                    if let Some(idref) = attr_value(&event, "idref") {
                        package.spine.push(idref);
                    }
                }
            }
            Ok(Event::Text(text)) => {
                if field.is_some() {
                    buffer.push_str(&decode_text(&text));
                }
            }
            Ok(Event::End(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"metadata") || is_tag(name, b"manifest") || is_tag(name, b"spine")
                {
                    section = Section::None;
                } else if let Some(kind) = metadata_field(name) {
                    if field.is_some() {
                        apply_metadata(&mut package, kind, &buffer);
                        field = None;
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(parse_error(format!("OPF 解析失败：{error}")));
            }
            _ => {}
        }
    }

    if package.manifest.is_empty() {
        return Err(parse_error("OPF 缺少 manifest"));
    }

    Ok(package)
}

fn metadata_field(name: &[u8]) -> Option<Field> {
    if is_tag(name, b"title") {
        Some(Field::Title)
    } else if is_tag(name, b"creator") {
        Some(Field::Creator)
    } else if is_tag(name, b"language") {
        Some(Field::Language)
    } else if is_tag(name, b"description") {
        Some(Field::Description)
    } else if is_tag(name, b"publisher") {
        Some(Field::Publisher)
    } else if is_tag(name, b"date") {
        Some(Field::Date)
    } else {
        None
    }
}

fn apply_metadata(package: &mut OpfPackage, field: Field, value: &str) {
    match field {
        Field::Title => {
            if package.title.is_none() {
                package.title = Some(value.to_string());
            }
        }
        Field::Creator => package.creators.push(value.to_string()),
        Field::Language => {
            if package.language.is_none() {
                package.language = Some(value.to_string());
            }
        }
        Field::Description => {
            if package.description.is_none() {
                package.description = Some(value.to_string());
            }
        }
        Field::Publisher => {
            if package.publisher.is_none() {
                package.publisher = Some(value.to_string());
            }
        }
        Field::Date => {
            if package.published_at.is_none() {
                package.published_at = Some(value.to_string());
            }
        }
    }
}

fn insert_manifest_item(package: &mut OpfPackage, event: &BytesStart<'_>) {
    let Some(id) = attr_value(event, "id") else {
        return;
    };
    let Some(href) = attr_value(event, "href") else {
        return;
    };

    package.manifest.insert(
        id,
        ManifestItem {
            href,
            media_type: attr_value(event, "media-type").unwrap_or_default(),
            properties: attr_value(event, "properties").unwrap_or_default(),
        },
    );
}

#[derive(Default)]
struct TocNode {
    title: Option<String>,
    href: Option<String>,
    children: Vec<TocNode>,
}

fn parse_nav(xml: &str, filter_toc: bool) -> Result<Vec<TocNode>, AppError> {
    let mut reader = Reader::from_str(xml);
    let mut roots = Vec::new();
    let mut stack: Vec<TocNode> = Vec::new();
    let mut in_nav = false;
    let mut nav_selected = false;
    let mut in_anchor = false;
    let mut anchor_href: Option<String> = None;
    let mut anchor_text = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"nav") {
                    in_nav = true;
                    nav_selected = !filter_toc || is_toc_nav(&event);
                } else if in_nav && nav_selected {
                    if is_tag(name, b"li") {
                        stack.push(TocNode::default());
                    } else if is_tag(name, b"a") {
                        if !in_anchor {
                            in_anchor = true;
                            anchor_href = attr_value(&event, "href");
                            anchor_text.clear();
                        }
                    } else if is_tag(name, b"span") && !in_anchor {
                        in_anchor = true;
                        anchor_href = None;
                        anchor_text.clear();
                    }
                }
            }
            Ok(Event::Text(text)) => {
                if in_anchor {
                    anchor_text.push_str(&decode_text(&text));
                }
            }
            Ok(Event::End(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"nav") {
                    in_nav = false;
                    nav_selected = false;
                } else if in_nav && nav_selected {
                    if is_tag(name, b"a") || is_tag(name, b"span") {
                        if in_anchor {
                            if let Some(node) = stack.last_mut() {
                                let title = clean_text(&anchor_text);

                                if !title.is_empty() {
                                    node.title = Some(title);
                                }

                                node.href = anchor_href.take();
                            }

                            in_anchor = false;
                        }
                    } else if is_tag(name, b"li") {
                        if let Some(node) = stack.pop() {
                            attach_node(node, &mut stack, &mut roots);
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(parse_error(format!("导航文档解析失败：{error}")));
            }
            _ => {}
        }
    }

    Ok(roots)
}

fn is_toc_nav(event: &BytesStart<'_>) -> bool {
    for name in ["type", "role"] {
        if let Some(value) = attr_value(event, name) {
            if value.split_whitespace().any(|token| {
                token.eq_ignore_ascii_case("toc") || token.eq_ignore_ascii_case("doc-toc")
            }) {
                return true;
            }
        }
    }

    false
}

fn parse_ncx(xml: &str) -> Result<Vec<TocNode>, AppError> {
    let mut reader = Reader::from_str(xml);
    let mut roots = Vec::new();
    let mut stack: Vec<TocNode> = Vec::new();
    let mut in_text = false;
    let mut text_buffer = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"navPoint") {
                    stack.push(TocNode::default());
                } else if is_tag(name, b"text") {
                    in_text = true;
                    text_buffer.clear();
                } else if is_tag(name, b"content") {
                    if let Some(src) = attr_value(&event, "src") {
                        if let Some(node) = stack.last_mut() {
                            node.href = Some(src);
                        }
                    }
                }
            }
            Ok(Event::Empty(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"content") {
                    if let Some(src) = attr_value(&event, "src") {
                        if let Some(node) = stack.last_mut() {
                            node.href = Some(src);
                        }
                    }
                }
            }
            Ok(Event::Text(text)) => {
                if in_text {
                    text_buffer.push_str(&decode_text(&text));
                }
            }
            Ok(Event::End(event)) => {
                let name = event.name();
                let name = name.as_ref();

                if is_tag(name, b"text") {
                    if let Some(node) = stack.last_mut() {
                        let title = clean_text(&text_buffer);

                        if !title.is_empty() {
                            node.title = Some(title);
                        }
                    }

                    in_text = false;
                } else if is_tag(name, b"navPoint") {
                    if let Some(node) = stack.pop() {
                        attach_node(node, &mut stack, &mut roots);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(error) => {
                return Err(parse_error(format!("NCX 解析失败：{error}")));
            }
            _ => {}
        }
    }

    Ok(roots)
}

fn attach_node(node: TocNode, stack: &mut [TocNode], roots: &mut Vec<TocNode>) {
    if node.title.is_none() && node.href.is_none() && node.children.is_empty() {
        return;
    }

    if let Some(parent) = stack.last_mut() {
        parent.children.push(node);
    } else {
        roots.push(node);
    }
}

fn flatten(nodes: &[TocNode], level: usize, out: &mut Vec<ParsedChapter>) {
    for node in nodes {
        let title = node
            .title
            .clone()
            .filter(|value| !value.is_empty())
            .or_else(|| node.href.as_deref().and_then(href_stem));

        if title.is_none() && node.href.is_none() && node.children.is_empty() {
            continue;
        }

        out.push(ParsedChapter {
            title: title.unwrap_or_else(|| format!("第 {} 节", out.len() + 1)),
            href: node.href.clone(),
            level,
        });

        flatten(&node.children, level + 1, out);
    }
}

fn chapters_from_spine(package: &OpfPackage) -> Vec<ParsedChapter> {
    let mut chapters = Vec::new();

    for idref in &package.spine {
        let Some(item) = package.manifest.get(idref) else {
            continue;
        };

        let title =
            href_stem(&item.href).unwrap_or_else(|| format!("第 {} 章", chapters.len() + 1));

        chapters.push(ParsedChapter {
            title,
            href: Some(item.href.clone()),
            level: 0,
        });
    }

    chapters
}

fn has_property(properties: &str, expected: &str) -> bool {
    properties
        .split_whitespace()
        .any(|value| value.eq_ignore_ascii_case(expected))
}

fn is_tag(name: &[u8], expected: &[u8]) -> bool {
    local_name(name) == expected
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|byte| *byte == b':') {
        Some(index) => &name[index + 1..],
        None => name,
    }
}

fn attr_value(event: &BytesStart<'_>, name: &str) -> Option<String> {
    for attribute in event.attributes().flatten() {
        if local_name(attribute.key.as_ref()).eq_ignore_ascii_case(name.as_bytes()) {
            return Some(match attribute.unescape_value() {
                Ok(value) => value.into_owned(),
                Err(_) => String::from_utf8_lossy(&attribute.value).into_owned(),
            });
        }
    }

    None
}

fn decode_text(text: &BytesText<'_>) -> String {
    let decoded = match text.decode() {
        Ok(value) => value.into_owned(),
        Err(_) => return String::new(),
    };

    match quick_xml::escape::unescape(&decoded) {
        Ok(value) => value.into_owned(),
        Err(_) => decoded,
    }
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn strip_tags(value: &str) -> String {
    let mut output = String::new();
    let mut in_tag = false;

    for character in value.chars() {
        match character {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => output.push(character),
            _ => {}
        }
    }

    clean_text(&output)
}

fn truncate_chars(value: String, max: usize) -> String {
    if value.chars().count() > max {
        value.chars().take(max).collect()
    } else {
        value
    }
}

fn href_stem(href: &str) -> Option<String> {
    let path = href.split('#').next().unwrap_or(href);
    let file = path.rsplit('/').next()?;
    let stem = file.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(file);
    let stem = percent_decode(stem).replace('_', " ");
    let stem = clean_text(&stem);

    if stem.is_empty() {
        None
    } else {
        Some(stem)
    }
}

fn normalize_entry_name(name: &str) -> String {
    name.trim_start_matches("./").replace('\\', "/")
}

fn resolve_zip_path(base_dir: &str, href: &str) -> String {
    let reference = href.split('#').next().unwrap_or(href);
    let reference = percent_decode(reference);

    let mut parts: Vec<String> = if reference.starts_with('/') || base_dir.is_empty() {
        Vec::new()
    } else {
        base_dir
            .split('/')
            .filter(|segment| !segment.is_empty())
            .map(str::to_string)
            .collect()
    };

    for segment in reference.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other.to_string()),
        }
    }

    parts.join("/")
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut output = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            if let (Some(high), Some(low)) =
                (hex_value(bytes[index + 1]), hex_value(bytes[index + 2]))
            {
                output.push((high << 4) | low);
                index += 3;
                continue;
            }
        }

        output.push(bytes[index]);
        index += 1;
    }

    String::from_utf8_lossy(&output).into_owned()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn zip_error(error: ZipError) -> AppError {
    parse_error(format!("不是有效的 EPUB：{error}"))
}

fn parse_error(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_PARSE_FAILED", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use uuid::Uuid;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    fn temp_epub(entries: &[(&str, &str)]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("ripple-epub-{}.epub", Uuid::new_v4()));
        let file = File::create(&path).expect("create epub");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

        for (name, content) in entries {
            writer.start_file(*name, options).expect("zip entry");
            writer.write_all(content.as_bytes()).expect("write entry");
        }

        writer.finish().expect("finish zip");
        path
    }

    const CONTAINER: &str = r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;

    #[test]
    fn parses_ncx_nested_toc_for_epub2() {
        let opf = r#"<?xml version="1.0"?>
<package version="2.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>旧式之书</dc:title>
  </metadata>
  <manifest>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;
        let ncx = r#"<?xml version="1.0"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/">
  <navMap>
    <navPoint id="n1">
      <navLabel><text>第一章</text></navLabel>
      <content src="ch1.xhtml"/>
      <navPoint id="n2">
        <navLabel><text>第一节</text></navLabel>
        <content src="ch1.xhtml#s1"/>
      </navPoint>
    </navPoint>
    <navPoint id="n3">
      <navLabel><text>第二章</text></navLabel>
      <content src="ch2.xhtml"/>
    </navPoint>
  </navMap>
</ncx>"#;
        let path = temp_epub(&[
            ("META-INF/container.xml", CONTAINER),
            ("OEBPS/content.opf", opf),
            ("OEBPS/toc.ncx", ncx),
        ]);

        let parsed = parse_epub(&path).expect("parse");
        assert_eq!(parsed.title, "旧式之书");
        assert_eq!(parsed.chapters.len(), 3);
        assert_eq!(parsed.chapters[0].title, "第一章");
        assert_eq!(parsed.chapters[1].title, "第一节");
        assert_eq!(parsed.chapters[1].level, 1);
        assert_eq!(parsed.chapters[2].title, "第二章");
        assert_eq!(parsed.chapters[2].level, 0);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn falls_back_to_spine_without_toc() {
        let opf = r#"<?xml version="1.0"?>
<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>无目录之书</dc:title>
  </metadata>
  <manifest>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;
        let path = temp_epub(&[
            ("META-INF/container.xml", CONTAINER),
            ("OEBPS/content.opf", opf),
        ]);

        let parsed = parse_epub(&path).expect("parse");
        assert_eq!(parsed.chapters.len(), 2);
        assert_eq!(parsed.chapters[0].href.as_deref(), Some("ch1.xhtml"));
        assert_eq!(parsed.chapters[1].title, "ch2");

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn resolves_zip_paths_and_percent_encoding() {
        assert_eq!(
            resolve_zip_path("OEBPS/text", "../nav.xhtml"),
            "OEBPS/nav.xhtml"
        );
        assert_eq!(
            resolve_zip_path("OEBPS/text", "ch%201.xhtml"),
            "OEBPS/text/ch 1.xhtml"
        );
        assert_eq!(resolve_zip_path("OEBPS", "/root.xhtml"), "root.xhtml");
    }
}
