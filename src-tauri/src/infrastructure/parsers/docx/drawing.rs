//! DOCX 图形属性提取：从 DrawingML / VML 节点中取得图片关系与替代文本。

use quick_xml::events::BytesStart;

use super::{attr_value, is_tag, DocxImage, DOCX_IMAGE_PLACEHOLDER_PREFIX};

pub(super) fn capture_drawing_attr(
    name: &[u8],
    event: &BytesStart<'_>,
    drawing_image_id: &mut Option<String>,
    drawing_alt: &mut String,
) {
    if is_tag(name, b"blip") {
        if let Some(embed) = attr_value(event, "embed") {
            *drawing_image_id = Some(embed);
        }
    } else if is_tag(name, b"imagedata") {
        if let Some(id) = attr_value(event, "id") {
            *drawing_image_id = Some(id);
        }
    } else if is_tag(name, b"docPr") || is_tag(name, b"cNvPr") {
        if let Some(descr) = attr_value(event, "descr") {
            *drawing_alt = descr;
        }
    }
}

pub(super) fn docx_image(
    id: &str,
    alt: &str,
    relationships: &std::collections::HashMap<String, String>,
) -> Option<DocxImage> {
    if id.is_empty()
        || !id
            .chars()
            .all(|value| value.is_ascii_alphanumeric() || value == '_' || value == '-')
    {
        return None;
    }

    let target = relationships.get(id)?;

    if !target.starts_with("media/") {
        return None;
    }

    let extension = target.rsplit('.').next()?.to_ascii_lowercase();
    let extension = match extension.as_str() {
        "png" => "png",
        "jpg" | "jpeg" => "jpg",
        "gif" => "gif",
        "webp" => "webp",
        _ => return None,
    };

    Some(DocxImage {
        placeholder: format!("{DOCX_IMAGE_PLACEHOLDER_PREFIX}{id}.{extension}"),
        alt: alt.trim().to_string(),
    })
}
