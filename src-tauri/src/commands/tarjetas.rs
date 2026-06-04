use crate::{
    commands::auth::require_session,
    crypto,
    error::{AppError, AppResult},
    models::tarjeta::{CreateTarjeta, Tarjeta, UpdateTarjeta},
    AppState,
};
use rusqlite::params;

fn validate_pan(pan: &str) -> AppResult<()> {
    if pan.len() != 16 || !pan.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::InvalidInput(
            "El número de tarjeta debe tener exactamente 16 dígitos numéricos".into(),
        ));
    }
    Ok(())
}

fn row_to_tarjeta(r: &rusqlite::Row<'_>) -> rusqlite::Result<Tarjeta> {
    Ok(Tarjeta {
        id_tarjeta: r.get(0)?,
        id_cliente: r.get(1)?,
        ultimos4_digitos: r.get(2)?,
        id_sello: r.get(3)?,
        fecha_vencimiento: r.get(4)?,
        activa: r.get::<_, i64>(5)? != 0,
    })
}

const SELECT_TARJETA: &str =
    "SELECT IdTarjeta, IdCliente, Ultimos4Digitos, IdSello, FechaVencimiento, Activa
     FROM tarjetas";

/// GET /api/tarjetas (opcionalmente filtrada por cliente)
#[tauri::command]
pub fn get_tarjetas(
    state: tauri::State<AppState>,
    id_cliente: Option<i64>,
) -> AppResult<Vec<Tarjeta>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let (sql, use_filter) = if id_cliente.is_some() {
        (
            format!("{} WHERE IdCliente = ?1 ORDER BY IdTarjeta", SELECT_TARJETA),
            true,
        )
    } else {
        (
            format!("{} ORDER BY IdTarjeta", SELECT_TARJETA),
            false,
        )
    };

    let mut stmt = db.prepare(&sql)?;

    let items = if use_filter {
        stmt.query_map(params![id_cliente.unwrap()], row_to_tarjeta)?
            .collect::<Result<Vec<_>, _>>()?
    } else {
        stmt.query_map([], row_to_tarjeta)?
            .collect::<Result<Vec<_>, _>>()?
    };

    Ok(items)
}

/// GET /api/tarjetas/:id
#[tauri::command]
pub fn get_tarjeta(state: tauri::State<AppState>, id: i64) -> AppResult<Tarjeta> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.query_row(
        &format!("{} WHERE IdTarjeta = ?1", SELECT_TARJETA),
        params![id],
        row_to_tarjeta,
    )
    .map_err(|_| AppError::NotFound(format!("Tarjeta {} no encontrada", id)))
}

/// POST /api/tarjetas
/// Recibe el PAN completo (16 dígitos), valida, cifra, hashea y almacena.
/// Falla con BusinessRule si el PAN ya existe (UNIQUE sobre PanHash).
#[tauri::command]
pub fn create_tarjeta(
    state: tauri::State<AppState>,
    payload: CreateTarjeta,
) -> AppResult<Tarjeta> {
    require_session(&state)?;
    validate_pan(&payload.numero_tarjeta)?;

    let ultimos4 = crypto::ultimos4(&payload.numero_tarjeta).to_string();
    let pan_hash = crypto::hash_pan(&payload.numero_tarjeta);
    let enc = crypto::encrypt_pan(&payload.numero_tarjeta)
        .map_err(|e| AppError::Io(e))?;

    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    db.execute(
        "INSERT INTO tarjetas (IdCliente, Ultimos4Digitos, NumeroTarjetaEnc, PanHash,
                               IdSello, FechaVencimiento, Activa)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            payload.id_cliente,
            ultimos4,
            enc,
            pan_hash,
            payload.id_sello,
            payload.fecha_vencimiento,
            payload.activa.unwrap_or(true) as i64,
        ],
    )
    .map_err(|e| {
        if crate::db::utils::es_violacion_unicidad(&e) {
            AppError::BusinessRule(format!(
                "La tarjeta ****{} ya está registrada en el sistema",
                ultimos4
            ))
        } else {
            AppError::Database(e)
        }
    })?;

    let id = db.last_insert_rowid();
    db.query_row(
        &format!("{} WHERE IdTarjeta = ?1", SELECT_TARJETA),
        params![id],
        row_to_tarjeta,
    )
    .map_err(|e| AppError::Database(e))
}

