/// commands/contratos.rs
///
/// Lógica de negocio completa:
///   - Crear contrato + generar N débitos en una transacción
///   - Actualizar contrato + propagar montos a débitos pendientes
///   - Desactivar contrato + anular débitos pendientes en cascada
///   - Crear/actualizar "completo" (cliente + tarjeta + contrato en una transacción)
use crate::{
    commands::auth::require_session,
    db::utils::{add_months, hoy, parse_date, round2, to_anio_mes},
    error::{AppError, AppResult},
    models::contrato::{
        Contrato, ContratoLinea, CreateContrato, CreateContratoCompleto, CreateContratoResult,
        LineaInput, SetActivoResult, UpdateContrato, UpdateContratoCompleto, UpdateContratoResult,
    },
    models::debito::Debito,
    AppState,
};
use rusqlite::{params, Connection, Transaction};

// ─── Helpers de mapeo ────────────────────────────────────────────────────────

fn row_to_contrato(r: &rusqlite::Row<'_>) -> rusqlite::Result<Contrato> {
    Ok(Contrato {
        id_contrato: r.get(0)?,
        id_cliente: r.get(1)?,
        id_tarjeta: r.get(2)?,
        monto: r.get(3)?,
        moneda: r.get(4)?,
        vigencia_desde: r.get(5)?,
        vigencia_hasta: r.get(6)?,
        cantidad_cuotas: r.get(7)?,
        activo: r.get::<_, i64>(8)? != 0,
        nro_socio: r.get(9)?,
        comentario: r.get(10)?,
        multi_voucher: r.get::<_, i64>(11)? != 0,
        vendedora: r.get(12)?,
    })
}

fn row_to_linea(r: &rusqlite::Row<'_>) -> rusqlite::Result<ContratoLinea> {
    Ok(ContratoLinea {
        id_contrato_linea: r.get(0)?,
        id_contrato: r.get(1)?,
        id_producto: r.get(2)?,
        voucher: r.get(3)?,
        importe: r.get(4)?,
        fecha_creacion: r.get(5)?,
    })
}

fn row_to_debito(r: &rusqlite::Row<'_>) -> rusqlite::Result<Debito> {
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
        cliente_nombre: None,
        ultimos4_digitos: None,
        sello_nombre: None,
    })
}

// ─── Validación de líneas ────────────────────────────────────────────────────

fn validar_lineas(lineas: &[LineaInput]) -> AppResult<()> {
    if lineas.is_empty() {
        return Err(AppError::InvalidInput(
            "El contrato debe tener al menos una línea".into(),
        ));
    }
    let mut seen = std::collections::HashSet::new();
    for linea in lineas {
        if linea.voucher.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "Voucher es obligatorio en cada línea".into(),
            ));
        }
        if linea.importe <= 0.0 {
            return Err(AppError::InvalidInput(
                "El importe de cada línea debe ser mayor a 0".into(),
            ));
        }
        let key = format!("{}::{}", linea.voucher, linea.id_producto);
        if !seen.insert(key) {
            return Err(AppError::InvalidInput(format!(
                "Línea duplicada: voucher '{}' con el mismo producto",
                linea.voucher
            )));
        }
    }
    Ok(())
}

// ─── Operaciones con Transaction ─────────────────────────────────────────────

/// Inserta las líneas de contrato usando la transacción activa.
fn insertar_lineas(tx: &Transaction, id_contrato: i64, lineas: &[LineaInput]) -> AppResult<()> {
    let fecha = hoy();
    for linea in lineas {
        tx.execute(
            "INSERT INTO contrato_lineas (IdContrato, IdProducto, Voucher, Importe, FechaCreacion)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id_contrato, linea.id_producto, linea.voucher, linea.importe, fecha],
        )?;
    }
    Ok(())
}

