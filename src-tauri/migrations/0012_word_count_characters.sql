-- 字数口径改为“非空白字符数”，与参考写作软件的本章字数一致。
-- 重新计算已有文档，保留内容与更新时间不变。

UPDATE documents
SET word_count = length(
    replace(
        replace(
            replace(
                replace(
                    replace(content_text, ' ', ''),
                    char(9), ''
                ),
                char(10), ''
            ),
            char(13), ''
        ),
        char(12288), ''
    )
)
WHERE content_text <> '';
