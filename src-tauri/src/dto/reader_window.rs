use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderWindowOpenedDto {
    pub label: String,
    pub created: bool,
}