/// Crea el contrato + líneas + débitos en una sola transacción.
/// Lógica de negocio crítica — réplica exacta del backend Node.js.
fn crear_contrato_con_debitos_tx(
    tx: &Transaction,
    id_cliente: i64,
    id_tarjeta: i64,
    lineas: &[LineaInput],
    moneda: &str,
    vigencia_desde: &str,
    cantidad_cuotas: i64,
    activo: bool,
    nro_socio: Option<&str>,
    comentario: Option<&str>,
    multi_voucher: bool,
    vendedora: Option<&str>,
) -> AppResult<CreateContratoResult> {
    // ── 1. Calcular montos ────────────────────────────────────────────────
    let monto_total = round2(lineas.iter().map(|l| l.importe).sum::<f64>());

    // Cuota base (floor a 2 decimales) + cuota final ajustada
    let monto_por_cuota = (monto_total / cantidad_cuotas as f64 * 100.0).floor() / 100.0;
    let monto_ultima_cuota =
        round2(monto_total - monto_por_cuota * (cantidad_cuotas - 1) as f64);

    if monto_ultima_cuota <= 0.0 {
        return Err(AppError::BusinessRule(
            "El monto es muy bajo para la cantidad de cuotas seleccionada".into(),
        ));
    }

    // ── 2. Calcular VigenciaHasta ─────────────────────────────────────────
    let vigencia_date = parse_date(vigencia_desde)
        .map_err(|e| AppError::InvalidInput(e))?;
    let vigencia_hasta = add_months(vigencia_date, cantidad_cuotas as u32)
        .format("%Y-%m-%d")
        .to_string();

    // ── 3. INSERT contrato (Monto=0 inicial; se actualiza en paso 5) ──────
    tx.execute(
        "INSERT INTO contratos
           (IdCliente, IdTarjeta, Monto, Moneda, VigenciaDesde, VigenciaHasta,
            CantidadCuotas, Activo, NroSocio, Comentario, MultiVoucher, Vendedora)
         VALUES (?1, ?2, 0, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            id_cliente,
            id_tarjeta,
            moneda,
            vigencia_desde,
            vigencia_hasta,
            cantidad_cuotas,
            activo as i64,
            nro_socio,
            comentario,
            multi_voucher as i64,
            vendedora,
        ],
    )?;
    let id_contrato = tx.last_insert_rowid();

    // ── 4. INSERT líneas ──────────────────────────────────────────────────
    insertar_lineas(tx, id_contrato, lineas)?;

    // ── 5. UPDATE Monto calculado ─────────────────────────────────────────
    tx.execute(
        "UPDATE contratos SET Monto = ?1 WHERE IdContrato = ?2",
        params![monto_total, id_contrato],
    )?;

    // ── 6. Generar N débitos (uno por cuota) ──────────────────────────────
    let fecha_creacion = hoy();
    for i in 1..=cantidad_cuotas {
        let monto = if i == cantidad_cuotas {
            monto_ultima_cuota
        } else {
            monto_por_cuota
        };
        // AnioMes: VigenciaDesde + (i-1) meses → "YYYY-MM"
        let anio_mes = to_anio_mes(add_months(vigencia_date, (i - 1) as u32));

        tx.execute(
            "INSERT INTO debitos
               (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales,
                Estado, FechaCreacion)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'Pendiente', ?7)",
            params![
                id_contrato,
                monto,
                moneda,
                anio_mes,
                i,
                cantidad_cuotas,
                fecha_creacion,
            ],
        )?;
    }

    Ok(CreateContratoResult {
        id: id_contrato,
        debitos_generados: cantidad_cuotas,
    })
}

/// Actualiza cliente dentro de una transacción.
fn actualizar_cliente_tx(
    tx: &Transaction,
    id_cliente: i64,
    nombre: &str,
    tipo_doc: &str,
    num_doc: &str,
    email: &str,
    telefono: Option<&str>,
) -> AppResult<()> {
    tx.execute(
        "UPDATE clientes SET NombreRazonSocial = ?1, TipoDocumento = ?2,
                NumeroDocumento = ?3, Email = ?4, Telefono = ?5
         WHERE IdCliente = ?6",
        params![nombre, tipo_doc, num_doc, email, telefono, id_cliente],
    )?;
    Ok(())
}

