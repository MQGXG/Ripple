pub mod docx;
pub mod epub;
pub mod epub_content;
mod epub_url;
pub mod txt;

pub use epub::{parse_epub, ParsedChapter, ParsedEpub};
pub use epub_content::parse_epub_content;
pub use txt::{parse_text, ParsedText, ParsedTextChapter};
