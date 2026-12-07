use serde::Serialize;

/// 统一应用错误。command 返回 `Result<T, AppError>` 时，前端收到
/// `{ code, message, details }` 结构，按 code 分流，不解析 message。
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("数据库错误：{0}")]
    Database(#[from] sqlx::Error),

    #[error("数据库迁移失败：{0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("文件系统错误：{0}")]
    Io(#[from] std::io::Error),

    #[error("数据序列化错误：{0}")]
    Serialization(#[from] serde_json::Error),

    #[error("{message}")]
    #[allow(dead_code)]
    Business {
        code: &'static str,
        message: String,
        details: Option<serde_json::Value>,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ErrorPayload {
    code: String,
    message: String,
    details: Option<serde_json::Value>,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            AppError::Database(_) => "SYSTEM_DATABASE_ERROR",
            AppError::Migration(_) => "SYSTEM_MIGRATION_ERROR",
            AppError::Io(_) => "SYSTEM_IO_ERROR",
            AppError::Serialization(_) => "SYSTEM_SERIALIZATION_ERROR",
            AppError::Business { code, .. } => code,
        }
    }

    #[allow(dead_code)]
    pub fn business(code: &'static str, message: impl Into<String>) -> Self {
        AppError::Business {
            code,
            message: message.into(),
            details: None,
        }
    }

    #[allow(dead_code)]
    pub fn business_with_details(
        code: &'static str,
        message: impl Into<String>,
        details: serde_json::Value,
    ) -> Self {
        AppError::Business {
            code,
            message: message.into(),
            details: Some(details),
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ErrorPayload {
            code: self.code().to_string(),
            message: self.to_string(),
            details: match self {
                AppError::Business { details, .. } => details.clone(),
                _ => None,
            },
        }
        .serialize(serializer)
    }
}