/// Busca cliente por tipo y número de documento.
fn find_cliente_por_documento(
    tx: &Transaction,
    tipo: &str,
    numero: &str,
) -> AppResult<Option<i64>> {
    match tx.query_row(
        "SELECT IdCliente FROM clientes WHERE TipoDocumento = ?1 AND NumeroDocumento = ?2",
        params![tipo, numero],
        |r| r.get::<_, i64>(0),
    ) {
        Ok(id) => Ok(Some(id)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(AppError::Database(e)),
    }
}

/// Crea cliente dentro de una transacción, retorna el nuevo id.
fn crear_cliente_tx(
    tx: &Transaction,
    nombre: &str,
    tipo_doc: &str,
    num_doc: &str,
    email: &str,
    telefono: Option<&str>,
) -> AppResult<i64> {
    tx.execute(
        "INSERT INTO clientes (NombreRazonSocial, TipoDocumento, NumeroDocumento,
                               Email, Telefono, Activo)
         VALUES (?1, ?2, ?3, ?4, ?5, 1)",
        params![nombre, tipo_doc, num_doc, email, telefono],
    )?;
    Ok(tx.last_insert_rowid())
}

/// Crea tarjeta dentro de una transacción, retorna el nuevo id.
fn crear_tarjeta_tx(
    tx: &Transaction,
    id_cliente: i64,
    ultimos4: &str,
    id_sello: i64,
    fecha_vencimiento: &str,
) -> AppResult<i64> {
    tx.execute(
        "INSERT INTO tarjetas (IdCliente, Ultimos4Digitos, IdSello, FechaVencimiento, Activa)
         VALUES (?1, ?2, ?3, ?4, 1)",
        params![id_cliente, ultimos4, id_sello, fecha_vencimiento],
    )?;
    Ok(tx.last_insert_rowid())
}

/// Recupera un contrato por ID usando una Connection (post-transacción).
fn get_contrato_by_id(conn: &Connection, id: i64) -> AppResult<Contrato> {
    conn.query_row(
        "SELECT IdContrato, IdCliente, IdTarjeta, Monto, Moneda,
                VigenciaDesde, VigenciaHasta, CantidadCuotas, Activo,
                NroSocio, Comentario, MultiVoucher, Vendedora
         FROM contratos WHERE IdContrato = ?1",
        params![id],
        row_to_contrato,
    )
    .map_err(|_| AppError::NotFound(format!("Contrato {} no encontrado", id)))
}

// ─── Commands públicos ────────────────────────────────────────────────────────

/// Reemplaza: GET /api/contratos
#[tauri::command]
pub fn get_contratos(state: tauri::State<AppState>) -> AppResult<Vec<Contrato>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdContrato, IdCliente, IdTarjeta, Monto, Moneda,
                VigenciaDesde, VigenciaHasta, CantidadCuotas, Activo,
                NroSocio, Comentario, MultiVoucher, Vendedora
         FROM contratos ORDER BY IdContrato DESC",
    )?;

    let items = stmt
        .query_map([], row_to_contrato)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: GET /api/contratos/:id
#[tauri::command]
pub fn get_contrato(state: tauri::State<AppState>, id: i64) -> AppResult<Contrato> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    get_contrato_by_id(&db, id)
}

/// Reemplaza: GET /api/contratos/:id/lineas
#[tauri::command]
pub fn get_contrato_lineas(
    state: tauri::State<AppState>,
    id: i64,
) -> AppResult<Vec<ContratoLinea>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdContratoLinea, IdContrato, IdProducto, Voucher, Importe, FechaCreacion
         FROM contrato_lineas WHERE IdContrato = ?1 ORDER BY IdContratoLinea",
    )?;

    let items = stmt
        .query_map(params![id], row_to_linea)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: GET /api/contratos/:id/debitos
