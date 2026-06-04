use crate::{
    commands::auth::require_session,
    db::utils::hoy,
    error::{AppError, AppResult},
    models::debito::{Debito, DebitoFilters},
    AppState,
};
use rusqlite::params;

fn row_to_debito_detalle(r: &rusqlite::Row<'_>) -> rusqlite::Result<Debito> {
    Ok(Debito {
        id_debito: r.get(0)?,
        id_contrato: r.get(1)?,
        monto: r.get(2)?,
        moneda: r.get(3)?,
        anio_mes: r.get(4)?,
        numero_cuota: r.get(5)?,
        cuotas_totales: r.get(6)?,
        estado: r.get(7)?,
        id_archivo_envio: r.get(8)?,
        fecha_creacion: r.get(9)?,
        fecha_anulacion: r.get(10)?,
        // Campos de JOIN (pueden ser NULL si no hay JOIN)
        cliente_nombre: r.get(11).ok(),
        ultimos4_digitos: r.get(12).ok(),
        sello_nombre: r.get(13).ok(),
    })
}

/// Reemplaza: GET /api/debitos (con filtros opcionales)
/// Devuelve débitos enriquecidos con datos de cliente, tarjeta y sello.
#[tauri::command]
pub fn get_debitos(
    state: tauri::State<AppState>,
    filters: Option<DebitoFilters>,
) -> AppResult<Vec<Debito>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Query base con JOIN para datos enriquecidos
    let mut sql = String::from(
        "SELECT d.IdDebito, d.IdContrato, d.Monto, d.Moneda, d.AnioMes,
                d.NumeroCuota, d.CuotasTotales, d.Estado, d.IdArchivoEnvio,
                d.FechaCreacion, d.FechaAnulacion,
                cl.NombreRazonSocial AS ClienteNombre,
                t.Ultimos4Digitos,
                s.Nombre AS SelloNombre
         FROM debitos d
         JOIN contratos c  ON c.IdContrato = d.IdContrato
         JOIN clientes  cl ON cl.IdCliente  = c.IdCliente
         JOIN tarjetas  t  ON t.IdTarjeta   = c.IdTarjeta
         JOIN sellos    s  ON s.IdSello     = t.IdSello
         WHERE 1=1",
    );

    // Construir filtros dinámicamente usando parámetros posicionales
    // rusqlite no tiene parámetros nombrados inline, usamos un Vec de Box<dyn ToSql>
    let mut conditions: Vec<String> = Vec::new();
    let mut param_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref f) = filters {
        if let Some(ref estado) = f.estado {
            conditions.push(format!("d.Estado = ?{}", conditions.len() + 1));
            param_values.push(Box::new(estado.clone()));
        }
        if let Some(id_contrato) = f.id_contrato {
            conditions.push(format!("d.IdContrato = ?{}", conditions.len() + 1));
            param_values.push(Box::new(id_contrato));
        }
        if let Some(ref anio_mes) = f.anio_mes {
            conditions.push(format!("d.AnioMes = ?{}", conditions.len() + 1));
            param_values.push(Box::new(anio_mes.clone()));
        }
        if let Some(id_archivo) = f.id_archivo_envio {
            conditions.push(format!("d.IdArchivoEnvio = ?{}", conditions.len() + 1));
            param_values.push(Box::new(id_archivo));
        }
    }

    for cond in &conditions {
        sql.push_str(" AND ");
        sql.push_str(cond);
    }
    sql.push_str(" ORDER BY d.AnioMes, d.NumeroCuota");

    let mut stmt = db.prepare(&sql)?;

    let refs: Vec<&dyn rusqlite::types::ToSql> =
        param_values.iter().map(|b| b.as_ref()).collect();

    let items = stmt
        .query_map(refs.as_slice(), row_to_debito_detalle)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: POST /api/debitos/:id/anular
/// Regla de negocio: sólo se puede anular si Estado == 'Pendiente'.
#[tauri::command]
pub fn anular_debito(state: tauri::State<AppState>, id: i64) -> AppResult<Debito> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Verificar estado actual
    let estado: String = db
        .query_row(
            "SELECT Estado FROM debitos WHERE IdDebito = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Débito {} no encontrado", id)))?;

    if estado != "Pendiente" {
        return Err(AppError::BusinessRule(format!(
            "No se puede anular un débito en estado '{}'",
            estado
        )));
    }

    db.execute(
        "UPDATE debitos SET Estado = 'Anulado', FechaAnulacion = ?1 WHERE IdDebito = ?2",
        params![hoy(), id],
    )?;

    // Retornar el débito actualizado con detalle
    db.query_row(
        "SELECT d.IdDebito, d.IdContrato, d.Monto, d.Moneda, d.AnioMes,
                d.NumeroCuota, d.CuotasTotales, d.Estado, d.IdArchivoEnvio,
                d.FechaCreacion, d.FechaAnulacion,
                cl.NombreRazonSocial,
                t.Ultimos4Digitos,
                s.Nombre
         FROM debitos d
         JOIN contratos c  ON c.IdContrato = d.IdContrato
         JOIN clientes  cl ON cl.IdCliente  = c.IdCliente
         JOIN tarjetas  t  ON t.IdTarjeta   = c.IdTarjeta
         JOIN sellos    s  ON s.IdSello     = t.IdSello
         WHERE d.IdDebito = ?1",
        params![id],
        row_to_debito_detalle,
    )
    .map_err(|e| AppError::Database(e))
}
