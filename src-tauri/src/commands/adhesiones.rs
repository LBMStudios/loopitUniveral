/// commands/adhesiones.rs
///
/// CRUD de AdhesionDebito.
///
/// Invariantes enforceados aquí (además del UNIQUE en DB):
///   - IdCliente debe existir.
///   - IdSello debe existir.
///   - IdTarjeta, si presente, debe pertenecer al mismo IdCliente que la adhesión.
use crate::{
    commands::auth::require_session,
    db::utils::hoy,
    error::{AppError, AppResult},
    models::adhesion_debito::{AdhesionDebito, CreateAdhesion, EstadoAdhesion, UpdateAdhesion},
    AppState,
};
use rusqlite::params;

fn row_to_adhesion(r: &rusqlite::Row<'_>) -> rusqlite::Result<AdhesionDebito> {
    Ok(AdhesionDebito {
        id_adhesion:     r.get(0)?,
        id_cliente:      r.get(1)?,
        numero_adhesion: r.get(2)?,
        id_tarjeta:      r.get(3)?,
        id_sello:        r.get(4)?,
        sello_nombre:    r.get(5)?,
        estado:          r.get(6)?,
        fecha_alta:      r.get(7)?,
    })
}

#[tauri::command]
pub fn get_adhesiones(
    state: tauri::State<AppState>,
    id_cliente: Option<i64>,
) -> AppResult<Vec<AdhesionDebito>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let items = if let Some(id) = id_cliente {
        let mut stmt = db.prepare(
            "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                    a.IdSello, s.Nombre, a.Estado, a.FechaAlta
             FROM adhesiones_debito a
             JOIN sellos s ON s.IdSello = a.IdSello
             WHERE a.IdCliente = ?1
             ORDER BY a.IdSello, a.NumeroAdhesion",
        )?;
        let v = stmt.query_map(params![id], row_to_adhesion)?
            .collect::<Result<Vec<_>, _>>()?;
        v
    } else {
        let mut stmt = db.prepare(
            "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                    a.IdSello, s.Nombre, a.Estado, a.FechaAlta
             FROM adhesiones_debito a
             JOIN sellos s ON s.IdSello = a.IdSello
             ORDER BY a.IdCliente, a.IdSello, a.NumeroAdhesion",
        )?;
        let v = stmt.query_map([], row_to_adhesion)?
            .collect::<Result<Vec<_>, _>>()?;
        v
    };

    Ok(items)
}

#[tauri::command]
pub fn get_adhesion(state: tauri::State<AppState>, id: i64) -> AppResult<AdhesionDebito> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    db.query_row(
        "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                a.IdSello, s.Nombre, a.Estado, a.FechaAlta
         FROM adhesiones_debito a
         JOIN sellos s ON s.IdSello = a.IdSello
         WHERE a.IdAdhesion = ?1",
        params![id],
        row_to_adhesion,
    )
    .map_err(|_| AppError::NotFound(format!("Adhesión {} no encontrada", id)))
}

#[tauri::command]
pub fn create_adhesion(
    state: tauri::State<AppState>,
    payload: CreateAdhesion,
) -> AppResult<AdhesionDebito> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let existe: bool = db.query_row(
        "SELECT COUNT(*) FROM clientes WHERE IdCliente = ?1",
        params![payload.id_cliente],
        |r| r.get::<_, i64>(0),
    ).map(|c| c > 0)?;
    if !existe {
        return Err(AppError::NotFound(
            format!("Cliente {} no encontrado", payload.id_cliente),
        ));
    }

    let existe: bool = db.query_row(
        "SELECT COUNT(*) FROM sellos WHERE IdSello = ?1",
        params![payload.id_sello],
        |r| r.get::<_, i64>(0),
    ).map(|c| c > 0)?;
    if !existe {
        return Err(AppError::NotFound(
            format!("Sello {} no encontrado", payload.id_sello),
        ));
    }

    if let Some(id_tarjeta) = payload.id_tarjeta {
        let id_cliente_tarjeta: Option<i64> = db
            .query_row(
                "SELECT IdCliente FROM tarjetas WHERE IdTarjeta = ?1",
                params![id_tarjeta],
                |r| r.get(0),
            )
            .ok();
        match id_cliente_tarjeta {
            None => return Err(AppError::NotFound(
                format!("Tarjeta {} no encontrada", id_tarjeta),
            )),
            Some(tc) if tc != payload.id_cliente => return Err(AppError::BusinessRule(
                format!("La tarjeta {} no pertenece al cliente {}", id_tarjeta, payload.id_cliente),
            )),
            _ => {}
        }
    }

    db.execute(
        "INSERT INTO adhesiones_debito
           (IdCliente, NumeroAdhesion, IdTarjeta, IdSello, Estado, FechaAlta)
         VALUES (?1, ?2, ?3, ?4, 'Activa', ?5)",
        params![
            payload.id_cliente,
            payload.numero_adhesion,
            payload.id_tarjeta,
            payload.id_sello,
            hoy(),
        ],
    )
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            AppError::BusinessRule(
                "Ya existe una adhesión con ese número para este cliente y sello".into(),
            )
        } else {
            AppError::Database(e)
        }
    })?;

    let id = db.last_insert_rowid();
    db.query_row(
        "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                a.IdSello, s.Nombre, a.Estado, a.FechaAlta
         FROM adhesiones_debito a
         JOIN sellos s ON s.IdSello = a.IdSello
         WHERE a.IdAdhesion = ?1",
        params![id],
        row_to_adhesion,
    )
    .map_err(AppError::Database)
}