#[tauri::command]
pub fn get_contrato_debitos(
    state: tauri::State<AppState>,
    id: i64,
) -> AppResult<Vec<Debito>> {
    require_session(&state)?;
    let db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    let mut stmt = db.prepare(
        "SELECT IdDebito, IdContrato, Monto, Moneda, AnioMes,
                NumeroCuota, CuotasTotales, Estado, IdArchivoEnvio,
                FechaCreacion, FechaAnulacion
         FROM debitos WHERE IdContrato = ?1 ORDER BY NumeroCuota",
    )?;

    let items = stmt
        .query_map(params![id], row_to_debito)?
        .collect::<Result<Vec<_>, _>>()?;

    Ok(items)
}

/// Reemplaza: POST /api/contratos
/// Crea el contrato + genera débitos automáticamente.
#[tauri::command]
pub fn create_contrato(
    state: tauri::State<AppState>,
    payload: CreateContrato,
) -> AppResult<CreateContratoResult> {
    require_session(&state)?;
    validar_lineas(&payload.lineas)?;

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let tx = db.transaction()?;

    let result = crear_contrato_con_debitos_tx(
        &tx,
        payload.id_cliente,
        payload.id_tarjeta,
        &payload.lineas,
        &payload.moneda,
        &payload.vigencia_desde,
        payload.cantidad_cuotas,
        payload.activo.unwrap_or(true),
        payload.nro_socio.as_deref(),
        payload.comentario.as_deref(),
        payload.multi_voucher.unwrap_or(false),
        payload.vendedora.as_deref(),
    )?;

    tx.commit()?;
    Ok(result)
}

/// Reemplaza: PUT /api/contratos/:id
/// Actualiza contrato + propaga cambios de monto a débitos pendientes.
#[tauri::command]
pub fn update_contrato(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateContrato,
) -> AppResult<UpdateContratoResult> {
    require_session(&state)?;
    validar_lineas(&payload.lineas)?;

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Necesitamos CantidadCuotas del contrato actual para recalcular débitos
    let cantidad_cuotas: i64 = db
        .query_row(
            "SELECT CantidadCuotas FROM contratos WHERE IdContrato = ?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Contrato {} no encontrado", id)))?;

    let monto_total = round2(payload.lineas.iter().map(|l| l.importe).sum::<f64>());

    let tx = db.transaction()?;

    // 1. Reemplazar líneas
    tx.execute(
        "DELETE FROM contrato_lineas WHERE IdContrato = ?1",
        params![id],
    )?;
    insertar_lineas(&tx, id, &payload.lineas)?;

    // 2. Actualizar contrato
    tx.execute(
        "UPDATE contratos
         SET IdCliente = ?1, IdTarjeta = ?2, Monto = ?3, Moneda = ?4,
             VigenciaDesde = ?5, Activo = ?6, NroSocio = ?7, Comentario = ?8,
             MultiVoucher = ?9, Vendedora = ?10
         WHERE IdContrato = ?11",
        params![
            payload.id_cliente,
            payload.id_tarjeta,
            monto_total,
            payload.moneda,
            payload.vigencia_desde,
            payload.activo as i64,
            payload.nro_socio,
            payload.comentario,
            payload.multi_voucher.unwrap_or(false) as i64,
            payload.vendedora,
            id,
        ],
    )?;

    // 3. Propagar cambio de Monto a débitos Pendientes
    //    (sólo los no enviados/anulados conservan monto actualizable)
    let pendientes: Vec<(i64, i64)> = {
        let mut stmt = tx.prepare(
            "SELECT IdDebito, NumeroCuota FROM debitos
             WHERE IdContrato = ?1 AND Estado = 'Pendiente'
             ORDER BY NumeroCuota",
        )?;
        let result = stmt.query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        result
    };

    let debitos_actualizados = pendientes.len() as i64;

    if debitos_actualizados > 0 {
        let monto_por_cuota = (monto_total / cantidad_cuotas as f64 * 100.0).floor() / 100.0;
        let monto_ultima_cuota =
            round2(monto_total - monto_por_cuota * (cantidad_cuotas - 1) as f64);

        for (id_debito, numero_cuota) in &pendientes {
            let monto = if *numero_cuota == cantidad_cuotas {
                monto_ultima_cuota
            } else {
                monto_por_cuota
            };
            tx.execute(
                "UPDATE debitos SET Monto = ?1 WHERE IdDebito = ?2",
                params![monto, id_debito],
            )?;
        }
    }

    tx.commit()?;

    let contrato = get_contrato_by_id(&db, id)?;

    Ok(UpdateContratoResult {
        contrato,
        debitos_actualizados,
    })
}

