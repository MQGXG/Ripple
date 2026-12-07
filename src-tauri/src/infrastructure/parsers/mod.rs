pub mod epub;
mod epub_url;
pub mod txt;

pub use epub::{parse_epub, ParsedChapter, ParsedEpub};
pub use txt::{parse_text, ParsedText, ParsedTextChapter};
