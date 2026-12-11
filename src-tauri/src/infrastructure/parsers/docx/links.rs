//! DOCX 关系与超链接解析。只保留 http / https / mailto，其他协议降级为纯文本。

use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use super::{attr_value, local_name};

pub(super) fn parse_relationships(xml: &str) -> HashMap<String, String> {
    let mut reader = Reader::from_str(xml);
    let mut relationships = HashMap::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if name == b"Relationship" {
                    if let (Some(id), Some(target)) =
                        (attr_value(&event, "Id"), attr_value(&event, "Target"))
                    {
                        relationships.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    relationships
}

pub(super) fn hyperlink_target(
    event: &BytesStart<'_>,
    relationships: &HashMap<String, String>,
    warnings: &mut Vec<String>,
) -> Option<String> {
    if let Some(id) = attr_value(event, "id") {
        match relationships.get(&id) {
            Some(target) if is_safe_link(target) => return Some(target.clone()),
            Some(target) => {
                push_warning(
                    warnings,
                    format!("链接「{target}」协议不受支持，已按纯文本导入"),
                );
                return None;
            }
            None => {
                push_warning(warnings, "链接目标缺失，已按纯文本导入".to_string());
                return None;
            }
        }
    }

    if attr_value(event, "anchor").is_some() {
        push_warning(warnings, "文档内链接暂不支持导入，已保留文字".to_string());
    }

    None
}

fn is_safe_link(value: &str) -> bool {
    let lowered = value.trim().to_ascii_lowercase();

    lowered.starts_with("http://")
        || lowered.starts_with("https://")
        || lowered.starts_with("mailto:")
}

fn push_warning(warnings: &mut Vec<String>, message: impl Into<String>) {
    let message = message.into();

    if !warnings.contains(&message) {
        warnings.push(message);
    }
}