/// Reemplaza: POST /api/contratos/completo
/// Crea cliente (o reutiliza por documento) + tarjeta + contrato en una transacción.
#[tauri::command]
pub fn create_contrato_completo(
    state: tauri::State<AppState>,
    payload: CreateContratoCompleto,
) -> AppResult<CreateContratoResult> {
    require_session(&state)?;
    validar_lineas(&payload.lineas)?;

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let tx = db.transaction()?;

    // 1. Buscar o crear cliente
    let id_cliente =
        match find_cliente_por_documento(&tx, &payload.tipo_documento, &payload.numero_documento)?
        {
            Some(id) => {
                actualizar_cliente_tx(
                    &tx,
                    id,
                    &payload.nombre_razon_social,
                    &payload.tipo_documento,
                    &payload.numero_documento,
                    &payload.email,
                    payload.telefono.as_deref(),
                )?;
                id
            }
            None => crear_cliente_tx(
                &tx,
                &payload.nombre_razon_social,
                &payload.tipo_documento,
                &payload.numero_documento,
                &payload.email,
                payload.telefono.as_deref(),
            )?,
        };

    // 2. Crear tarjeta
    let id_tarjeta = crear_tarjeta_tx(
        &tx,
        id_cliente,
        &payload.ultimos4_digitos,
        payload.id_sello,
        &payload.fecha_vencimiento,
    )?;

    // 3. Crear contrato + débitos
    let result = crear_contrato_con_debitos_tx(
        &tx,
        id_cliente,
        id_tarjeta,
        &payload.lineas,
        &payload.moneda,
        &payload.vigencia_desde,
        payload.cantidad_cuotas,
        payload.activo.unwrap_or(true),
        payload.nro_socio.as_deref(),
        payload.comentario.as_deref(),
        payload.multi_voucher.unwrap_or(false),
        payload.vendedora.as_deref(),
    )?;

    tx.commit()?;
    Ok(result)
}

