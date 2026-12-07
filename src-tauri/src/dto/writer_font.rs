use serde::{Deserialize, Serialize};

use crate::domain::writer_font::WriterFont;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterFontDto {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    pub format: String,
    pub size_bytes: i64,
    pub created_at: String,
}

impl From<WriterFont> for WriterFontDto {
    fn from(font: WriterFont) -> Self {
        Self {
            id: font.id,
            name: font.name,
            relative_path: font.relative_path,
            format: font.format,
            size_bytes: font.size_bytes,
            created_at: font.created_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportWriterFontInputDto {
    pub source_path: String,
    #[serde(default)]
    pub name: Option<String>,
}
