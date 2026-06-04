use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Cliente {
    pub id_cliente: i64,
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: Option<String>,
    pub email: String,
    pub telefono: Option<String>,
    pub activo: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateCliente {
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: Option<String>,
    pub email: String,
    pub telefono: Option<String>,
    pub activo: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateCliente {
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: Option<String>,
    pub email: String,
    pub telefono: Option<String>,
    pub activo: bool,
}
