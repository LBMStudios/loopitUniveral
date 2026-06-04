use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Usuario {
    pub id_usuario: i64,
    pub username: String,
    pub nombre_completo: String,
    pub activo: bool,
    pub fecha_creacion: String,
}

/// Datos que se guardan en la sesión en memoria (sin contraseña).
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct SessionUser {
    pub id_usuario: i64,
    pub username: String,
    pub nombre_completo: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateUsuarioRequest {
    pub username: String,
    pub password: String,
    pub nombre_completo: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateUsuarioRequest {
    pub nombre_completo: String,
    pub password: Option<String>,
}
