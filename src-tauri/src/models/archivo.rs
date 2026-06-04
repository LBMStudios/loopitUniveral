use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct ArchivoEnvio {
    pub id_archivo_envio: i64,
    pub id_sello: Option<i64>,
    pub anio_mes: String,
    pub fecha_generacion: String,
    pub nombre_archivo: String,
    pub cantidad_debitos: i64,
    pub monto_total: f64,
    pub sello_nombre: Option<String>,
    pub tipo: String,
    pub estado: String,
    pub fecha_envio: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct GenerarEnvioRequest {
    pub anio: i32,
    pub mes: u32,
    pub id_sello: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct GenerarEnvioResponse {
    pub id_archivo_envio: i64,
    pub cantidad_debitos: usize,
    pub monto_total: f64,
    pub nombre_archivo: String,
}
