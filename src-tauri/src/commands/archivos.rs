/// commands/archivos.rs
///
/// Historial de archivos/batches generados (procesadoras y Odoo).
/// Los registros se crean exclusivamente desde los procesos de generación;
/// no existe creación manual.
use crate::{
    commands::auth::require_session,
    db::utils::hoy,
    error::{AppError, AppResult},
    models::archivo::{ArchivoEnvio, GenerarEnvioRequest, GenerarEnvioResponse},
    AppState,
};
use base64::{engine::general_purpose, Engine as _};
use rusqlite::params;
use rust_xlsxwriter::{Format, Workbook};

fn row_to_archivo(r: &rusqlite::Row<'_>) -> rusqlite::Result<ArchivoEnvio> {
    Ok(ArchivoEnvio {
        id_archivo_envio: r.get(0)?,
        id_sello: r.get(1)?,
        anio_mes: r.get(2)?,
        fecha_generacion: r.get(3)?,
        nombre_archivo: r.get(4)?,
        cantidad_debitos: r.get(5)?,
        monto_total: r.get(6)?,
        sello_nombre: r.get(7)?,
        tipo: r.get(8)?,
        estado: r.get(9)?,
        fecha_envio: r.get(10)?,
    })
}

/// Retorna todos los batches generados (PROCESADORA y ODOO), ordenados del más reciente al más antiguo.
#[tauri::command]
pub fn get_archivos_envio(state: tauri::State<AppState>) -> AppResult<Vec<ArchivoEnvio>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT a.IdArchivoEnvio, a.IdSello, a.AnioMes, a.FechaGeneracion,
                a.NombreArchivo, a.CantidadDebitos, a.MontoTotal,
                s.Nombre AS SelloNombre,
                a.Tipo, a.Estado, a.FechaEnvio
         FROM archivos_envio a
         LEFT JOIN sellos s ON s.IdSello = a.IdSello
         ORDER BY a.IdArchivoEnvio DESC",
    )?;

    let items = stmt
        .query_map([], row_to_archivo)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Genera un archivo de envío para una procesadora (sello + período).
///
/// Transacción completa:
///   1. Valida que el sello exista.
///   2. Busca débitos Pendientes sin batch asignado para ese sello + período.
///   3. Crea registro en archivos_envio (Tipo='PROCESADORA').
///   4. Marca los débitos como 'Enviado' y asigna IdArchivoEnvio.
#[tauri::command]
pub fn generar_archivo_envio(
    state: tauri::State<AppState>,
    payload: GenerarEnvioRequest,
) -> AppResult<GenerarEnvioResponse> {
    require_session(&state)?;

    let anio_mes = format!("{:04}-{:02}", payload.anio, payload.mes);

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let sello_nombre: String = db
        .query_row(
            "SELECT Nombre FROM sellos WHERE IdSello = ?1",
            params![payload.id_sello],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Sello {} no encontrado", payload.id_sello)))?;

    let pendientes: Vec<(i64, f64)> = {
        let mut stmt = db.prepare(
            "SELECT d.IdDebito, d.Monto
             FROM debitos d
             JOIN contratos c ON c.IdContrato = d.IdContrato
             JOIN tarjetas  t ON t.IdTarjeta  = c.IdTarjeta
             WHERE d.Estado = 'Pendiente'
               AND d.IdArchivoEnvio IS NULL
               AND d.AnioMes = ?1
               AND t.IdSello = ?2
             ORDER BY d.IdDebito",
        )?;
        let result = stmt.query_map(params![anio_mes, payload.id_sello], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;
        result
    };

    if pendientes.is_empty() {
        return Err(AppError::BusinessRule(format!(
            "No hay débitos pendientes para {} en {}",
            sello_nombre, anio_mes
        )));
    }

    let cantidad_debitos = pendientes.len();
    let monto_total =
        (pendientes.iter().map(|(_, m)| m).sum::<f64>() * 100.0).round() / 100.0;
    let nombre_archivo = format!("envio_{}_{}_{}.xlsx", sello_nombre, anio_mes, hoy());

    let tx = db.transaction()?;

    tx.execute(
        "INSERT INTO archivos_envio
           (IdSello, AnioMes, FechaGeneracion, NombreArchivo, CantidadDebitos, MontoTotal, Tipo, Estado)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'PROCESADORA', 'GENERADO')",
        params![
            payload.id_sello,
            anio_mes,
            hoy(),
            nombre_archivo,
            cantidad_debitos as i64,
            monto_total,
        ],
    )?;
    let id_archivo_envio = tx.last_insert_rowid();

    for (id_debito, _) in &pendientes {
        tx.execute(
            "UPDATE debitos SET Estado = 'Enviado', IdArchivoEnvio = ?1
             WHERE IdDebito = ?2 AND Estado = 'Pendiente'",
            params![id_archivo_envio, id_debito],
        )?;
    }

    tx.commit()?;

    Ok(GenerarEnvioResponse {
        id_archivo_envio,
        cantidad_debitos,
        monto_total,
        nombre_archivo,
    })
}

/// Marca un batch como enviado (Estado = 'ENVIADO').
/// Solo aplica si el batch está en estado 'GENERADO'.
#[tauri::command]
pub fn marcar_enviado(
    state: tauri::State<AppState>,
    id_archivo: i64,
) -> AppResult<()> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let updated = db.execute(
        "UPDATE archivos_envio
         SET Estado = 'ENVIADO', FechaEnvio = ?1
         WHERE IdArchivoEnvio = ?2 AND Estado = 'GENERADO'",
        params![hoy(), id_archivo],
    )?;

    if updated == 0 {
        return Err(AppError::BusinessRule(
            "El archivo ya fue marcado como enviado o no existe".into(),
        ));
    }

    Ok(())
}

