//! 列表编号定义：numId 1 为无序列表，numId 2 为有序列表，最多 9 级。

pub fn numbering_xml() -> String {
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

    for (num_id, abstract_id) in [(1u32, 0u32), (2u32, 1u32)] {
        xml.push_str(&format!(
            r#"<w:num w:numId="{num_id}"><w:abstractNumId w:val="{abstract_id}"/></w:num>"#
        ));
    }

    xml.push_str("</w:numbering>");
    xml
}
