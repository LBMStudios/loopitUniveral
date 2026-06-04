use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct ResumeDebitoSello {
    pub id_sello: i64,
    pub sello_nombre: String,
    pub total_importe: f64,
    pub dia_corte: Option<i64>,
    pub dia_envio: Option<i64>,
}
