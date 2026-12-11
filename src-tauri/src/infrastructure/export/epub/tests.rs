use std::io::Read;

use zip::CompressionMethod;

use super::*;
use crate::domain::document_render::{Align, Inline};
use crate::infrastructure::filesystem::layout::StorageLayout;

fn temp_storage() -> StorageLayout {
    let root = std::env::temp_dir().join(format!("ripple-epub-{}", uuid::Uuid::new_v4()));
    StorageLayout::create(&root).expect("storage")
}

fn png_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 24];
    bytes[..8].copy_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
    bytes[12..16].copy_from_slice(b"IHDR");
    bytes[16..20].copy_from_slice(&2u32.to_be_bytes());
    bytes[20..24].copy_from_slice(&1u32.to_be_bytes());
    bytes
}

fn sample_document() -> EpubDocument {
    EpubDocument {
        title: "作品 <一>".to_string(),
        author: Some("作者".to_string()),
        language: "zh-CN".to_string(),
        chapters: vec![
            EpubChapter {
                title: "第一章".to_string(),
                volume_title: Some("第一卷".to_string()),
                blocks: vec![
                    Block::Paragraph {
                        inlines: vec![Inline {
                            text: "正文 & <内容>".to_string(),
                            bold: true,
                            ..Inline::default()
                        }],
                        align: Align::Left,
                    },
                    Block::Image {
                        src: "attachments/pic.png".to_string(),
                        width_percent: Some(50),
                        align: Align::Center,
                        alt: "图\"1\"".to_string(),
                    },
                    Block::Table {
                        rows: vec![vec![vec![Block::Paragraph {
                            inlines: vec![Inline::text("单元格")],
                            align: Align::Left,
                        }]]],
                    },
                ],
            },
            EpubChapter {
                title: "第二章".to_string(),
                volume_title: Some("第一卷".to_string()),
                blocks: vec![Block::Paragraph {
                    inlines: vec![Inline::text("第二章正文")],
                    align: Align::Left,
                }],
            },
        ],
    }
}

#[test]
fn builds_valid_epub_package() {
    let storage = temp_storage();
    std::fs::write(storage.attachments_dir.join("pic.png"), png_bytes()).expect("image");

    let result = render(&sample_document(), &storage).expect("render");

    assert_eq!(result.chapters, 2);
    assert!(result.warnings.is_empty());

    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(result.bytes)).expect("zip");

    {
        let mimetype = archive.by_index(0).expect("mimetype");
        assert_eq!(mimetype.name(), "mimetype");
        assert_eq!(mimetype.compression(), CompressionMethod::Stored);
    }

    let mut mimetype = String::new();
    archive
        .by_name("mimetype")
        .expect("mimetype")
        .read_to_string(&mut mimetype)
        .expect("read mimetype");
    assert_eq!(mimetype, "application/epub+zip");

    let mut container = String::new();
    archive
        .by_name("META-INF/container.xml")
        .expect("container")
        .read_to_string(&mut container)
        .expect("read container");
    assert!(container.contains("OEBPS/content.opf"));

    let mut opf = String::new();
    archive
        .by_name("OEBPS/content.opf")
        .expect("opf")
        .read_to_string(&mut opf)
        .expect("read opf");
    assert!(opf.contains(r#"properties="nav""#));
    assert!(opf.contains("image/png"));
    assert!(opf.contains("urn:uuid:"));
    assert!(opf.contains("作品 &lt;一&gt;"));

    let mut nav = String::new();
    archive
        .by_name("OEBPS/nav.xhtml")
        .expect("nav")
        .read_to_string(&mut nav)
        .expect("read nav");
    assert!(nav.contains("第一卷"));
    assert!(nav.contains("chapter-0001.xhtml"));
    assert!(nav.contains("第二章"));

    let mut chapter = String::new();
    archive
        .by_name("OEBPS/chapter-0001.xhtml")
        .expect("chapter")
        .read_to_string(&mut chapter)
        .expect("read chapter");
    assert!(chapter.contains("<strong>正文 &amp; &lt;内容&gt;</strong>"));
    assert!(chapter.contains("images/image1.png"));
    assert!(chapter.contains("width:50%"));
    assert!(chapter.contains("单元格"));

    assert!(archive.by_name("OEBPS/images/image1.png").is_ok());

    let _ = std::fs::remove_dir_all(&storage.root);
}

#[test]
fn warns_and_skips_missing_image() {
    let storage = temp_storage();
    let document = EpubDocument {
        title: "作品".to_string(),
        author: None,
        language: "zh-CN".to_string(),
        chapters: vec![EpubChapter {
            title: "第一章".to_string(),
            volume_title: None,
            blocks: vec![Block::Image {
                src: "attachments/missing.png".to_string(),
                width_percent: None,
                align: Align::Left,
                alt: String::new(),
            }],
        }],
    };

    let result = render(&document, &storage).expect("render");

    assert_eq!(result.warnings.len(), 1);
    assert!(result.warnings[0].contains("missing.png"));

    let _ = std::fs::remove_dir_all(&storage.root);
}
