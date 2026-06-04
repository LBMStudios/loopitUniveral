use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Sello {
    pub id_sello: i64,
    pub nombre: String,
    pub cod_pesos: Option<String>,
    pub cod_dolares: Option<String>,
    pub cod_empresa: Option<String>,
    pub cod_sucursal: Option<String>,
    pub dia_corte: Option<i64>,
    pub dia_envio_txt: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SelloInput {
    pub nombre: String,
    pub cod_pesos: Option<String>,
    pub cod_dolares: Option<String>,
    pub cod_empresa: Option<String>,
    pub cod_sucursal: Option<String>,
    pub dia_corte: Option<i64>,
    pub dia_envio_txt: Option<i64>,
}
