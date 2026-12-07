use serde::{Deserialize, Serialize};

use crate::domain::term_highlight::{ContentColorSettings, TermHighlight};

#[derive(Serialize, Deserialize)]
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
    pub quote_color: String,
    pub bracket_color: String,
    pub punctuation_color: String,
    pub number_color: String,
    pub english_color: String,
    pub marker_color: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TermHighlightTransferInputDto {
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermHighlightExportResultDto {
    pub count: usize,
    pub path: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TermHighlightImportResultDto {
    pub imported: usize,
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
            quote_color: settings.quote_color,
            bracket_color: settings.bracket_color,
            punctuation_color: settings.punctuation_color,
            number_color: settings.number_color,
            english_color: settings.english_color,
            marker_color: settings.marker_color,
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
            quote_color: settings.quote_color,
            bracket_color: settings.bracket_color,
            punctuation_color: settings.punctuation_color,
            number_color: settings.number_color,
            english_color: settings.english_color,
            marker_color: settings.marker_color,
        }
    }
}
