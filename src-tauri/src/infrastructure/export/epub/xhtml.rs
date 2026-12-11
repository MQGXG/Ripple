//! `Block` / `Inline` 到 XHTML 的渲染。
//!
//! 只输出 EPUB 阅读器普遍支持的标签；图片通过 `ImageStore` 解析为包内路径。

use crate::domain::document_render::{Align, Block, Inline};

use super::ImageStore;

pub fn render_chapter(
    document_title: &str,
    chapter_title: &str,
    blocks: &[Block],
    images: &mut ImageStore<'_>,
) -> String {
    let mut body = String::new();

    if !chapter_title.trim().is_empty() {
        body.push_str("<h1>");
        body.push_str(&escape_text(chapter_title.trim()));
        body.push_str("</h1>\n");
    }

    render_blocks(blocks, &mut body, images);

    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xml:lang=\"zh-CN\" lang=\"zh-CN\">\n\
         <head>\n\
         <meta charset=\"utf-8\"/>\n\
         <title>{title}</title>\n\
         <link rel=\"stylesheet\" type=\"text/css\" href=\"style.css\"/>\n\
         </head>\n\
         <body>\n{body}</body>\n\
         </html>\n",
        title = escape_text(&format!("{document_title} - {chapter_title}")),
        body = body,
    )
}

fn render_blocks(blocks: &[Block], output: &mut String, images: &mut ImageStore<'_>) {
    for block in blocks {
        render_block(block, output, images);
    }
}

fn render_block(block: &Block, output: &mut String, images: &mut ImageStore<'_>) {
    match block {
        Block::Heading { level, inlines } => {
            let level = (*level).clamp(1, 6);
            output.push_str(&format!("<h{level}>"));
            render_inlines(inlines, output);
            output.push_str(&format!("</h{level}>\n"));
        }
        Block::Paragraph { inlines, align } => {
            let class = align_class(*align);
            output.push_str(&format!("<p class=\"{class}\">"));
            render_inlines(inlines, output);
            output.push_str("</p>\n");
        }
        Block::Quote { blocks } => {
            output.push_str("<blockquote>\n");
            render_blocks(blocks, output, images);
            output.push_str("</blockquote>\n");
        }
        Block::List {
            ordered,
            start,
            items,
        } => {
            if *ordered {
                if *start > 1 {
                    output.push_str(&format!("<ol start=\"{start}\">\n"));
                } else {
                    output.push_str("<ol>\n");
                }
            } else {
                output.push_str("<ul>\n");
            }

            for item in items {
                output.push_str("<li>");
                render_blocks(item, output, images);
                output.push_str("</li>\n");
            }

            output.push_str(if *ordered { "</ol>\n" } else { "</ul>\n" });
        }
        Block::Code { text } => {
            output.push_str("<pre><code>");
            output.push_str(&escape_text(text));
            output.push_str("</code></pre>\n");
        }
        Block::Rule => output.push_str("<hr/>\n"),
        Block::Image {
            src,
            width_percent,
            align,
            alt,
        } => {
            let Some(file_name) = images.resolve(src) else {
                return;
            };

            let mut style = String::new();

            if let Some(width) = width_percent.filter(|value| *value > 0) {
                style.push_str(&format!("width:{width}%;"));
            }

            output.push_str(&format!(
                "<figure class=\"{class}\"><img src=\"images/{file_name}\" alt=\"{alt}\"",
                class = align_class(*align),
                file_name = file_name,
                alt = escape_attr(alt),
            ));

            if style.is_empty() {
                output.push_str("/></figure>\n");
            } else {
                output.push_str(&format!(" style=\"{style}\"/></figure>\n"));
            }
        }
        Block::Table { rows } => {
            output.push_str("<table>\n<tbody>\n");

            for row in rows {
                output.push_str("<tr>");

                for cell in row {
                    output.push_str("<td>");
                    render_blocks(cell, output, images);
                    output.push_str("</td>");
                }

                output.push_str("</tr>\n");
            }

            output.push_str("</tbody>\n</table>\n");
        }
        Block::PageBreak => output.push_str("<div class=\"page-break\"></div>\n"),
    }
}

fn render_inlines(inlines: &[Inline], output: &mut String) {
    for inline in inlines {
        if inline.line_break {
            output.push_str("<br/>");
            continue;
        }

        let mut html = escape_text(&inline.text);

        if inline.code {
            html = format!("<code>{html}</code>");
        }

        if inline.strike {
            html = format!("<s>{html}</s>");
        }

        if inline.underline {
            html = format!("<u>{html}</u>");
        }

        if inline.italic {
            html = format!("<em>{html}</em>");
        }

        if inline.bold {
            html = format!("<strong>{html}</strong>");
        }

        if let Some(link) = inline.link.as_deref().and_then(safe_link) {
            html = format!("<a href=\"{}\">{html}</a>", escape_attr(link));
        }

        output.push_str(&html);
    }
}

fn safe_link(link: &str) -> Option<&str> {
    let trimmed = link.trim();

    if trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("mailto:")
    {
        return Some(trimmed);
    }

    None
}

fn align_class(align: Align) -> &'static str {
    match align {
        Align::Left => "align-left",
        Align::Center => "align-center",
        Align::Right => "align-right",
    }
}

pub fn escape_text(value: &str) -> String {
    let mut output = String::with_capacity(value.len());

    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(character),
        }
    }

    output
}

pub fn escape_attr(value: &str) -> String {
    escape_text(value)
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_text_and_links() {
        assert_eq!(escape_text("a<b>&c"), "a&lt;b&gt;&amp;c");
        assert_eq!(escape_attr("\"x\""), "&quot;x&quot;");
        assert_eq!(safe_link("javascript:alert(1)"), None);
        assert_eq!(
            safe_link("https://example.com"),
            Some("https://example.com")
        );
    }
}