/// PUT /api/tarjetas/:id
/// Si `numero_tarjeta` se provee, re-cifra; si no, conserva el PAN existente.
#[tauri::command]
pub fn update_tarjeta(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateTarjeta,
) -> AppResult<Tarjeta> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let changes = if let Some(ref pan) = payload.numero_tarjeta {
        validate_pan(pan)?;
        let ultimos4 = crypto::ultimos4(pan).to_string();
        let pan_hash = crypto::hash_pan(pan);
        let enc = crypto::encrypt_pan(pan).map_err(|e| AppError::Io(e))?;

        db.execute(
            "UPDATE tarjetas SET IdCliente = ?1, Ultimos4Digitos = ?2,
                    NumeroTarjetaEnc = ?3, PanHash = ?4, IdSello = ?5,
                    FechaVencimiento = ?6, Activa = ?7
             WHERE IdTarjeta = ?8",
            params![
                payload.id_cliente,
                ultimos4,
                enc,
                pan_hash,
                payload.id_sello,
                payload.fecha_vencimiento,
                payload.activa as i64,
                id,
            ],
        )
        .map_err(|e| {
            if crate::db::utils::es_violacion_unicidad(&e) {
                AppError::BusinessRule(format!(
                    "La tarjeta ****{} ya está registrada en el sistema",
                    ultimos4
                ))
            } else {
                AppError::Database(e)
            }
        })?
    } else {
        db.execute(
            "UPDATE tarjetas SET IdCliente = ?1, IdSello = ?2,
                    FechaVencimiento = ?3, Activa = ?4
             WHERE IdTarjeta = ?5",
            params![
                payload.id_cliente,
                payload.id_sello,
                payload.fecha_vencimiento,
                payload.activa as i64,
                id,
            ],
        )?
    };

    if changes == 0 {
        return Err(AppError::NotFound(format!("Tarjeta {} no encontrada", id)));
    }

    db.query_row(
        &format!("{} WHERE IdTarjeta = ?1", SELECT_TARJETA),
        params![id],
        row_to_tarjeta,
    )
    .map_err(|e| AppError::Database(e))
}

/// PATCH /api/tarjetas/:id/activa
#[tauri::command]
pub fn toggle_tarjeta_activa(
    state: tauri::State<AppState>,
    id: i64,
    activa: bool,
) -> AppResult<Tarjeta> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let changes = db.execute(
        "UPDATE tarjetas SET Activa = ?1 WHERE IdTarjeta = ?2",
        params![activa as i64, id],
    )?;
    if changes == 0 {
        return Err(AppError::NotFound(format!("Tarjeta {} no encontrada", id)));
    }
    db.query_row(
        &format!("{} WHERE IdTarjeta = ?1", SELECT_TARJETA),
        params![id],
        row_to_tarjeta,
    )
    .map_err(|e| AppError::Database(e))
}

/// DELETE tarjeta — solo si no está vinculada a contratos activos
#[tauri::command]
pub fn delete_tarjeta(state: tauri::State<AppState>, id: i64) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let contratos: i64 = db.query_row(
        "SELECT COUNT(*) FROM contratos WHERE IdTarjeta = ?1",
        params![id],
        |r| r.get(0),
    )?;
    if contratos > 0 {
        return Err(AppError::BusinessRule(format!(
            "La tarjeta tiene {} contrato(s) asociado(s) y no puede eliminarse",
            contratos
        )));
    }

    let changes = db.execute("DELETE FROM tarjetas WHERE IdTarjeta = ?1", params![id])?;
    if changes == 0 {
        return Err(AppError::NotFound(format!("Tarjeta {} no encontrada", id)));
    }
    Ok(())
}
