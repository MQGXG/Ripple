//! DOCX 样式表解析：把 Word 内部 styleId 映射到样式名与大钢级别。
//!
//! Word 的 `styleId` 可能是 `a3`、`1` 等内部编号，不能直接用来判断
//! Title / Heading；真实标题信息在 `word/styles.xml` 的 `w:name` 与
//! `w:outlineLvl` 中。

use std::collections::HashMap;

use quick_xml::events::Event;
use quick_xml::Reader;

use super::{attr_value, local_name};

#[derive(Default)]
pub(super) struct DocxStyles {
    names: HashMap<String, String>,
    outlines: HashMap<String, u8>,
    based_on: HashMap<String, String>,
}

impl DocxStyles {
    pub(super) fn name(&self, style_id: &str) -> Option<&str> {
        self.resolve(style_id, &self.names).map(String::as_str)
    }

    pub(super) fn outline_level(&self, style_id: &str) -> Option<u8> {
        self.resolve(style_id, &self.outlines).copied()
    }

    fn resolve<'a, T>(&'a self, style_id: &str, values: &'a HashMap<String, T>) -> Option<&'a T> {
        let mut current = Some(style_id);
        let mut depth = 0;

        while let Some(id) = current {
            if let Some(value) = values.get(id) {
                return Some(value);
            }

            current = self.based_on.get(id).map(String::as_str);
            depth += 1;

            if depth > 16 {
                break;
            }
        }

        None
    }
}

pub(super) fn parse_styles(xml: &str) -> DocxStyles {
    let mut reader = Reader::from_str(xml);
    let mut styles = DocxStyles::default();
    let mut current_style: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(event)) | Ok(Event::Empty(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if name == b"style" {
                    current_style = attr_value(&event, "styleId");
                } else if name == b"basedOn" {
                    if let (Some(style_id), Some(value)) =
                        (current_style.as_deref(), attr_value(&event, "val"))
                    {
                        styles.based_on.insert(style_id.to_string(), value);
                    }
                } else if name == b"name" {
                    if let (Some(style_id), Some(value)) =
                        (current_style.as_deref(), attr_value(&event, "val"))
                    {
                        styles.names.insert(style_id.to_string(), value);
                    }
                } else if name == b"outlineLvl" {
                    if let (Some(style_id), Some(value)) = (
                        current_style.as_deref(),
                        attr_value(&event, "val").and_then(|value| value.parse::<u8>().ok()),
                    ) {
                        styles.outlines.insert(style_id.to_string(), value);
                    }
                }
            }
            Ok(Event::End(event)) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if name == b"style" {
                    current_style = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }

    styles
}
