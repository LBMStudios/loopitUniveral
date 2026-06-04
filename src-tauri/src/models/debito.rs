use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Debito {
    pub id_debito: i64,
    pub id_contrato: i64,
    pub monto: f64,
    pub moneda: String,
    pub anio_mes: String,
    pub numero_cuota: i64,
    pub cuotas_totales: i64,
    pub estado: String,
    pub id_archivo_envio: Option<i64>,
    pub fecha_creacion: String,
    pub fecha_anulacion: Option<String>,
    // Campos enriquecidos (JOIN)
    pub cliente_nombre: Option<String>,
    pub ultimos4_digitos: Option<String>,
    pub sello_nombre: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DebitoFilters {
    pub estado: Option<String>,
    pub id_contrato: Option<i64>,
    pub anio_mes: Option<String>,
    pub id_archivo_envio: Option<i64>,
}
