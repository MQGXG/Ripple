#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermHighlight {
    pub id: String,
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentColorSettings {
    pub enabled: bool,
    pub quote: bool,
    pub bracket: bool,
    pub punctuation: bool,
    pub number: bool,
    pub english: bool,
    pub marker: bool,
}

impl Default for ContentColorSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            quote: true,
            bracket: true,
            punctuation: true,
            number: true,
            english: true,
            marker: true,
        }
    }
}
