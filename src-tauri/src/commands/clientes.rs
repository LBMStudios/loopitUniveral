use crate::{
    commands::auth::require_session,
    error::{AppError, AppResult},
    models::cliente::{Cliente, CreateCliente, UpdateCliente},
    AppState,
};
use rusqlite::params;

fn row_to_cliente(r: &rusqlite::Row<'_>) -> rusqlite::Result<Cliente> {
    Ok(Cliente {
        id_cliente: r.get(0)?,
        nombre_razon_social: r.get(1)?,
        tipo_documento: r.get(2)?,
        numero_documento: r.get(3)?,
        email: r.get(4)?,
        telefono: r.get(5)?,
        activo: r.get::<_, i64>(6)? != 0,
    })
}

const SELECT_CLIENTE: &str =
    "SELECT IdCliente, NombreRazonSocial, TipoDocumento, NumeroDocumento,
            Email, Telefono, Activo
     FROM clientes";

/// GET /api/clientes
#[tauri::command]
pub fn get_clientes(state: tauri::State<AppState>) -> AppResult<Vec<Cliente>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(&format!("{} ORDER BY NombreRazonSocial", SELECT_CLIENTE))?;
    let items = stmt
        .query_map([], row_to_cliente)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(items)
}

/// GET /api/clientes/:id
#[tauri::command]
pub fn get_cliente(state: tauri::State<AppState>, id: i64) -> AppResult<Cliente> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    db.query_row(
        &format!("{} WHERE IdCliente = ?1", SELECT_CLIENTE),
        params![id],
        row_to_cliente,
    )
    .map_err(|_| AppError::NotFound(format!("Cliente {} no encontrado", id)))
}

/// POST /api/clientes
#[tauri::command]
pub fn create_cliente(
    state: tauri::State<AppState>,
    payload: CreateCliente,
) -> AppResult<Cliente> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    db.execute(
        "INSERT INTO clientes (NombreRazonSocial, TipoDocumento, NumeroDocumento,
                               Email, Telefono, Activo)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            payload.nombre_razon_social,
            payload.tipo_documento,
            payload.numero_documento,
            payload.email,
            payload.telefono,
            payload.activo.unwrap_or(true) as i64,
        ],
    )?;

    let id = db.last_insert_rowid();
    db.query_row(
        &format!("{} WHERE IdCliente = ?1", SELECT_CLIENTE),
        params![id],
        row_to_cliente,
    )
    .map_err(|e| AppError::Database(e))
}

/// PUT /api/clientes/:id
#[tauri::command]
pub fn update_cliente(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateCliente,
) -> AppResult<Cliente> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let changes = db.execute(
        "UPDATE clientes SET NombreRazonSocial = ?1, TipoDocumento = ?2,
                NumeroDocumento = ?3, Email = ?4, Telefono = ?5, Activo = ?6
         WHERE IdCliente = ?7",
        params![
            payload.nombre_razon_social,
            payload.tipo_documento,
            payload.numero_documento,
            payload.email,
            payload.telefono,
            payload.activo as i64,
            id,
        ],
    )?;

    if changes == 0 {
        return Err(AppError::NotFound(format!("Cliente {} no encontrado", id)));
    }

    db.query_row(
        &format!("{} WHERE IdCliente = ?1", SELECT_CLIENTE),
        params![id],
        row_to_cliente,
    )
    .map_err(|e| AppError::Database(e))
}

/// PATCH /api/clientes/:id/activo
#[tauri::command]
pub fn toggle_cliente_activo(
    state: tauri::State<AppState>,
    id: i64,
    activo: bool,
) -> AppResult<Cliente> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let changes = db.execute(
        "UPDATE clientes SET Activo = ?1 WHERE IdCliente = ?2",
        params![activo as i64, id],
    )?;

    if changes == 0 {
        return Err(AppError::NotFound(format!("Cliente {} no encontrado", id)));
    }

    db.query_row(
        &format!("{} WHERE IdCliente = ?1", SELECT_CLIENTE),
        params![id],
        row_to_cliente,
    )
    .map_err(|e| AppError::Database(e))
}

/// DELETE cliente — solo si no tiene contratos activos ni tarjetas vinculadas
#[tauri::command]
pub fn delete_cliente(state: tauri::State<AppState>, id: i64) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Verificar que no tenga contratos
    let contratos: i64 = db.query_row(
        "SELECT COUNT(*) FROM contratos WHERE IdCliente = ?1",
        params![id],
        |r| r.get(0),
    )?;
    if contratos > 0 {
        return Err(AppError::BusinessRule(format!(
            "El cliente tiene {} contrato(s) asociado(s) y no puede eliminarse",
            contratos
        )));
    }

    // Verificar que no tenga tarjetas
    let tarjetas: i64 = db.query_row(
        "SELECT COUNT(*) FROM tarjetas WHERE IdCliente = ?1",
        params![id],
        |r| r.get(0),
    )?;
    if tarjetas > 0 {
        return Err(AppError::BusinessRule(format!(
            "El cliente tiene {} tarjeta(s) asociada(s). Elimínelas primero.",
            tarjetas
        )));
    }

    let changes = db.execute("DELETE FROM clientes WHERE IdCliente = ?1", params![id])?;
    if changes == 0 {
        return Err(AppError::NotFound(format!("Cliente {} no encontrado", id)));
    }
    Ok(())
}
