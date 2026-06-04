use crate::{
    commands::auth::require_session,
    error::{AppError, AppResult},
    models::producto::{CreateProducto, Producto, UpdateProducto},
    AppState,
};
use rusqlite::params;

fn row_to_producto(r: &rusqlite::Row<'_>) -> rusqlite::Result<Producto> {
    Ok(Producto {
        id_producto: r.get(0)?,
        nombre_producto: r.get(1)?,
        moneda: r.get(2)?,
        factura_con_iva: r.get::<_, i64>(3)? != 0,
    })
}

/// Reemplaza: GET /api/products
#[tauri::command]
pub fn get_productos(state: tauri::State<AppState>) -> AppResult<Vec<Producto>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdProducto, NombreProducto, Moneda, FacturaConIVA
         FROM productos ORDER BY NombreProducto",
    )?;

    let items = stmt
        .query_map([], row_to_producto)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: GET /api/products/:id
#[tauri::command]
pub fn get_producto(state: tauri::State<AppState>, id: i64) -> AppResult<Producto> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.query_row(
        "SELECT IdProducto, NombreProducto, Moneda, FacturaConIVA FROM productos WHERE IdProducto = ?1",
        params![id],
        row_to_producto,
    )
    .map_err(|_| AppError::NotFound(format!("Producto {} no encontrado", id)))
}

/// Reemplaza: POST /api/products
#[tauri::command]
pub fn create_producto(
    state: tauri::State<AppState>,
    payload: CreateProducto,
) -> AppResult<Producto> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    db.execute(
        "INSERT INTO productos (NombreProducto, Moneda, FacturaConIVA) VALUES (?1, ?2, ?3)",
        params![payload.nombre_producto, payload.moneda, payload.factura_con_iva as i64],
    )?;

    let id = db.last_insert_rowid();

    db.query_row(
        "SELECT IdProducto, NombreProducto, Moneda, FacturaConIVA FROM productos WHERE IdProducto = ?1",
        params![id],
        row_to_producto,
    )
    .map_err(|e| AppError::Database(e))
}

/// Reemplaza: PUT /api/products/:id
#[tauri::command]
pub fn update_producto(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateProducto,
) -> AppResult<Producto> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let changes = db.execute(
        "UPDATE productos SET NombreProducto = ?1, Moneda = ?2, FacturaConIVA = ?3
         WHERE IdProducto = ?4",
        params![payload.nombre_producto, payload.moneda, payload.factura_con_iva as i64, id],
    )?;

    if changes == 0 {
        return Err(AppError::NotFound(format!("Producto {} no encontrado", id)));
    }

    db.query_row(
        "SELECT IdProducto, NombreProducto, Moneda, FacturaConIVA FROM productos WHERE IdProducto = ?1",
        params![id],
        row_to_producto,
    )
    .map_err(|e| AppError::Database(e))
}

/// Reemplaza: DELETE /api/products/:id
#[tauri::command]
pub fn delete_producto(state: tauri::State<AppState>, id: i64) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let changes = db.execute("DELETE FROM productos WHERE IdProducto = ?1", params![id])?;

    if changes == 0 {
        return Err(AppError::NotFound(format!("Producto {} no encontrado", id)));
    }

    Ok(())
}
