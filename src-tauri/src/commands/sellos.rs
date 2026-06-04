use crate::{
    commands::auth::require_session,
    error::{AppError, AppResult},
    models::sello::{Sello, SelloInput},
    AppState,
};
use rusqlite::params;

fn row_to_sello(r: &rusqlite::Row<'_>) -> rusqlite::Result<Sello> {
    Ok(Sello {
        id_sello: r.get(0)?,
        nombre: r.get(1)?,
        cod_pesos: r.get(2)?,
        cod_dolares: r.get(3)?,
        cod_empresa: r.get(4)?,
        cod_sucursal: r.get(5)?,
        dia_corte: r.get(6)?,
        dia_envio_txt: r.get(7)?,
    })
}

/// Reemplaza: GET /api/sellos
#[tauri::command]
pub fn get_sellos(state: tauri::State<AppState>) -> AppResult<Vec<Sello>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdSello, Nombre, CodPesos, CodDolares, CodEmpresa,
                CodSucursal, DiaCorte, DiaEnvioTxt
         FROM sellos ORDER BY Nombre",
    )?;

    let items = stmt
        .query_map([], row_to_sello)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: GET /api/sellos/:id
#[tauri::command]
pub fn get_sello(state: tauri::State<AppState>, id: i64) -> AppResult<Sello> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.query_row(
        "SELECT IdSello, Nombre, CodPesos, CodDolares, CodEmpresa,
                CodSucursal, DiaCorte, DiaEnvioTxt
         FROM sellos WHERE IdSello = ?1",
        params![id],
        row_to_sello,
    )
    .map_err(|_| AppError::NotFound(format!("Sello {} no encontrado", id)))
}

/// Reemplaza: POST /api/sellos
#[tauri::command]
pub fn create_sello(state: tauri::State<AppState>, payload: SelloInput) -> AppResult<Sello> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.execute(
        "INSERT INTO sellos (Nombre, CodPesos, CodDolares, CodEmpresa, CodSucursal, DiaCorte, DiaEnvioTxt)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            payload.nombre,
            payload.cod_pesos,
            payload.cod_dolares,
            payload.cod_empresa,
            payload.cod_sucursal,
            payload.dia_corte,
            payload.dia_envio_txt,
        ],
    )?;
    let id = db.last_insert_rowid();
    db.query_row(
        "SELECT IdSello, Nombre, CodPesos, CodDolares, CodEmpresa,
                CodSucursal, DiaCorte, DiaEnvioTxt
         FROM sellos WHERE IdSello = ?1",
        params![id],
        row_to_sello,
    )
    .map_err(|e| AppError::Database(e))
}

/// Reemplaza: PUT /api/sellos/:id
#[tauri::command]
pub fn update_sello(state: tauri::State<AppState>, id: i64, payload: SelloInput) -> AppResult<Sello> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let changes = db.execute(
        "UPDATE sellos SET Nombre = ?1, CodPesos = ?2, CodDolares = ?3,
                CodEmpresa = ?4, CodSucursal = ?5, DiaCorte = ?6, DiaEnvioTxt = ?7
         WHERE IdSello = ?8",
        params![
            payload.nombre,
            payload.cod_pesos,
            payload.cod_dolares,
            payload.cod_empresa,
            payload.cod_sucursal,
            payload.dia_corte,
            payload.dia_envio_txt,
            id,
        ],
    )?;
    if changes == 0 {
        return Err(AppError::NotFound(format!("Sello {} no encontrado", id)));
    }
    db.query_row(
        "SELECT IdSello, Nombre, CodPesos, CodDolares, CodEmpresa,
                CodSucursal, DiaCorte, DiaEnvioTxt
         FROM sellos WHERE IdSello = ?1",
        params![id],
        row_to_sello,
    )
    .map_err(|e| AppError::Database(e))
}

/// Reemplaza: DELETE /api/sellos/:id
#[tauri::command]
pub fn delete_sello(state: tauri::State<AppState>, id: i64) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let changes = db.execute("DELETE FROM sellos WHERE IdSello = ?1", params![id])?;
    if changes == 0 {
        return Err(AppError::NotFound(format!("Sello {} no encontrado", id)));
    }
    Ok(())
}
