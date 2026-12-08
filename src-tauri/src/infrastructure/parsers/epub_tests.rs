use super::*;
use crate::infrastructure::parsers::parse_epub_content;
use std::io::Write;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn temp_epub(entries: &[(&str, &str)]) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("ripple-epub-{}.epub", Uuid::new_v4()));
    let file = File::create(&path).expect("create epub");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    for (name, content) in entries {
        writer.start_file(*name, options).expect("zip entry");
        writer.write_all(content.as_bytes()).expect("write entry");
    }

    writer.finish().expect("finish zip");
    path
}

const CONTAINER: &str = r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#;

#[test]
fn parses_ncx_nested_toc_for_epub2() {
    let opf = r#"<?xml version="1.0"?>
<package version="2.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>旧式之书</dc:title>
  </metadata>
  <manifest>
    <item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine toc="ncx">
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;
    let ncx = r#"<?xml version="1.0"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/">
  <navMap>
    <navPoint id="n1">
      <navLabel><text>第一章</text></navLabel>
      <content src="ch1.xhtml"/>
      <navPoint id="n2">
        <navLabel><text>第一节</text></navLabel>
        <content src="ch1.xhtml#s1"/>
      </navPoint>
    </navPoint>
    <navPoint id="n3">
      <navLabel><text>第二章</text></navLabel>
      <content src="ch2.xhtml"/>
    </navPoint>
  </navMap>
</ncx>"#;
    let path = temp_epub(&[
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", opf),
        ("OEBPS/toc.ncx", ncx),
    ]);

    let parsed = parse_epub(&path).expect("parse");
    assert_eq!(parsed.title, "旧式之书");
    assert_eq!(parsed.chapters.len(), 3);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[1].title, "第一节");
    assert_eq!(parsed.chapters[1].level, 1);
    assert_eq!(parsed.chapters[2].title, "第二章");
    assert_eq!(parsed.chapters[2].level, 0);

    let _ = std::fs::remove_file(path);
}

#[test]
fn falls_back_to_spine_without_toc() {
    let opf = r#"<?xml version="1.0"?>
<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>无目录之书</dc:title>
  </metadata>
  <manifest>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;
    let path = temp_epub(&[
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", opf),
    ]);

    let parsed = parse_epub(&path).expect("parse");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].href.as_deref(), Some("ch1.xhtml"));
    assert_eq!(parsed.chapters[1].title, "ch2");

    let _ = std::fs::remove_file(path);
}

#[test]
fn resolves_zip_paths_and_percent_encoding() {
    assert_eq!(
        resolve_zip_path("OEBPS/text", "../nav.xhtml"),
        "OEBPS/nav.xhtml"
    );
    assert_eq!(
        resolve_zip_path("OEBPS/text", "ch%201.xhtml"),
        "OEBPS/text/ch 1.xhtml"
    );
    assert_eq!(resolve_zip_path("OEBPS", "/root.xhtml"), "root.xhtml");
}

#[test]
fn extracts_epub_content_in_spine_order() {
    let opf = r#"<?xml version="1.0"?>
<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>测试之书</dc:title>
    <dc:creator>张三</dc:creator>
    <dc:description>一本测试书</dc:description>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#;
    let nav = r#"<?xml version="1.0"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
  <body>
    <nav epub:type="toc">
      <ol>
        <li><a href="ch1.xhtml">第一章</a></li>
        <li><a href="ch2.xhtml">第二章</a></li>
      </ol>
    </nav>
  </body>
</html>"#;
    let ch1 = r#"<html><body><h1>第一章</h1><p>正文一</p><p>第二段</p><img src="a.png" alt="图"/></body></html>"#;
    let ch2 = r#"<html><body><h1>第二章</h1><p>正文二</p><script>bad()</script></body></html>"#;

    let path = temp_epub(&[
        ("META-INF/container.xml", CONTAINER),
        ("OEBPS/content.opf", opf),
        ("OEBPS/nav.xhtml", nav),
        ("OEBPS/ch1.xhtml", ch1),
        ("OEBPS/ch2.xhtml", ch2),
    ]);

    let parsed = parse_epub_content(&path).expect("content");
    assert_eq!(parsed.title, "测试之书");
    assert_eq!(parsed.authors, vec!["张三".to_string()]);
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[0].text, "正文一\n第二段");
    assert_eq!(parsed.chapters[1].text, "正文二");
    assert!(parsed
        .warnings
        .iter()
        .any(|warning| warning.contains("图片")));

    let _ = std::fs::remove_file(path);
}
