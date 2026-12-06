#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct TagUsage {
    pub tag: Tag,
    pub excerpt_count: i64,
}
