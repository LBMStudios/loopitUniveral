use crate::{
    db::utils::hoy,
    error::{AppError, AppResult},
    models::usuario::{CreateUsuarioRequest, LoginRequest, SessionUser, UpdateUsuarioRequest, Usuario},
    AppState,
};
use rusqlite::params;

/// Autentica al usuario y almacena la sesión en memoria.
/// Reemplaza: POST /api/auth/login + JWT
#[tauri::command]
pub fn login(
    state: tauri::State<AppState>,
    payload: LoginRequest,
) -> AppResult<SessionUser> {
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let row = db
        .query_row(
            "SELECT IdUsuario, Username, PasswordHash, NombreCompleto, Activo
             FROM usuarios WHERE Username = ?1",
            params![payload.username],
            |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            },
        )
        .map_err(|_| AppError::Unauthorized)?;

    let (id, username, hash, nombre, activo) = row;

    if activo == 0 {
        return Err(AppError::Unauthorized);
    }

    let valid = bcrypt::verify(&payload.password, &hash)
        .map_err(|e| AppError::Io(e.to_string()))?;

    if !valid {
        return Err(AppError::Unauthorized);
    }

    let session_user = SessionUser {
        id_usuario: id,
        username,
        nombre_completo: nombre,
    };

    // Guardar sesión en estado compartido
    let mut session = state.session.lock().map_err(|_| AppError::Io("Lock session".into()))?;
    *session = Some(session_user.clone());

    Ok(session_user)
}

/// Cierra sesión y limpia el estado en memoria.
/// Reemplaza: el cliente simplemente borraba el JWT del localStorage.
#[tauri::command]
pub fn logout(state: tauri::State<AppState>) -> AppResult<()> {
    let mut session = state.session.lock().map_err(|_| AppError::Io("Lock session".into()))?;
    *session = None;
    Ok(())
}

/// Devuelve el usuario de sesión actual (o error si no hay sesión).
/// Reemplaza: GET /api/auth/me
#[tauri::command]
pub fn get_current_user(state: tauri::State<AppState>) -> AppResult<SessionUser> {
    let session = state.session.lock().map_err(|_| AppError::Io("Lock session".into()))?;
    session.clone().ok_or(AppError::Unauthorized)
}

/// Lista todos los usuarios (sólo los campos no sensibles).
#[tauri::command]
pub fn get_usuarios(state: tauri::State<AppState>) -> AppResult<Vec<Usuario>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdUsuario, Username, NombreCompleto, Activo, FechaCreacion
         FROM usuarios ORDER BY NombreCompleto",
    )?;

    let items = stmt
        .query_map([], |r| {
            Ok(Usuario {
                id_usuario: r.get(0)?,
                username: r.get(1)?,
                nombre_completo: r.get(2)?,
                activo: r.get::<_, i64>(3)? != 0,
                fecha_creacion: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Obtiene un usuario por ID.
#[tauri::command]
pub fn get_usuario(state: tauri::State<AppState>, id: i64) -> AppResult<Usuario> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.query_row(
        "SELECT IdUsuario, Username, NombreCompleto, Activo, FechaCreacion
         FROM usuarios WHERE IdUsuario = ?1",
        params![id],
        |r| Ok(Usuario {
            id_usuario: r.get(0)?,
            username: r.get(1)?,
            nombre_completo: r.get(2)?,
            activo: r.get::<_, i64>(3)? != 0,
            fecha_creacion: r.get(4)?,
        }),
    ).map_err(|_| AppError::NotFound(format!("Usuario {} no encontrado", id)))
}

/// Crea un nuevo usuario con contraseña hasheada.
#[tauri::command]
pub fn create_usuario(
    state: tauri::State<AppState>,
    payload: CreateUsuarioRequest,
) -> AppResult<Usuario> {
    require_session(&state)?;
    let hash = bcrypt::hash(&payload.password, bcrypt::DEFAULT_COST)
        .map_err(|e| AppError::Io(e.to_string()))?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.execute(
        "INSERT INTO usuarios (Username, PasswordHash, NombreCompleto, Activo, FechaCreacion)
         VALUES (?1, ?2, ?3, 1, ?4)",
        params![payload.username, hash, payload.nombre_completo, hoy()],
    )?;
    let id = db.last_insert_rowid();
    db.query_row(
        "SELECT IdUsuario, Username, NombreCompleto, Activo, FechaCreacion
         FROM usuarios WHERE IdUsuario = ?1",
        params![id],
        |r| Ok(Usuario {
            id_usuario: r.get(0)?,
            username: r.get(1)?,
            nombre_completo: r.get(2)?,
            activo: r.get::<_, i64>(3)? != 0,
            fecha_creacion: r.get(4)?,
        }),
    ).map_err(|_| AppError::NotFound("Usuario recién creado no encontrado".into()))
}

/// Actualiza nombre y, opcionalmente, contraseña de un usuario.
#[tauri::command]
pub fn update_usuario(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateUsuarioRequest,
) -> AppResult<Usuario> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    if let Some(ref pwd) = payload.password {
        let hash = bcrypt::hash(pwd, bcrypt::DEFAULT_COST)
            .map_err(|e| AppError::Io(e.to_string()))?;
        db.execute(
            "UPDATE usuarios SET NombreCompleto = ?1, PasswordHash = ?2 WHERE IdUsuario = ?3",
            params![payload.nombre_completo, hash, id],
        )?;
    } else {
        db.execute(
            "UPDATE usuarios SET NombreCompleto = ?1 WHERE IdUsuario = ?2",
            params![payload.nombre_completo, id],
        )?;
    }
    db.query_row(
        "SELECT IdUsuario, Username, NombreCompleto, Activo, FechaCreacion
         FROM usuarios WHERE IdUsuario = ?1",
        params![id],
        |r| Ok(Usuario {
            id_usuario: r.get(0)?,
            username: r.get(1)?,
            nombre_completo: r.get(2)?,
            activo: r.get::<_, i64>(3)? != 0,
            fecha_creacion: r.get(4)?,
        }),
    ).map_err(|_| AppError::NotFound(format!("Usuario {} no encontrado", id)))
}

/// Activa o desactiva un usuario.
#[tauri::command]
pub fn toggle_usuario_activo(
    state: tauri::State<AppState>,
    id: i64,
    activo: bool,
) -> AppResult<Usuario> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    db.execute(
        "UPDATE usuarios SET Activo = ?1 WHERE IdUsuario = ?2",
        params![activo as i64, id],
    )?;
    db.query_row(
        "SELECT IdUsuario, Username, NombreCompleto, Activo, FechaCreacion
         FROM usuarios WHERE IdUsuario = ?1",
        params![id],
        |r| Ok(Usuario {
            id_usuario: r.get(0)?,
            username: r.get(1)?,
            nombre_completo: r.get(2)?,
            activo: r.get::<_, i64>(3)? != 0,
            fecha_creacion: r.get(4)?,
        }),
    ).map_err(|_| AppError::NotFound(format!("Usuario {} no encontrado", id)))
}

// ─── Utilidad compartida ─────────────────────────────────────────────────────

/// Verifica que exista una sesión activa. Todos los commands protegidos
/// deben llamar esto en lugar de propagar JWT.
pub fn require_session(state: &tauri::State<AppState>) -> AppResult<()> {
    let session = state.session.lock().map_err(|_| AppError::Io("Lock session".into()))?;
    if session.is_none() {
        return Err(AppError::Unauthorized);
    }
    Ok(())
}
