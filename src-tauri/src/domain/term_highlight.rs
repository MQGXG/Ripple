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
    pub quote_color: String,
    pub bracket_color: String,
    pub punctuation_color: String,
    pub number_color: String,
    pub english_color: String,
    pub marker_color: String,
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
            quote_color: "cinnabar".to_string(),
            bracket_color: "azure".to_string(),
            punctuation_color: "teal".to_string(),
            number_color: "amber".to_string(),
            english_color: "indigo".to_string(),
            marker_color: "plum".to_string(),
        }
    }
}
