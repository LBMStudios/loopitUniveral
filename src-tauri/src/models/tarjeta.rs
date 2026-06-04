use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Tarjeta {
    pub id_tarjeta: i64,
    pub id_cliente: i64,
    pub ultimos4_digitos: String,
    pub id_sello: i64,
    pub fecha_vencimiento: String,
    pub activa: bool,
}

/// Payload para crear una tarjeta. Recibe el número completo (16 dígitos)
/// en lugar de solo los últimos 4.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateTarjeta {
    pub id_cliente: i64,
    /// PAN de 16 dígitos numéricos. El backend valida, cifra y deriva Ultimos4Digitos.
    pub numero_tarjeta: String,
    pub id_sello: i64,
    pub fecha_vencimiento: String,
    pub activa: Option<bool>,
}

/// Payload para actualizar una tarjeta.
/// `numero_tarjeta` es opcional: si se omite se conserva el PAN existente.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateTarjeta {
    pub id_cliente: i64,
    pub numero_tarjeta: Option<String>,
    pub id_sello: i64,
    pub fecha_vencimiento: String,
    pub activa: bool,
}
