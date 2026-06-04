use crate::{
    commands::auth::require_session,
    crypto,
    error::{AppError, AppResult},
    models::cliente_tarjeta::ClienteTarjetaRow,
    AppState,
};
use base64::{engine::general_purpose, Engine as _};
use rusqlite::params;
use rust_xlsxwriter::{Format, Workbook};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TarjetaImport {
    numero: String,
    sello_id: i64,
    fecha_vencimiento: String,
    nro_socio: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClienteImport {
    nombre: String,
    email: Option<String>,
    telefono: Option<String>,
    tipo_documento: Option<String>,
    numero_documento: Option<String>,
    tarjeta: TarjetaImport,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    pub exitosos: usize,
    pub errores: usize,
    pub detalle_errores: Vec<String>,
}

/// Devuelve todas las filas del JOIN Clientes ⟕ Tarjetas ⟕ Sellos.
/// Un cliente sin tarjetas aparece como una fila con campos de tarjeta en NULL.
/// El PAN cifrado nunca se incluye en la respuesta.
#[tauri::command]
pub fn get_clientes_tarjetas(
    state: tauri::State<AppState>,
) -> AppResult<Vec<ClienteTarjetaRow>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT
           c.IdCliente,
           c.NombreRazonSocial,
           c.TipoDocumento,
           c.NumeroDocumento,
           c.Email,
           c.Telefono,
           c.Activo,
           t.IdTarjeta,
           t.Ultimos4Digitos,
           t.IdSello,
           s.Nombre  AS SelloNombre,
           t.FechaVencimiento,
           t.Activa  AS TarjetaActiva,
           (SELECT NumeroAdhesion
            FROM adhesiones_debito
            WHERE IdTarjeta = t.IdTarjeta
              AND Estado = 'Activa'
            LIMIT 1) AS NumeroAdhesion,
           (SELECT COUNT(*)
            FROM adhesiones_debito ad
            WHERE ad.IdCliente = c.IdCliente
              AND ad.Estado = 'Activa') AS CantAdhesiones
         FROM clientes c
         LEFT JOIN tarjetas t ON t.IdCliente = c.IdCliente
         LEFT JOIN sellos   s ON s.IdSello   = t.IdSello
         ORDER BY c.NombreRazonSocial, c.IdCliente, t.IdTarjeta",
    )?;

    let rows = stmt
        .query_map([], |r| {
            Ok(ClienteTarjetaRow {
                id_cliente: r.get(0)?,
                nombre_razon_social: r.get(1)?,
                tipo_documento: r.get(2)?,
                numero_documento: r.get(3)?,
                email: r.get(4)?,
                telefono: r.get(5)?,
                cliente_activo: r.get::<_, i64>(6)? != 0,
                id_tarjeta: r.get(7)?,
                ultimos4_digitos: r.get(8)?,
                id_sello: r.get(9)?,
                sello_nombre: r.get(10)?,
                fecha_vencimiento: r.get(11)?,
                tarjeta_activa: r
                    .get::<_, Option<i64>>(12)?
                    .map(|v| v != 0),
                numero_adhesion: r.get(13)?,
                cant_adhesiones: r.get(14)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(rows)
}

/// Importa un lote de clientes con sus tarjetas desde el frontend (parseado con SheetJS).
///
/// Cada fila es atómica: si falla el cliente O la tarjeta, se hace ROLLBACK de esa fila
/// completa mediante SAVEPOINT — sin DELETE compensatorio.
/// Las demás filas no se ven afectadas.
///
/// La tarjeta duplicada (mismo PAN → mismo PanHash) se detecta por el constraint UNIQUE
/// de la base de datos y se reporta con un mensaje de dominio claro.
#[tauri::command]
pub fn importar_clientes(
    clientes: Vec<ClienteImport>,
    state: tauri::State<AppState>,
) -> AppResult<ImportResult> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut exitosos = 0usize;
    let mut errores = 0usize;
    let mut detalle_errores: Vec<String> = Vec::new();

    for (idx, cliente) in clientes.iter().enumerate() {
        let fila = idx + 1;

        // ── Preparar y validar PAN (sin savepoint: fallo puro de validación) ──────
        let pan_raw = cliente.tarjeta.numero.trim().to_string();
        // Pad a 16 dígitos si Excel eliminó ceros iniciales
        let pan = if pan_raw.len() < 16 {
            format!("{:0>16}", pan_raw)
        } else {
            pan_raw
        };

        if pan.len() != 16 || !pan.chars().all(|c| c.is_ascii_digit()) {
            let u4 = if pan.len() >= 4 { &pan[pan.len() - 4..] } else { &pan };
            detalle_errores.push(format!(
                "Fila {}: número de tarjeta inválido (****{})",
                fila, u4
            ));
            errores += 1;
            continue;
        }

        let ultimos4 = crypto::ultimos4(&pan).to_string();
        let pan_hash = crypto::hash_pan(&pan);

        let enc = match crypto::encrypt_pan(&pan) {
            Ok(e) => e,
            Err(_) => {
                detalle_errores.push(format!(
                    "Fila {}: error al cifrar tarjeta (****{})",
                    fila, ultimos4
                ));
                errores += 1;
                continue;
            }
        };

        // ── Operaciones DB: atómicas por fila mediante SAVEPOINT ─────────────────
        let sp = format!("sp_import_{fila}");
        db.execute_batch(&format!("SAVEPOINT {sp}"))?;

        let mut row_error: Option<String> = None;
        let mut id_cliente: i64 = 0;

        // Insertar cliente
        if row_error.is_none() {
            let tipo_doc = cliente.tipo_documento.as_deref().unwrap_or("Otro");
            match db.execute(
                "INSERT INTO clientes (NombreRazonSocial, TipoDocumento, NumeroDocumento,
                                       Email, Telefono, Activo)
                 VALUES (?1, ?2, ?3, ?4, ?5, 1)",
                params![
                    cliente.nombre.trim(),
                    tipo_doc,
                    cliente.numero_documento.as_deref(),
                    cliente.email.as_deref().unwrap_or(""),
                    cliente.telefono.as_deref(),
                ],
            ) {
                Ok(_) => id_cliente = db.last_insert_rowid(),
                Err(e) => {
                    row_error = Some(format!(
                        "error al insertar cliente (****{}): {}",
                        ultimos4, e
                    ));
                }
            }
        }

        // Insertar tarjeta (incluye PanHash para deduplicación por constraint UNIQUE)
        let mut id_tarjeta: i64 = 0;
        if row_error.is_none() {
            match db.execute(
                "INSERT INTO tarjetas (IdCliente, Ultimos4Digitos, NumeroTarjetaEnc, PanHash,
                                       IdSello, FechaVencimiento, Activa)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                params![
                    id_cliente,
                    ultimos4,
                    enc,
                    pan_hash,
                    cliente.tarjeta.sello_id,
                    cliente.tarjeta.fecha_vencimiento.trim(),
                ],
            ) {
                Ok(_) => id_tarjeta = db.last_insert_rowid(),
                Err(e) => {
                    row_error = Some(if crate::db::utils::es_violacion_unicidad(&e) {
                        format!(
                            "tarjeta ****{} ya está registrada en el sistema",
                            ultimos4
                        )
                    } else {
                        format!("error al insertar tarjeta (****{}): {}", ultimos4, e)
                    });
                }
            }
        }

        // Insertar adhesión de débito si viene nro_socio en la fila
        if row_error.is_none() {
            if let Some(nro) = cliente.tarjeta.nro_socio.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
                if let Err(e) = db.execute(
                    "INSERT INTO adhesiones_debito
                       (IdCliente, NumeroAdhesion, IdTarjeta, IdSello, Estado, FechaAlta)
                     VALUES (?1, ?2, ?3, ?4, 'Activa', date('now'))",
                    params![
                        id_cliente,
                        nro,
                        id_tarjeta,
                        cliente.tarjeta.sello_id,
                    ],
                ) {
                    row_error = Some(format!(
                        "error al insertar adhesión nro_socio='{}' (****{}): {}",
                        nro, ultimos4, e
                    ));
                }
            }
        }

        // Confirmar o revertir según resultado de la fila
        match row_error {
            None => {
                db.execute_batch(&format!("RELEASE SAVEPOINT {sp}"))?;
                exitosos += 1;
            }
            Some(msg) => {
                // ROLLBACK atómico: revierte cliente + tarjeta sin DELETE compensatorio
                db.execute_batch(&format!("ROLLBACK TO SAVEPOINT {sp}"))?;
                db.execute_batch(&format!("RELEASE SAVEPOINT {sp}"))?;
                detalle_errores.push(format!("Fila {fila}: {msg}"));
                errores += 1;
            }
        }
    }

    Ok(ImportResult {
        exitosos,
        errores,
        detalle_errores,
    })
}

