use serde::{Deserialize, Serialize};

/// Fila desnormalizada del JOIN Clientes ⟕ Tarjetas ⟕ Sellos.
/// Un cliente sin tarjetas genera una fila con los campos de tarjeta en None.
/// Nunca se expone el PAN completo.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct ClienteTarjetaRow {
    // ── Datos del cliente ─────────────────────────────────────────────────────
    pub id_cliente: i64,
    pub nombre_razon_social: String,
    pub tipo_documento: String,
    pub numero_documento: Option<String>,
    pub email: String,
    pub telefono: Option<String>,
    pub cliente_activo: bool,

    // ── Datos de la tarjeta (None si el cliente no tiene tarjetas) ─────────
    pub id_tarjeta: Option<i64>,
    pub ultimos4_digitos: Option<String>,
    pub id_sello: Option<i64>,
    pub sello_nombre: Option<String>,
    pub fecha_vencimiento: Option<String>,
    pub tarjeta_activa: Option<bool>,
    pub numero_adhesion: Option<String>,

    // ── Adhesiones activas del cliente (para indicador visual en la lista) ──
    pub cant_adhesiones: i64,
}