/// Exporta el Excel de un batch de PROCESADORA (débitos con IdArchivoEnvio = id_archivo).
///
/// Columnas: IdDebito | Cliente | Documento | Tarjeta | Periodo | Monto | Moneda | Contrato | Cuota | Nro. Adhesión
#[tauri::command]
pub fn exportar_excel(
    state: tauri::State<AppState>,
    id_archivo: i64,
) -> AppResult<String> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let nombre_archivo: String = db
        .query_row(
            "SELECT NombreArchivo FROM archivos_envio WHERE IdArchivoEnvio = ?1",
            params![id_archivo],
            |r| r.get(0),
        )
        .map_err(|_| {
            AppError::NotFound(format!("Archivo de envío {} no encontrado", id_archivo))
        })?;

    struct DebitoReporte {
        id_debito: i64,
        cliente_nombre: String,
        tipo_documento: String,
        numero_documento: String,
        ultimos4: String,
        anio_mes: String,
        monto: f64,
        moneda: String,
        id_contrato: i64,
        numero_cuota: i64,
        cuotas_totales: i64,
        numero_adhesion: Option<String>,
    }

    let mut stmt = db.prepare(
        "SELECT d.IdDebito,
                cl.NombreRazonSocial,
                cl.TipoDocumento,
                cl.NumeroDocumento,
                t.Ultimos4Digitos,
                d.AnioMes,
                d.Monto,
                d.Moneda,
                d.IdContrato,
                d.NumeroCuota,
                d.CuotasTotales,
                (SELECT ad.NumeroAdhesion
                 FROM adhesiones_debito ad
                 WHERE ad.IdCliente = cl.IdCliente
                   AND ad.IdSello   = t.IdSello
                   AND ad.Estado    = 'Activa'
                 ORDER BY ad.IdAdhesion ASC
                 LIMIT 1) AS NumeroAdhesion
         FROM debitos d
         JOIN contratos c  ON c.IdContrato = d.IdContrato
         JOIN clientes  cl ON cl.IdCliente  = c.IdCliente
         JOIN tarjetas  t  ON t.IdTarjeta   = c.IdTarjeta
         WHERE d.IdArchivoEnvio = ?1
         ORDER BY d.IdDebito",
    )?;

    let rows = stmt
        .query_map(params![id_archivo], |r| {
            Ok(DebitoReporte {
                id_debito: r.get(0)?,
                cliente_nombre: r.get(1)?,
                tipo_documento: r.get(2)?,
                numero_documento: r.get(3)?,
                ultimos4: r.get(4)?,
                anio_mes: r.get(5)?,
                monto: r.get(6)?,
                moneda: r.get(7)?,
                id_contrato: r.get(8)?,
                numero_cuota: r.get(9)?,
                cuotas_totales: r.get(10)?,
                numero_adhesion: r.get(11)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    if rows.is_empty() {
        return Err(AppError::BusinessRule(
            "El archivo no tiene débitos para exportar".into(),
        ));
    }

    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet.set_name(&nombre_archivo[..nombre_archivo.len().min(31)])
        .map_err(|e| AppError::Io(e.to_string()))?;

    let header_fmt = Format::new().set_bold();
    let headers = [
        "ID Débito", "Cliente", "Documento", "Tarjeta",
        "Periodo", "Monto", "Moneda", "Contrato", "Cuota", "Nro. Adhesión",
    ];
    for (col, h) in headers.iter().enumerate() {
        sheet
            .write_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| AppError::Io(e.to_string()))?;
    }

    for (row_idx, d) in rows.iter().enumerate() {
        let row = (row_idx + 1) as u32;
        let documento = format!("{} {}", d.tipo_documento, d.numero_documento);
        let cuota = format!("{}/{}", d.numero_cuota, d.cuotas_totales);

        sheet.write(row, 0, d.id_debito).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 1, &d.cliente_nombre).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 2, &documento).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 3, &d.ultimos4).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 4, &d.anio_mes).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 5, d.monto).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 6, &d.moneda).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 7, d.id_contrato).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 8, &cuota).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 9, d.numero_adhesion.as_deref().unwrap_or(""))
            .map_err(|e| AppError::Io(e.to_string()))?;
    }

    let xlsx_bytes = workbook
        .save_to_buffer()
        .map_err(|e| AppError::Io(e.to_string()))?;

    Ok(general_purpose::STANDARD.encode(&xlsx_bytes))
}