/// Reemplaza: PUT /api/contratos/:id/completo
/// Actualiza cliente + tarjeta + contrato en una transacción.
#[tauri::command]
pub fn update_contrato_completo(
    state: tauri::State<AppState>,
    id: i64,
    payload: UpdateContratoCompleto,
) -> AppResult<UpdateContratoResult> {
    require_session(&state)?;
    validar_lineas(&payload.lineas)?;

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;

    // Obtener IDs actuales del contrato
    let (id_cliente, id_tarjeta, cantidad_cuotas): (i64, i64, i64) = db
        .query_row(
            "SELECT IdCliente, IdTarjeta, CantidadCuotas FROM contratos WHERE IdContrato = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|_| AppError::NotFound(format!("Contrato {} no encontrado", id)))?;

    let monto_total = round2(payload.lineas.iter().map(|l| l.importe).sum::<f64>());

    let tx = db.transaction()?;

    // 1. Actualizar cliente
    actualizar_cliente_tx(
        &tx,
        id_cliente,
        &payload.nombre_razon_social,
        &payload.tipo_documento,
        &payload.numero_documento,
        &payload.email,
        payload.telefono.as_deref(),
    )?;

    // 2. Actualizar tarjeta
    tx.execute(
        "UPDATE tarjetas SET Ultimos4Digitos = ?1, IdSello = ?2, FechaVencimiento = ?3
         WHERE IdTarjeta = ?4",
        params![
            payload.ultimos4_digitos,
            payload.id_sello,
            payload.fecha_vencimiento,
            id_tarjeta,
        ],
    )?;

    // 3. Reemplazar líneas
    tx.execute(
        "DELETE FROM contrato_lineas WHERE IdContrato = ?1",
        params![id],
    )?;
    insertar_lineas(&tx, id, &payload.lineas)?;

    // 4. Actualizar contrato
    tx.execute(
        "UPDATE contratos
         SET Monto = ?1, Moneda = ?2, VigenciaDesde = ?3, Activo = ?4,
             NroSocio = ?5, Comentario = ?6, MultiVoucher = ?7, Vendedora = ?8
         WHERE IdContrato = ?9",
        params![
            monto_total,
            payload.moneda,
            payload.vigencia_desde,
            payload.activo as i64,
            payload.nro_socio,
            payload.comentario,
            payload.multi_voucher.unwrap_or(false) as i64,
            payload.vendedora,
            id,
        ],
    )?;

    // 5. Propagar a débitos pendientes
    let pendientes: Vec<(i64, i64)> = {
        let mut stmt = tx.prepare(
            "SELECT IdDebito, NumeroCuota FROM debitos
             WHERE IdContrato = ?1 AND Estado = 'Pendiente'
             ORDER BY NumeroCuota",
        )?;
        let result = stmt.query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        result
    };

    let debitos_actualizados = pendientes.len() as i64;

    if debitos_actualizados > 0 {
        let monto_por_cuota = (monto_total / cantidad_cuotas as f64 * 100.0).floor() / 100.0;
        let monto_ultima_cuota =
            round2(monto_total - monto_por_cuota * (cantidad_cuotas - 1) as f64);

        for (id_debito, numero_cuota) in &pendientes {
            let monto = if *numero_cuota == cantidad_cuotas {
                monto_ultima_cuota
            } else {
                monto_por_cuota
            };
            tx.execute(
                "UPDATE debitos SET Monto = ?1 WHERE IdDebito = ?2",
                params![monto, id_debito],
            )?;
        }
    }

    tx.commit()?;

    let contrato = get_contrato_by_id(&db, id)?;

    Ok(UpdateContratoResult {
        contrato,
        debitos_actualizados,
    })
}

/// Reemplaza: PATCH /api/contratos/:id/activo
/// Si se desactiva → anula todos los débitos Pendientes del contrato.
#[tauri::command]
pub fn toggle_contrato_activo(
    state: tauri::State<AppState>,
    id: i64,
    activo: bool,
) -> AppResult<SetActivoResult> {
    require_session(&state)?;

    let mut db = state.db.lock().map_err(|_| AppError::Io("Lock DB".into()))?;
    let tx = db.transaction()?;

    let changes = tx.execute(
        "UPDATE contratos SET Activo = ?1 WHERE IdContrato = ?2",
        params![activo as i64, id],
    )?;

    if changes == 0 {
        return Err(AppError::NotFound(format!("Contrato {} no encontrado", id)));
    }

    let debitos_anulados = if !activo {
        // Anular todos los débitos Pendientes del contrato
        let res = tx.execute(
            "UPDATE debitos SET Estado = 'Anulado', FechaAnulacion = ?1
             WHERE IdContrato = ?2 AND Estado = 'Pendiente'",
            params![hoy(), id],
        )?;
        res as i64
    } else {
        0
    };

    tx.commit()?;

    let contrato = get_contrato_by_id(&db, id)?;

    Ok(SetActivoResult {
        contrato,
        debitos_anulados,
    })
}
