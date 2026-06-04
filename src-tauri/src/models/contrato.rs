use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Contrato {
    pub id_contrato: i64,
    pub id_cliente: i64,
    pub id_tarjeta: i64,
    pub monto: f64,
    pub moneda: String,
    pub vigencia_desde: String,
    pub vigencia_hasta: Option<String>,
    pub cantidad_cuotas: i64,
    pub activo: bool,
    pub nro_socio: Option<String>,
    pub comentario: Option<String>,
    pub multi_voucher: bool,
    pub vendedora: Option<String>,
}

/// Línea de contrato (producto + voucher + importe).
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct ContratoLinea {
    pub id_contrato_linea: i64,
    pub id_contrato: i64,
    pub id_producto: i64,
    pub voucher: String,
    pub importe: f64,
    pub fecha_creacion: String,
}

/// Payload de línea usado en creación/actualización (sin IDs).
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct LineaInput {
    pub id_producto: i64,
    pub voucher: String,
    pub importe: f64,
}

// ─── Payloads de creación ────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateContrato {
    pub id_cliente: i64,
    pub id_tarjeta: i64,
    pub lineas: Vec<LineaInput>,
    pub moneda: String,
    pub vigencia_desde: String,
    pub cantidad_cuotas: i64,
    pub activo: Option<bool>,
    pub nro_socio: Option<String>,
    pub comentario: Option<String>,
    pub multi_voucher: Option<bool>,
    pub vendedora: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateContrato {
    pub id_cliente: i64,
    pub id_tarjeta: i64,
    pub lineas: Vec<LineaInput>,
    pub moneda: String,
    pub vigencia_desde: String,
    pub activo: bool,
    pub nro_socio: Option<String>,
    pub comentario: Option<String>,
    pub multi_voucher: Option<bool>,
    pub vendedora: Option<String>,
}

/// Payload de creación "completo": cliente + tarjeta + contrato en una transacción.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateContratoCompleto {
    // Datos del cliente
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: String,
    pub email: String,
    pub telefono: Option<String>,
    // Datos de la tarjeta
    pub ultimos4_digitos: String,
    pub id_sello: i64,
    pub fecha_vencimiento: String,
    // Datos del contrato
    pub lineas: Vec<LineaInput>,
    pub moneda: String,
    pub vigencia_desde: String,
    pub cantidad_cuotas: i64,
    pub activo: Option<bool>,
    pub nro_socio: Option<String>,
    pub comentario: Option<String>,
    pub multi_voucher: Option<bool>,
    pub vendedora: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateContratoCompleto {
    // Datos del cliente
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: String,
    pub email: String,
    pub telefono: Option<String>,
    // Datos de la tarjeta
    pub ultimos4_digitos: String,
    pub id_sello: i64,
    pub fecha_vencimiento: String,
    // Datos del contrato
    pub lineas: Vec<LineaInput>,
    pub moneda: String,
    pub vigencia_desde: String,
    pub activo: bool,
    pub nro_socio: Option<String>,
    pub comentario: Option<String>,
    pub multi_voucher: Option<bool>,
    pub vendedora: Option<String>,
}

// ─── Resultados ──────────────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateContratoResult {
    pub id: i64,
    pub debitos_generados: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateContratoResult {
    pub contrato: Contrato,
    pub debitos_actualizados: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct SetActivoResult {
    pub contrato: Contrato,
    pub debitos_anulados: i64,
}
