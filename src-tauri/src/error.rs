use thiserror::Error;

/// Errores de aplicación. Se serializan como string para Tauri.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error de base de datos: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("No encontrado: {0}")]
    NotFound(String),

    #[error("Entrada inválida: {0}")]
    InvalidInput(String),

    #[error("No autorizado")]
    Unauthorized,

    #[error("Regla de negocio: {0}")]
    BusinessRule(String),

    #[error("Error de E/S: {0}")]
    Io(String),
}

/// Serialización como string plano para que el frontend reciba el mensaje de error.
impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
