//! 列表编号定义：numId 1 固定为无序列表，每个有序列表使用独立 numId，最多 9 级。
//!
//! Word 会按 numId 持续累计编号，多个有序列表共用同一个 numId 时，
//! 后面的列表会接着前一个列表继续编号。因此每个有序列表必须单独分配 numId。

/// 一个有序列表实例。`start` 对应 TipTap `orderedList` 的 `start` 属性。
pub struct OrderedListNumbering {
    pub num_id: u32,
    pub start: u32,
}

/// 无序列表共享的 numId。
pub(super) const BULLET_NUM_ID: u32 = 1;

pub fn numbering_xml(ordered_lists: &[OrderedListNumbering]) -> String {
    let mut xml = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">"#,
    );

    for (abstract_id, ordered) in [(0u32, false), (1u32, true)] {
        xml.push_str(&format!(
            r#"<w:abstractNum w:abstractNumId="{abstract_id}"><w:multiLevelType w:val="hybridMultilevel"/>"#
        ));

        for level in 0..9u32 {
            let indent = 420 * (level + 1);
            let level_text = if ordered {
                format!("%{}.", level + 1)
            } else {
                "•".to_string()
            };
            let number_format = if ordered { "decimal" } else { "bullet" };

            xml.push_str(&format!(
                r#"<w:lvl w:ilvl="{level}"><w:start w:val="1"/><w:numFmt w:val="{number_format}"/><w:lvlText w:val="{level_text}"/><w:lvlJc w:val="left"/><w:pPr><w:ind w:left="{indent}" w:hanging="420"/></w:pPr><w:rPr><w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:eastAsia="宋体"/></w:rPr></w:lvl>"#
            ));
        }

        xml.push_str("</w:abstractNum>");
    }

    xml.push_str(&format!(
        r#"<w:num w:numId="{BULLET_NUM_ID}"><w:abstractNumId w:val="0"/></w:num>"#
    ));

    for list in ordered_lists {
        xml.push_str(&format!(
            r#"<w:num w:numId="{}"><w:abstractNumId w:val="1"/>"#,
            list.num_id
        ));

        // Word 会把引用同一 abstractNum 的多个 num 视为连续编号；
        // 即使起始值为 1，也必须显式 startOverride 才能让每个列表重新从 1 开始。
        xml.push_str(&format!(
            r#"<w:lvlOverride w:ilvl="0"><w:startOverride w:val="{}"/></w:lvlOverride>"#,
            list.start
        ));

        xml.push_str("</w:num>");
    }

    xml.push_str("</w:numbering>");
    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_independent_ids_and_start_override() {
        let xml = numbering_xml(&[
            OrderedListNumbering {
                num_id: 2,
                start: 1,
            },
            OrderedListNumbering {
                num_id: 3,
                start: 5,
            },
        ]);

        assert!(xml.contains(r#"<w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num>"#));
        assert!(xml.contains(r#"<w:num w:numId="2"><w:abstractNumId w:val="1"/>"#));
        assert!(xml.contains(r#"<w:num w:numId="3"><w:abstractNumId w:val="1"/>"#));
        assert!(xml.contains(r#"<w:startOverride w:val="1"/>"#));
        assert!(xml.contains(r#"<w:startOverride w:val="5"/>"#));
        assert_eq!(xml.matches(r#"<w:startOverride"#).count(), 2);
    }
}