/// Genera un template Excel para la importación de clientes.
/// Incluye headers y una fila de ejemplo.
#[tauri::command]
pub fn generar_template_importacion_clientes(
    state: tauri::State<AppState>,
    sello_id: i64,
) -> AppResult<String> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Verificar que el sello existe
    db.query_row(
        "SELECT 1 FROM sellos WHERE IdSello = ?1",
        params![sello_id],
        |_| Ok(()),
    )
    .map_err(|_| AppError::NotFound(format!("Sello {} no encontrado", sello_id)))?;

    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name("Importacion_Clientes")
        .map_err(|e| AppError::Io(e.to_string()))?;

    let header_fmt = Format::new().set_bold();
    let headers = ["S_Nom_Clie", "S_Email", "N_Tel", "tarjeta", "venctarjeta", "nro_socio"];
    for (col, h) in headers.iter().enumerate() {
        sheet
            .write_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| AppError::Io(e.to_string()))?;
    }

    // Fila de ejemplo
    let ejemplo = [
        "Juan Pérez",
        "juan@example.com",
        "099123456",
        "4111111111111111",
        "12/25",
        "12345",
    ];
    for (col, val) in ejemplo.iter().enumerate() {
        sheet.write(1, col as u16, *val)
            .map_err(|e| AppError::Io(e.to_string()))?;
    }

    let xlsx_bytes = workbook
        .save_to_buffer()
        .map_err(|e| AppError::Io(e.to_string()))?;

    Ok(general_purpose::STANDARD.encode(&xlsx_bytes))
}
