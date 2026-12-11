//! OOXML 文本转义与 XML 1.0 非法字符过滤。

/// XML 1.0 允许的字符范围。Word 对控制字符非常敏感，必须先剔除。
fn is_valid_xml_char(value: char) -> bool {
    matches!(
        value as u32,
        0x09 | 0x0A | 0x0D | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF
    )
}

/// 转义文本并过滤非法控制字符。
pub fn escape(text: &str) -> String {
    let mut output = String::with_capacity(text.len());

    for value in text.chars() {
        if !is_valid_xml_char(value) {
            continue;
        }

        match value {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&apos;"),
            _ => output.push(value),
        }
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_xml_reserved_characters() {
        assert_eq!(
            escape("a & b < c > \"d\" 'e'"),
            "a &amp; b &lt; c &gt; &quot;d&quot; &apos;e&apos;"
        );
    }

    #[test]
    fn drops_invalid_control_characters() {
        assert_eq!(escape("a\u{0}b\u{8}c\u{1F}d"), "abcd");
        assert_eq!(escape("换行\n制表\t"), "换行\n制表\t");
    }
}