#[tauri::command]
pub fn update_adhesion(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateAdhesion,
) -> AppResult<AdhesionDebito> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let id_cliente: i64 = db
        .query_row(
            "SELECT IdCliente FROM adhesiones_debito WHERE IdAdhesion = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Adhesión {} no encontrada", id)))?;

    let existe: bool = db.query_row(
        "SELECT COUNT(*) FROM sellos WHERE IdSello = ?1",
        params![payload.id_sello],
        |r| r.get::<_, i64>(0),
    ).map(|c| c > 0)?;
    if !existe {
        return Err(AppError::NotFound(
            format!("Sello {} no encontrado", payload.id_sello),
        ));
    }

    if let Some(id_tarjeta) = payload.id_tarjeta {
        let id_cliente_tarjeta: Option<i64> = db
            .query_row(
                "SELECT IdCliente FROM tarjetas WHERE IdTarjeta = ?1",
                params![id_tarjeta],
                |r| r.get(0),
            )
            .ok();
        match id_cliente_tarjeta {
            None => return Err(AppError::NotFound(
                format!("Tarjeta {} no encontrada", id_tarjeta),
            )),
            Some(tc) if tc != id_cliente => return Err(AppError::BusinessRule(
                format!("La tarjeta {} no pertenece al cliente {}", id_tarjeta, id_cliente),
            )),
            _ => {}
        }
    }

    db.execute(
        "UPDATE adhesiones_debito
         SET NumeroAdhesion = ?1, IdTarjeta = ?2, IdSello = ?3
         WHERE IdAdhesion = ?4",
        params![payload.numero_adhesion, payload.id_tarjeta, payload.id_sello, id],
    )
    .map_err(|e| {
        if e.to_string().contains("UNIQUE") {
            AppError::BusinessRule(
                "Ya existe una adhesión con ese número para este cliente y sello".into(),
            )
        } else {
            AppError::Database(e)
        }
    })?;

    db.query_row(
        "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                a.IdSello, s.Nombre, a.Estado, a.FechaAlta
         FROM adhesiones_debito a
         JOIN sellos s ON s.IdSello = a.IdSello
         WHERE a.IdAdhesion = ?1",
        params![id],
        row_to_adhesion,
    )
    .map_err(AppError::Database)
}

#[tauri::command]
pub fn toggle_adhesion_activa(
    state: tauri::State<AppState>,
    id: i64,
    activa: bool,
) -> AppResult<AdhesionDebito> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let estado = if activa {
        EstadoAdhesion::Activa
    } else {
        EstadoAdhesion::Inactiva
    };

    let rows = db.execute(
        "UPDATE adhesiones_debito SET Estado = ?1 WHERE IdAdhesion = ?2",
        params![estado, id],
    )?;
    if rows == 0 {
        return Err(AppError::NotFound(format!("Adhesión {} no encontrada", id)));
    }

    db.query_row(
        "SELECT a.IdAdhesion, a.IdCliente, a.NumeroAdhesion, a.IdTarjeta,
                a.IdSello, s.Nombre, a.Estado, a.FechaAlta
         FROM adhesiones_debito a
         JOIN sellos s ON s.IdSello = a.IdSello
         WHERE a.IdAdhesion = ?1",
        params![id],
        row_to_adhesion,
    )
    .map_err(AppError::Database)
}

#[tauri::command]
pub fn delete_adhesion(state: tauri::State<AppState>, id: i64) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let rows = db.execute(
        "DELETE FROM adhesiones_debito WHERE IdAdhesion = ?1",
        params![id],
    )?;
    if rows == 0 {
        return Err(AppError::NotFound(format!("Adhesión {} no encontrada", id)));
    }
    Ok(())
}
