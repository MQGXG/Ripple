use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use zip::ZipArchive;

use crate::error::AppError;

use super::epub::{
    clean_text, decode_text, ensure_limits, find_rootfile, has_property, href_stem, is_tag,
    local_name, parse_epub, parse_error, parse_nav, parse_ncx, parse_opf, read_entry, zip_error,
    OpfPackage, TocNode, MAX_CHAPTERS,
};
use super::epub_url::{normalize_entry_name, resolve_zip_path};

#[derive(Debug, Clone)]
pub struct ParsedEpubContent {
    pub title: String,
    pub authors: Vec<String>,
    pub description: Option<String>,
    pub chapters: Vec<ParsedEpubContentChapter>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ParsedEpubContentChapter {
    pub title: String,
    pub text: String,
}

/// 解析 EPUB 正文：按 spine 顺序读取 XHTML，提取段落与标题。
/// 只处理文本，图片与复杂样式降级为 warning。
pub fn parse_epub_content(path: &Path) -> Result<ParsedEpubContent, AppError> {
    let meta = parse_epub(path)?;
    let file = File::open(path)?;
    let mut archive = ZipArchive::new(file).map_err(zip_error)?;
    ensure_limits(&mut archive)?;

    let container = read_entry(&mut archive, "META-INF/container.xml")?;
    let opf_path = normalize_entry_name(&find_rootfile(&container)?);
    let opf = read_entry(&mut archive, &opf_path)?;
    let package = parse_opf(&opf)?;
    let opf_dir = opf_path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");

    let titles = collect_toc_titles(&mut archive, &package, opf_dir);
    let mut chapters = Vec::new();
    let mut warnings = Vec::new();
    let mut image_count = 0usize;

    for idref in &package.spine {
        let Some(item) = package.manifest.get(idref) else {
            continue;
        };

        if !is_content_media_type(&item.media_type) || has_property(&item.properties, "nav") {
            continue;
        }

        let content_path = resolve_zip_path(opf_dir, &item.href);
        let xml = match read_entry(&mut archive, &content_path) {
            Ok(xml) => xml,
            Err(_) => {
                warnings.push(format!("跳过无法读取的章节：{content_path}"));
                continue;
            }
        };

        let (text, heading, images) = extract_xhtml_text(&xml);
        image_count += images;

        if text.is_empty() {
            continue;
        }

        let title = titles
            .get(&content_path)
            .cloned()
            .or(heading)
            .or_else(|| href_stem(&item.href))
            .unwrap_or_else(|| format!("第 {} 章", chapters.len() + 1));
        let text = strip_repeated_heading(text, &title);

        if text.is_empty() {
            continue;
        }

        chapters.push(ParsedEpubContentChapter { title, text });

        if chapters.len() >= MAX_CHAPTERS {
            break;
        }
    }

    if image_count > 0 {
        warnings.push(format!("EPUB 中的 {image_count} 张图片未导入。"));
    }

    if chapters.is_empty() {
        return Err(parse_error("EPUB 没有可导入的正文"));
    }

    Ok(ParsedEpubContent {
        title: meta.title,
        authors: meta.authors,
        description: meta.description,
        chapters,
        warnings,
    })
}

fn collect_toc_titles(
    archive: &mut ZipArchive<File>,
    package: &OpfPackage,
    opf_dir: &str,
) -> HashMap<String, String> {
    let mut titles = HashMap::new();

    if let Some(nav_item) = package
        .manifest
        .values()
        .find(|item| has_property(&item.properties, "nav"))
    {
        let nav_path = resolve_zip_path(opf_dir, &nav_item.href);
        let nav_dir = nav_path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");

        if let Ok(nav) = read_entry(archive, &nav_path) {
            let nodes = if let Ok(nodes) = parse_nav(&nav, true) {
                nodes
            } else {
                parse_nav(&nav, false).unwrap_or_default()
            };
            collect_titles_from_nodes(&nodes, nav_dir, &mut titles);
        }
    }

    if titles.is_empty() {
        if let Some(ncx_href) = package.ncx_href() {
            let ncx_path = resolve_zip_path(opf_dir, &ncx_href);
            let ncx_dir = ncx_path.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("");

            if let Ok(ncx) = read_entry(archive, &ncx_path) {
                if let Ok(nodes) = parse_ncx(&ncx) {
                    collect_titles_from_nodes(&nodes, ncx_dir, &mut titles);
                }
            }
        }
    }

    titles
}

fn collect_titles_from_nodes(
    nodes: &[TocNode],
    base_dir: &str,
    titles: &mut HashMap<String, String>,
) {
    for node in nodes {
        if let (Some(title), Some(href)) = (&node.title, &node.href) {
            let reference = href.split('#').next().unwrap_or("");

            if !reference.is_empty() {
                titles
                    .entry(resolve_zip_path(base_dir, href))
                    .or_insert_with(|| title.clone());
            }
        }

        collect_titles_from_nodes(&node.children, base_dir, titles);
    }
}

fn is_content_media_type(media_type: &str) -> bool {
    media_type.eq_ignore_ascii_case("application/xhtml+xml")
        || media_type.eq_ignore_ascii_case("text/html")
}

fn extract_xhtml_text(xml: &str) -> (String, Option<String>, usize) {
    let mut reader = Reader::from_str(xml);
    let mut output = String::new();
    let mut skip_depth = 0usize;
    let mut in_heading = false;
    let mut heading_buffer = String::new();
    let mut heading: Option<String> = None;
    let mut image_count = 0usize;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_skip_tag(name) {
                    skip_depth += 1;
                    continue;
                }

                if skip_depth > 0 {
                    continue;
                }

                if is_heading_tag(name) && heading.is_none() {
                    in_heading = true;
                    heading_buffer.clear();
                }

                if is_tag(name, b"br") {
                    output.push('\n');
                }

                if is_tag(name, b"img") || is_tag(name, b"image") {
                    image_count += 1;
                }
            }
            Ok(Event::Empty(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if skip_depth > 0 {
                    continue;
                }

                if is_tag(name, b"br") {
                    output.push('\n');
                } else if is_tag(name, b"img") || is_tag(name, b"image") {
                    image_count += 1;
                }
            }
            Ok(Event::Text(text)) => {
                if skip_depth > 0 {
                    continue;
                }

                let value = decode_text(&text);

                if in_heading {
                    heading_buffer.push_str(&value);
                }

                output.push_str(&value);
            }
            Ok(Event::End(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_skip_tag(name) {
                    skip_depth = skip_depth.saturating_sub(1);
                    continue;
                }

                if skip_depth > 0 {
                    continue;
                }

                if is_heading_tag(name) && in_heading {
                    in_heading = false;
                    let value = clean_text(&heading_buffer);

                    if heading.is_none() && !value.is_empty() {
                        heading = Some(value);
                    }
                }

                if is_block_tag(name) {
                    output.push('\n');
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    (normalize_multiline(&output), heading, image_count)
}

fn normalize_multiline(value: &str) -> String {
    value
        .lines()
        .map(clean_text)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn strip_repeated_heading(text: String, title: &str) -> String {
    let mut lines = text.lines();

    if let Some(first) = lines.next() {
        if clean_text(first).eq_ignore_ascii_case(&clean_text(title)) {
            return lines.collect::<Vec<_>>().join("\n");
        }
    }

    text
}

fn is_skip_tag(name: &[u8]) -> bool {
    is_tag(name, b"script")
        || is_tag(name, b"style")
        || is_tag(name, b"head")
        || is_tag(name, b"title")
        || is_tag(name, b"nav")
        || is_tag(name, b"svg")
        || is_tag(name, b"math")
}

fn is_heading_tag(name: &[u8]) -> bool {
    is_tag(name, b"h1")
        || is_tag(name, b"h2")
        || is_tag(name, b"h3")
        || is_tag(name, b"h4")
        || is_tag(name, b"h5")
        || is_tag(name, b"h6")
}

fn is_block_tag(name: &[u8]) -> bool {
    is_tag(name, b"p")
        || is_tag(name, b"div")
        || is_tag(name, b"section")
        || is_tag(name, b"article")
        || is_tag(name, b"blockquote")
        || is_tag(name, b"li")
        || is_tag(name, b"ul")
        || is_tag(name, b"ol")
        || is_tag(name, b"h1")
        || is_tag(name, b"h2")
        || is_tag(name, b"h3")
        || is_tag(name, b"h4")
        || is_tag(name, b"h5")
        || is_tag(name, b"h6")
        || is_tag(name, b"pre")
        || is_tag(name, b"tr")
        || is_tag(name, b"td")
        || is_tag(name, b"th")
        || is_tag(name, b"table")
        || is_tag(name, b"figcaption")
        || is_tag(name, b"dt")
        || is_tag(name, b"dd")
}
