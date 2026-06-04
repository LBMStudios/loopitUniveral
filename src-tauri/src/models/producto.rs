use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(rename_all = "PascalCase")]
pub struct Producto {
    pub id_producto: i64,
    pub nombre_producto: String,
    pub moneda: String,
    #[serde(rename = "FacturaConIVA")]
    pub factura_con_iva: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateProducto {
    pub nombre_producto: String,
    pub moneda: String,
    #[serde(rename = "FacturaConIVA")]
    pub factura_con_iva: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateProducto {
    pub nombre_producto: String,
    pub moneda: String,
    #[serde(rename = "FacturaConIVA")]
    pub factura_con_iva: bool,
}
