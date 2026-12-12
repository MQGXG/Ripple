use serde::{Deserialize, Serialize};

use crate::domain::writer_sound::WriterSound;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterSoundDto {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    pub format: String,
    pub size_bytes: i64,
    pub created_at: String,
}

impl From<WriterSound> for WriterSoundDto {
    fn from(sound: WriterSound) -> Self {
        Self {
            id: sound.id,
            name: sound.name,
            relative_path: sound.relative_path,
            format: sound.format,
            size_bytes: sound.size_bytes,
            created_at: sound.created_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportWriterSoundInputDto {
    pub source_path: String,
    #[serde(default)]
    pub name: Option<String>,
}
