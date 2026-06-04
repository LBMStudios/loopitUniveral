use crate::{
    commands::auth::require_session,
    db::utils::hoy,
    error::{AppError, AppResult},
    models::resumen_debito::ResumeDebitoSello,
    AppState,
};
use base64::{engine::general_purpose, Engine as _};
use rusqlite::params;
use rust_xlsxwriter::{Format, Workbook};

struct FilaOdoo {
    cliente: String,
    numero_documento: Option<String>,
    producto: String,
    importe: f64,
}

/// Helper: genera el buffer xlsx del formato Odoo.
/// Columnas: Cliente | Nro. Documento | Producto | Importe
fn build_odoo_excel(rows: &[FilaOdoo]) -> AppResult<Vec<u8>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    sheet
        .set_name("Facturacion")
        .map_err(|e| AppError::Io(e.to_string()))?;

    let header_fmt = Format::new().set_bold();
    for (col, h) in ["Cliente", "Nro. Documento", "Producto", "Importe"]
        .iter()
        .enumerate()
    {
        sheet
            .write_with_format(0, col as u16, *h, &header_fmt)
            .map_err(|e| AppError::Io(e.to_string()))?;
    }
    for (row_idx, f) in rows.iter().enumerate() {
        let row = (row_idx + 1) as u32;
        sheet.write(row, 0, &f.cliente).map_err(|e| AppError::Io(e.to_string()))?;
        sheet
            .write(row, 1, f.numero_documento.as_deref().unwrap_or(""))
            .map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 2, &f.producto).map_err(|e| AppError::Io(e.to_string()))?;
        sheet.write(row, 3, f.importe).map_err(|e| AppError::Io(e.to_string()))?;
    }

    workbook
        .save_to_buffer()
        .map_err(|e| AppError::Io(e.to_string()))
}

