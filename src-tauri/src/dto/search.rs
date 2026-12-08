use serde::{Deserialize, Serialize};

use crate::application::search::SearchResult;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchInputDto {
    pub query: String,
    #[serde(default)]
    pub limit: Option<u32>,
    #[serde(default)]
    pub work_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultDto {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub book_id: Option<String>,
    pub work_id: Option<String>,
    pub document_id: Option<String>,
}

impl From<SearchResult> for SearchResultDto {
    fn from(result: SearchResult) -> Self {
        Self {
            kind: result.kind,
            id: result.id,
            title: result.title,
            snippet: result.snippet,
            book_id: result.book_id,
            work_id: result.work_id,
            document_id: result.document_id,
        }
    }
}
