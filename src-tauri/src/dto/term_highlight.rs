use serde::{Deserialize, Serialize};

use crate::domain::term_highlight::{ContentColorSettings, TermHighlight};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermHighlightDto {
    pub id: String,
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<TermHighlight> for TermHighlightDto {
    fn from(highlight: TermHighlight) -> Self {
        Self {
            id: highlight.id,
            book_id: highlight.book_id,
            color: highlight.color,
            terms: highlight.terms,
            created_at: highlight.created_at,
            updated_at: highlight.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTermHighlightInputDto {
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTermHighlightInputDto {
    pub id: String,
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentColorSettingsDto {
    pub enabled: bool,
    pub quote: bool,
    pub bracket: bool,
    pub punctuation: bool,
    pub number: bool,
    pub english: bool,
    pub marker: bool,
}

impl From<ContentColorSettings> for ContentColorSettingsDto {
    fn from(settings: ContentColorSettings) -> Self {
        Self {
            enabled: settings.enabled,
            quote: settings.quote,
            bracket: settings.bracket,
            punctuation: settings.punctuation,
            number: settings.number,
            english: settings.english,
            marker: settings.marker,
        }
    }
}

impl From<ContentColorSettingsDto> for ContentColorSettings {
    fn from(settings: ContentColorSettingsDto) -> Self {
        Self {
            enabled: settings.enabled,
            quote: settings.quote,
            bracket: settings.bracket,
            punctuation: settings.punctuation,
            number: settings.number,
            english: settings.english,
            marker: settings.marker,
        }
    }
}