/// Devuelve el resumen de débitos agrupados por sello para el período indicado.
///
/// `periodo` debe estar en formato YYYY-MM (ej: "2025-04").
///
/// Solo considera débitos en estado Pendiente, Enviado o Debitado.
/// Se retornan TODOS los sellos (incluso los que no tienen débitos ese mes),
/// con TotalImporte = 0 en ese caso.
#[tauri::command]
pub fn get_resumen_debitos_por_sello(
    state: tauri::State<AppState>,
    periodo: String,
) -> AppResult<Vec<ResumeDebitoSello>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT
             s.IdSello,
             s.Nombre,
             COALESCE(SUM(d.Monto), 0.0) AS TotalImporte,
             s.DiaCorte,
             s.DiaEnvioTxt
         FROM sellos s
         LEFT JOIN tarjetas    t ON t.IdSello   = s.IdSello
         LEFT JOIN contratos   c ON c.IdTarjeta = t.IdTarjeta
         LEFT JOIN debitos     d ON d.IdContrato = c.IdContrato
                                AND d.AnioMes    = ?1
                                AND d.Estado IN ('Pendiente','Enviado','Debitado')
         GROUP BY s.IdSello, s.Nombre, s.DiaCorte, s.DiaEnvioTxt
         ORDER BY s.Nombre",
    )?;

    let items = stmt
        .query_map(params![periodo], |r| {
            Ok(ResumeDebitoSello {
                id_sello: r.get(0)?,
                sello_nombre: r.get(1)?,
                total_importe: r.get(2)?,
                dia_corte: r.get(3)?,
                dia_envio: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Genera un Excel de facturación para Odoo, persiste el batch en archivos_envio
/// y retorna el contenido como base64.
///
/// # Criterio de inclusión
/// - AnioMes = período solicitado (formato YYYY-MM)
/// - IdArchivoEnvio IS NULL (no incluidos en ningún batch previo)
/// - Estado != 'Anulado'
///
/// # Agrupación
/// Una fila por (cliente × producto), con importe proporcional por línea de contrato.
///
/// # Persistencia
/// Crea un registro en archivos_envio (Tipo='ODOO', IdSello=NULL, Estado='GENERADO')
/// y asigna IdArchivoEnvio a cada débito incluido, en la misma transacción.
#[tauri::command]
pub fn generar_excel_odoo(
    state: tauri::State<AppState>,
    periodo: String,
) -> AppResult<String> {
    require_session(&state)?;
    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // 1. Obtener débitos a incluir (sin batch asignado)
    let ids_debitos: Vec<(i64, f64)> = {
        let mut stmt = db.prepare(
            "SELECT IdDebito, Monto
             FROM debitos
             WHERE AnioMes = ?1
               AND IdArchivoEnvio IS NULL
               AND Estado != 'Anulado'",
        )?;
        let result = stmt.query_map(params![periodo], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        result
    };

    if ids_debitos.is_empty() {
        return Err(AppError::BusinessRule(format!(
            "No hay débitos sin asignar para el período {}",
            periodo
        )));
    }

    let monto_total: f64 =
        (ids_debitos.iter().map(|(_, m)| m).sum::<f64>() * 100.0).round() / 100.0;
    let cantidad = ids_debitos.len();

    // 2. Obtener filas agrupadas para el Excel (proyección del mismo conjunto de débitos)
    let debito_ids_str: String = ids_debitos
        .iter()
        .map(|(id, _)| id.to_string())
        .collect::<Vec<_>>()
        .join(",");

    let rows: Vec<FilaOdoo> = {
        let sql = format!(
            "WITH total_lineas AS (
                 SELECT IdContrato, SUM(Importe) AS TotalLineas
                 FROM contrato_lineas GROUP BY IdContrato
             )
             SELECT
                 cli.NombreRazonSocial,
                 cli.NumeroDocumento,
                 p.NombreProducto,
                 ROUND(SUM(d.Monto * lin.Importe / NULLIF(tl.TotalLineas, 0)), 2)
             FROM debitos d
             JOIN contratos       c   ON c.IdContrato  = d.IdContrato
             JOIN clientes        cli ON cli.IdCliente = c.IdCliente
             JOIN contrato_lineas lin ON lin.IdContrato = d.IdContrato
             JOIN productos       p   ON p.IdProducto  = lin.IdProducto
             JOIN total_lineas    tl  ON tl.IdContrato = d.IdContrato
             WHERE d.IdDebito IN ({})
             GROUP BY cli.IdCliente, p.IdProducto
             ORDER BY cli.NombreRazonSocial, p.NombreProducto",
            debito_ids_str
        );
        let mut stmt = db.prepare(&sql)?;
        let result = stmt.query_map([], |r| {
            Ok(FilaOdoo {
                cliente: r.get(0)?,
                numero_documento: r.get(1)?,
                producto: r.get(2)?,
                importe: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        result
    };

    // 3. Generar Excel en memoria
    let xlsx_bytes = build_odoo_excel(&rows)?;

    // 4. Crear batch y vincular débitos (transaccional)
    // Invariante: ODOO batch nunca tiene IdSello.
    let nombre_archivo = format!("facturacion_odoo_{}_{}.xlsx", periodo, hoy());
    let tx = db.transaction()?;
    tx.execute(
        "INSERT INTO archivos_envio
             (IdSello, AnioMes, FechaGeneracion, NombreArchivo,
              CantidadDebitos, MontoTotal, Tipo, Estado)
         VALUES (NULL, ?1, ?2, ?3, ?4, ?5, 'ODOO', 'GENERADO')",
        params![periodo, hoy(), nombre_archivo, cantidad as i64, monto_total],
    )?;
    let id_batch = tx.last_insert_rowid();
    for (id_debito, _) in &ids_debitos {
        tx.execute(
            "UPDATE debitos SET IdArchivoEnvio = ?1
             WHERE IdDebito = ?2 AND IdArchivoEnvio IS NULL",
            params![id_batch, id_debito],
        )?;
    }
    tx.commit()?;

    Ok(general_purpose::STANDARD.encode(&xlsx_bytes))
}

/// Re-exporta el Excel de facturación Odoo a partir de un batch existente.
///
/// Regenera el mismo formato a partir de los débitos vinculados via IdArchivoEnvio.
#[tauri::command]
pub fn exportar_excel_odoo(
    state: tauri::State<AppState>,
    id_archivo: i64,
) -> AppResult<String> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let _: String = db
        .query_row(
            "SELECT NombreArchivo FROM archivos_envio
             WHERE IdArchivoEnvio = ?1 AND Tipo = 'ODOO'",
            params![id_archivo],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Batch Odoo {} no encontrado", id_archivo)))?;

    let rows: Vec<FilaOdoo> = {
        let mut stmt = db.prepare(
            "WITH total_lineas AS (
                 SELECT IdContrato, SUM(Importe) AS TotalLineas
                 FROM contrato_lineas GROUP BY IdContrato
             )
             SELECT
                 cli.NombreRazonSocial,
                 cli.NumeroDocumento,
                 p.NombreProducto,
                 ROUND(SUM(d.Monto * lin.Importe / NULLIF(tl.TotalLineas, 0)), 2)
             FROM debitos d
             JOIN contratos       c   ON c.IdContrato  = d.IdContrato
             JOIN clientes        cli ON cli.IdCliente = c.IdCliente
             JOIN contrato_lineas lin ON lin.IdContrato = d.IdContrato
             JOIN productos       p   ON p.IdProducto  = lin.IdProducto
             JOIN total_lineas    tl  ON tl.IdContrato = d.IdContrato
             WHERE d.IdArchivoEnvio = ?1
             GROUP BY cli.IdCliente, p.IdProducto
             ORDER BY cli.NombreRazonSocial, p.NombreProducto",
        )?;
        let result = stmt.query_map(params![id_archivo], |r| {
            Ok(FilaOdoo {
                cliente: r.get(0)?,
                numero_documento: r.get(1)?,
                producto: r.get(2)?,
                importe: r.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
        result
    };

    if rows.is_empty() {
        return Err(AppError::BusinessRule(
            "El batch no tiene débitos para exportar".into(),
        ));
    }

    Ok(general_purpose::STANDARD.encode(&build_odoo_excel(&rows)?))
}
