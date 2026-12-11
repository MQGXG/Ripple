//! DOCX 编号定义解析：区分有序 / 无序列表并读取层级。

use std::collections::HashMap;

use quick_xml::events::Event;
use quick_xml::Reader;

use super::{attr_value, local_name};

/// 编号定义：numId → abstractNumId，abstractNumId + ilvl → numFmt / 起始编号。
#[derive(Default)]
pub(super) struct DocxNumbering {
    abstract_formats: HashMap<String, HashMap<u8, String>>,
    starts: HashMap<(String, u8), u32>,
    overrides: HashMap<(String, u8), u32>,
    num_to_abstract: HashMap<String, String>,
}

impl DocxNumbering {
    /// 未知编号按无序列表处理，保持旧文档可用。
    pub(super) fn is_ordered(&self, num_id: &str, level: u8) -> bool {
        self.num_to_abstract
            .get(num_id)
            .and_then(|abstract_id| self.abstract_formats.get(abstract_id))
            .and_then(|levels| levels.get(&level))
            .map(|format| format != "bullet" && format != "none")
            .unwrap_or(false)
    }

    pub(super) fn start(&self, num_id: &str, level: u8) -> u32 {
        self.overrides
            .get(&(num_id.to_string(), level))
            .or_else(|| {
                self.num_to_abstract
                    .get(num_id)
                    .and_then(|abstract_id| self.starts.get(&(abstract_id.clone(), level)))
            })
            .copied()
            .unwrap_or(1)
    }
}

pub(super) fn parse_numbering(xml: &str) -> DocxNumbering {
    let mut reader = Reader::from_str(xml);
    let mut numbering = DocxNumbering::default();
    let mut current_abstract: Option<String> = None;
    let mut current_level: Option<u8> = None;
    let mut current_num: Option<String> = None;
    let mut current_override: Option<u8> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if name == b"abstractNum" {
                    if let Some(id) = attr_value(&event, "abstractNumId") {
                        numbering.abstract_formats.entry(id.clone()).or_default();
                        current_abstract = Some(id);
                    }
                } else if name == b"lvl" {
                    current_level = attr_value(&event, "ilvl").and_then(|value| value.parse().ok());
                } else if name == b"start" {
                    if let (Some(abstract_id), Some(level), Some(value)) = (
                        current_abstract.as_deref(),
                        current_level,
                        attr_value(&event, "val").and_then(|value| value.parse().ok()),
                    ) {
                        numbering
                            .starts
                            .insert((abstract_id.to_string(), level), value);
                    }
                } else if name == b"numFmt" {
                    if let (Some(abstract_id), Some(level), Some(format)) = (
                        current_abstract.as_deref(),
                        current_level,
                        attr_value(&event, "val"),
                    ) {
                        numbering
                            .abstract_formats
                            .entry(abstract_id.to_string())
                            .or_default()
                            .insert(level, format);
                    }
                } else if name == b"num" {
                    current_num = attr_value(&event, "numId");
                } else if name == b"abstractNumId" {
                    if let (Some(num_id), Some(abstract_id)) =
                        (current_num.clone(), attr_value(&event, "val"))
                    {
                        numbering.num_to_abstract.insert(num_id, abstract_id);
                    }
                } else if name == b"lvlOverride" {
                    current_override =
                        attr_value(&event, "ilvl").and_then(|value| value.parse().ok());
                } else if name == b"startOverride" {
                    if let (Some(num_id), Some(level), Some(value)) = (
                        current_num.clone(),
                        current_override,
                        attr_value(&event, "val").and_then(|value| value.parse().ok()),
                    ) {
                        numbering.overrides.insert((num_id, level), value);
                    }
                }
            }
            Ok(Event::End(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if name == b"abstractNum" {
                    current_abstract = None;
                    current_level = None;
                } else if name == b"lvl" {
                    current_level = None;
                } else if name == b"num" {
                    current_num = None;
                    current_override = None;
                } else if name == b"lvlOverride" {
                    current_override = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    numbering
}
