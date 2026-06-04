/// models/adhesion_debito.rs
///
/// AdhesionDebito — autorización de débito recurrente de un cliente.
///
/// Relaciones:
///   Cliente 1 ──N AdhesionDebito
///   Tarjeta  1 ──0..N AdhesionDebito  (IdTarjeta nullable)
///
/// Invariantes (enforceados en commands/adhesiones.rs):
///   - IdCliente debe existir.
///   - IdTarjeta, si presente, debe pertenecer al mismo IdCliente.
///   - UNIQUE(IdCliente, IdSello, NumeroAdhesion) en DB.
///
/// TODO: IdSello actúa como proxy del adquirente/red-de-pago.
/// Ver comentario en schema.rs sobre la distinción futura sello vs. adquirente.
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Estado de una adhesión de débito.
/// Se serializa como string "Activa"/"Inactiva" tanto hacia JSON (serde)
/// como hacia SQLite (rusqlite), igual que el CHECK constraint en la tabla.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EstadoAdhesion {
    Activa,
    Inactiva,
}

impl ToSql for EstadoAdhesion {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        let s = match self {
            EstadoAdhesion::Activa => "Activa",
            EstadoAdhesion::Inactiva => "Inactiva",
        };
        Ok(s.into())
    }
}

impl FromSql for EstadoAdhesion {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "Activa" => Ok(EstadoAdhesion::Activa),
            "Inactiva" => Ok(EstadoAdhesion::Inactiva),
            other => Err(FromSqlError::Other(
                format!("EstadoAdhesion inválido: '{}'", other).into(),
            )),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AdhesionDebito {
    pub id_adhesion: i64,
    pub id_cliente: i64,
    pub numero_adhesion: String,
    pub id_tarjeta: Option<i64>,
    pub id_sello: i64,
    pub sello_nombre: String,
    pub estado: EstadoAdhesion,
    pub fecha_alta: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CreateAdhesion {
    pub id_cliente: i64,
    pub numero_adhesion: String,
    pub id_tarjeta: Option<i64>,
    pub id_sello: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UpdateAdhesion {
    pub numero_adhesion: String,
    pub id_tarjeta: Option<i64>,
    pub id_sello: i64,
}
