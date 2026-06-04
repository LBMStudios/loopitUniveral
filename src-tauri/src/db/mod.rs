pub mod schema;
pub mod utils;

use crate::error::AppResult;
use rusqlite::Connection;
use std::path::Path;

/// Inicializa la base de datos SQLite:
/// 1. Crea / abre el archivo en `path`
/// 2. Ejecuta el schema (CREATE TABLE IF NOT EXISTS …)
/// 3. Ejecuta migraciones para DBs existentes
/// 4. Siembra sellos y usuario admin si es la primera vez
pub fn init_db(path: &Path) -> AppResult<Connection> {
    let conn = Connection::open(path)?;

    // Optimizaciones de rendimiento
    conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;

    // Crear tablas (idempotente)
    conn.execute_batch(schema::SCHEMA_SQL)?;

    // Migraciones de compatibilidad para bases de datos existentes
    migrate_clientes_numero_documento_nullable(&conn)?;
    migrate_tarjetas_add_numero_enc(&conn)?;
    migrate_archivos_add_tipo_estado(&conn)?;
    migrate_debitos_unify_archivo(&conn)?;

    // Seed inicial (solo en instalación nueva)
    seed_sellos(&conn)?;
    seed_admin_user(&conn)?;
    seed_datos_prueba(&conn)?;

    // PanHash: se ejecuta después del seed para poder backfillear datos de prueba también
    migrate_tarjetas_add_pan_hash(&conn)?;

    Ok(conn)
}

/// Hace NumeroDocumento nullable en clientes (era NOT NULL).
/// SQLite no soporta DROP CONSTRAINT, hay que recrear la tabla.
fn migrate_clientes_numero_documento_nullable(conn: &Connection) -> AppResult<()> {
    // PRAGMA table_info devuelve: cid, name, type, notnull, dflt_value, pk
    // notnull=1 significa NOT NULL constraint presente
    let is_not_null: bool = {
        let mut stmt = conn.prepare("PRAGMA table_info(clientes)")?;
        let mut found = false;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(1)?, r.get::<_, i64>(3)?))
        })?;
        for row in rows {
            let (name, notnull) = row?;
            if name == "NumeroDocumento" && notnull == 1 {
                found = true;
            }
        }
        found
    };

    if !is_not_null {
        return Ok(());
    }

    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    conn.execute_batch(r#"
        CREATE TABLE IF NOT EXISTS clientes_mig (
          IdCliente         INTEGER PRIMARY KEY AUTOINCREMENT,
          NombreRazonSocial TEXT    NOT NULL,
          TipoDocumento     TEXT    NOT NULL CHECK(TipoDocumento IN ('CI','RUT','Otro')),
          NumeroDocumento   TEXT,
          Email             TEXT    NOT NULL,
          Telefono          TEXT,
          Activo            INTEGER NOT NULL DEFAULT 1
        );
        INSERT INTO clientes_mig
          SELECT IdCliente, NombreRazonSocial, TipoDocumento, NumeroDocumento,
                 Email, Telefono, Activo
          FROM clientes;
        DROP TABLE clientes;
        ALTER TABLE clientes_mig RENAME TO clientes;
    "#)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(())
}

/// Unifica IdArchivoOdoo → IdArchivoEnvio y elimina columnas huérfanas (IdArchivoOdoo, FacturadoOdoo).
///
/// Si IdArchivoOdoo no existe, la DB ya está en el esquema nuevo — no-op.
/// Si existe:
///   1. Migra datos: `IdArchivoEnvio = IdArchivoOdoo` donde Odoo tiene valor y Envio no.
///   2. Recrea la tabla sin esas columnas, conservando todos los datos.
fn migrate_debitos_unify_archivo(conn: &Connection) -> AppResult<()> {
    let cols: Vec<String> = {
        let mut stmt = conn.prepare("PRAGMA table_info(debitos)")?;
        let result = stmt.query_map([], |r| r.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;
        result
    };

    let has_odoo = cols.iter().any(|c| c == "IdArchivoOdoo");
    if !has_odoo {
        return Ok(()); // Ya migrado
    }

    // Paso 1: preservar relación Odoo en el campo unificado (sin sobrescribir asignaciones existentes)
    conn.execute_batch(
        "UPDATE debitos
         SET IdArchivoEnvio = IdArchivoOdoo
         WHERE IdArchivoOdoo IS NOT NULL AND IdArchivoEnvio IS NULL;",
    )?;

    // Paso 2: recrear tabla sin IdArchivoOdoo ni FacturadoOdoo
    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    conn.execute_batch(r#"
        CREATE TABLE debitos_mig (
            IdDebito       INTEGER PRIMARY KEY AUTOINCREMENT,
            IdContrato     INTEGER NOT NULL REFERENCES contratos(IdContrato),
            Monto          REAL    NOT NULL CHECK(Monto > 0),
            Moneda         TEXT    NOT NULL CHECK(Moneda IN ('USD','UYU')),
            AnioMes        TEXT    NOT NULL,
            NumeroCuota    INTEGER NOT NULL,
            CuotasTotales  INTEGER NOT NULL,
            Estado         TEXT    NOT NULL
                CHECK(Estado IN ('Pendiente','Enviado','Debitado','Rechazado','Anulado'))
                DEFAULT 'Pendiente',
            IdArchivoEnvio INTEGER REFERENCES archivos_envio(IdArchivoEnvio),
            FechaCreacion  TEXT    NOT NULL,
            FechaAnulacion TEXT
        );
        INSERT INTO debitos_mig
            (IdDebito, IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales,
             Estado, IdArchivoEnvio, FechaCreacion, FechaAnulacion)
        SELECT
            IdDebito, IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales,
            Estado, IdArchivoEnvio, FechaCreacion, FechaAnulacion
        FROM debitos;
        DROP TABLE debitos;
        ALTER TABLE debitos_mig RENAME TO debitos;
        CREATE INDEX IF NOT EXISTS idx_debitos_contrato      ON debitos(IdContrato);
        CREATE INDEX IF NOT EXISTS idx_debitos_estado        ON debitos(Estado);
        CREATE INDEX IF NOT EXISTS idx_debitos_anio_mes      ON debitos(AnioMes);
        CREATE INDEX IF NOT EXISTS idx_debitos_archivo_envio ON debitos(IdArchivoEnvio);
    "#)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;

    Ok(())
}

/// Recrea archivos_envio para hacer IdSello nullable y agregar Tipo, Estado, FechaEnvio.
/// Detecta si ya fue migrado verificando la existencia de la columna Tipo.
fn migrate_archivos_add_tipo_estado(conn: &Connection) -> AppResult<()> {
    let has_tipo = {
        let mut stmt = conn.prepare("PRAGMA table_info(archivos_envio)")?;
        let cols: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;
        cols.iter().any(|c| c == "Tipo")
    };
    if has_tipo {
        return Ok(());
    }

    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    conn.execute_batch(r#"
        CREATE TABLE archivos_envio_mig (
            IdArchivoEnvio  INTEGER PRIMARY KEY AUTOINCREMENT,
            IdSello         INTEGER REFERENCES sellos(IdSello),
            AnioMes         TEXT    NOT NULL,
            FechaGeneracion TEXT    NOT NULL,
            NombreArchivo   TEXT    NOT NULL,
            CantidadDebitos INTEGER NOT NULL DEFAULT 0,
            MontoTotal      REAL    NOT NULL DEFAULT 0,
            Tipo            TEXT    NOT NULL DEFAULT 'PROCESADORA'
                            CHECK(Tipo IN ('PROCESADORA','ODOO')),
            Estado          TEXT    NOT NULL DEFAULT 'GENERADO'
                            CHECK(Estado IN ('GENERADO','ENVIADO')),
            FechaEnvio      TEXT
        );
        INSERT INTO archivos_envio_mig
            (IdArchivoEnvio, IdSello, AnioMes, FechaGeneracion, NombreArchivo,
             CantidadDebitos, MontoTotal, Tipo, Estado, FechaEnvio)
        SELECT IdArchivoEnvio, IdSello, AnioMes, FechaGeneracion, NombreArchivo,
               CantidadDebitos, MontoTotal, 'PROCESADORA', 'GENERADO', NULL
        FROM archivos_envio;
        DROP TABLE archivos_envio;
        ALTER TABLE archivos_envio_mig RENAME TO archivos_envio;
        CREATE INDEX IF NOT EXISTS idx_archivos_envio_sello ON archivos_envio(IdSello);
    "#)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;
    Ok(())
}

/// Agrega la columna NumeroTarjetaEnc a tarjetas si no existe.
fn migrate_tarjetas_add_numero_enc(conn: &Connection) -> AppResult<()> {
    let has_col: bool = {
        let cols: Vec<String> = {
            let mut stmt = conn.prepare("PRAGMA table_info(tarjetas)")?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(1))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        cols.iter().any(|c| c == "NumeroTarjetaEnc")
    };
    if !has_col {
        conn.execute_batch(
            "ALTER TABLE tarjetas ADD COLUMN NumeroTarjetaEnc TEXT;",
        )?;
    }
    Ok(())
}

/// Agrega la columna PanHash (HMAC-SHA256 del PAN) a tarjetas si no existe,
/// backfillea todos los registros y crea el índice UNIQUE.
///
/// Para tarjetas sin NumeroTarjetaEnc (datos de prueba / legacy) se usa un
/// sentinel determinista: hash_pan("LEGACY-NO-PAN:<id>"), que garantiza
/// unicidad por fila sin exponer ningún PAN real.
fn migrate_tarjetas_add_pan_hash(conn: &Connection) -> AppResult<()> {
    // 1. Agregar columna si no existe
    let has_col = {
        let mut stmt = conn.prepare("PRAGMA table_info(tarjetas)")?;
        let cols: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(1))?
            .collect::<Result<Vec<_>, _>>()?;
        cols.iter().any(|c| c == "PanHash")
    };
    if !has_col {
        conn.execute_batch("ALTER TABLE tarjetas ADD COLUMN PanHash TEXT;")?;
    }

    // 2. Backfill de filas sin PanHash
    let rows: Vec<(i64, Option<String>)> = {
        let mut stmt = conn.prepare(
            "SELECT IdTarjeta, NumeroTarjetaEnc FROM tarjetas WHERE PanHash IS NULL",
        )?;
        let collected = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        collected
    };

    for (id, enc) in rows {
        let pan_hash = match enc {
            Some(ref e) => {
                let pan = crate::crypto::decrypt_pan(e).map_err(|msg| {
                    crate::error::AppError::Io(format!(
                        "Error descifrando tarjeta IdTarjeta={}: {}",
                        id, msg
                    ))
                })?;
                crate::crypto::hash_pan(&pan)
            }
            // Sin PAN cifrado (datos de prueba o legacy): sentinel único por id
            None => crate::crypto::hash_pan(&format!("LEGACY-NO-PAN:{}", id)),
        };
        conn.execute(
            "UPDATE tarjetas SET PanHash = ?1 WHERE IdTarjeta = ?2",
            rusqlite::params![pan_hash, id],
        )?;
    }

    // 3. Eliminar duplicados de PanHash (mantener el IdTarjeta más bajo)
    conn.execute_batch(
        r#"
        DELETE FROM tarjetas 
        WHERE IdTarjeta NOT IN (
            SELECT MIN(IdTarjeta) 
            FROM tarjetas 
            WHERE PanHash IS NOT NULL 
            GROUP BY PanHash
        );
        "#,
    )?;

    // 4. Índice UNIQUE (idempotente)
    conn.execute_batch(
        "CREATE UNIQUE INDEX IF NOT EXISTS idx_tarjetas_pan_hash ON tarjetas(PanHash);",
    )?;

    Ok(())
}

/// Inserta los 3 sellos por defecto (VISA, MASTER, OCA) si no existen.
fn seed_sellos(conn: &Connection) -> AppResult<()> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM sellos", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    conn.execute_batch(
        "INSERT INTO sellos (Nombre, CodPesos, CodDolares, CodEmpresa, CodSucursal, DiaCorte, DiaEnvioTxt)
         VALUES
           ('VISA',   '001', '002', '0001', '001', 25, 20),
           ('MASTER', '003', '004', '0002', '001', 25, 20),
           ('OCA',    '005', NULL,  '0003', '001', 28, 23);",
    )?;

    Ok(())
}

/// Siembra productos, clientes, tarjetas, contratos y débitos de prueba.
/// Solo se ejecuta si la tabla productos está vacía (fresh install).
fn seed_datos_prueba(conn: &Connection) -> AppResult<()> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM productos", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    // Los IDs de sellos siguen el orden del seed: VISA=1, MASTER=2, OCA=3
    // Deshabilitamos FK temporalmente para poder insertar en cualquier orden
    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    conn.execute_batch(r#"
        -- ── Productos ──────────────────────────────────────────────────────────
        INSERT INTO productos (NombreProducto, Moneda, FacturaConIVA) VALUES
            ('Plan Básico',   'UYU', 0),
            ('Plan Premium',  'UYU', 1),
            ('Plan Dólares',  'USD', 0),
            ('Mantenimiento', 'UYU', 0);

        -- ── Clientes ───────────────────────────────────────────────────────────
        INSERT INTO clientes (NombreRazonSocial, TipoDocumento, NumeroDocumento, Email, Telefono, Activo) VALUES
            ('Juan García',        'CI',  '12345678',    'juan.garcia@email.com',      '099111222', 1),
            ('María López',        'CI',  '87654321',    'maria.lopez@email.com',      '099333444', 1),
            ('Tech Solutions SRL', 'RUT', '214567800012','info@techsolutions.com.uy',  '29001234',  1),
            ('Roberto Fernández',  'CI',  '45678912',    'roberto.fernandez@email.com', NULL,       1),
            ('Ana Martínez',       'CI',  '33445566',    'ana.martinez@email.com',     '091555666', 1);

        -- ── Tarjetas ───────────────────────────────────────────────────────────
        -- IdCliente: Juan=1 María=2 Tech=3 Roberto=4 Ana=5
        -- IdSello:   VISA=1 MASTER=2 OCA=3
        INSERT INTO tarjetas (IdCliente, Ultimos4Digitos, IdSello, FechaVencimiento, Activa) VALUES
            (1, '1234', 1, '2027-06-30', 1),
            (1, '5678', 2, '2026-12-31', 1),
            (2, '9012', 1, '2028-03-31', 1),
            (3, '3456', 2, '2027-09-30', 1),
            (4, '7890', 3, '2026-09-30', 1),
            (5, '2345', 1, '2027-12-31', 1);

        -- ── Contratos ──────────────────────────────────────────────────────────
        -- C1: Juan / VISA 1234  / Plan Básico  / 12 cuotas $100 UYU / desde 2025-04
        -- C2: María / VISA 9012 / Plan Premium / 12 cuotas $300 UYU / desde 2025-04
        -- C3: Tech  / MASTER    / Plan Dólares / 6 cuotas $200 USD  / desde 2025-10
        -- C4: Roberto / OCA     / Básico+Mant  / 6 cuotas $120 UYU / desde 2026-01
        -- C5: Ana   / VISA 2345 / Plan Premium / 3 cuotas $300 UYU / desde 2026-02
        INSERT INTO contratos (IdCliente, IdTarjeta, Monto, Moneda, VigenciaDesde, VigenciaHasta, CantidadCuotas, Activo, NroSocio, Comentario, MultiVoucher, Vendedora) VALUES
            (1, 1, 1200.00, 'UYU', '2025-04-01', '2026-04-01', 12, 1, 'S-0001', NULL,           0, 'Laura'),
            (2, 3, 3600.00, 'UYU', '2025-04-01', '2026-04-01', 12, 1, 'S-0002', NULL,           0, 'Laura'),
            (3, 4, 1200.00, 'USD', '2025-10-01', '2026-04-01',  6, 1, 'S-0003', 'Contrato USD', 0, 'Sofía'),
            (4, 5,  720.00, 'UYU', '2026-01-01', '2026-07-01',  6, 1, 'S-0004', NULL,           0, NULL),
            (5, 6,  900.00, 'UYU', '2026-02-01', '2026-05-01',  3, 1, 'S-0005', NULL,           0, 'Sofía');

        -- ── Contrato lineas ────────────────────────────────────────────────────
        INSERT INTO contrato_lineas (IdContrato, IdProducto, Voucher, Importe, FechaCreacion) VALUES
            (1, 1, 'V-2504-001',  1200.00, '2025-04-01'),
            (2, 2, 'V-2504-002',  3600.00, '2025-04-01'),
            (3, 3, 'V-2510-003',  1200.00, '2025-10-01'),
            (4, 1, 'V-2601-004A',  600.00, '2026-01-01'),
            (4, 4, 'V-2601-004B',  120.00, '2026-01-01'),
            (5, 2, 'V-2602-005',   900.00, '2026-02-01');

        -- ── Débitos contrato 1 — UYU $100/cuota ───────────────────────────────
        INSERT INTO debitos (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales, Estado, FechaCreacion) VALUES
            (1, 100.00, 'UYU', '2025-04',  1, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-05',  2, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-06',  3, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-07',  4, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-08',  5, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-09',  6, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-10',  7, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-11',  8, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2025-12',  9, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2026-01', 10, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2026-02', 11, 12, 'Debitado',  '2025-04-01'),
            (1, 100.00, 'UYU', '2026-03', 12, 12, 'Pendiente', '2025-04-01');

        -- ── Débitos contrato 2 — UYU $300/cuota (cuota 6 rechazada) ───────────
        INSERT INTO debitos (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales, Estado, FechaCreacion) VALUES
            (2, 300.00, 'UYU', '2025-04',  1, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-05',  2, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-06',  3, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-07',  4, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-08',  5, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-09',  6, 12, 'Rechazado', '2025-04-01'),
            (2, 300.00, 'UYU', '2025-10',  7, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-11',  8, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2025-12',  9, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2026-01', 10, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2026-02', 11, 12, 'Debitado',  '2025-04-01'),
            (2, 300.00, 'UYU', '2026-03', 12, 12, 'Pendiente', '2025-04-01');

        -- ── Débitos contrato 3 — USD $200/cuota ───────────────────────────────
        INSERT INTO debitos (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales, Estado, FechaCreacion) VALUES
            (3, 200.00, 'USD', '2025-10', 1, 6, 'Debitado',  '2025-10-01'),
            (3, 200.00, 'USD', '2025-11', 2, 6, 'Debitado',  '2025-10-01'),
            (3, 200.00, 'USD', '2025-12', 3, 6, 'Debitado',  '2025-10-01'),
            (3, 200.00, 'USD', '2026-01', 4, 6, 'Debitado',  '2025-10-01'),
            (3, 200.00, 'USD', '2026-02', 5, 6, 'Debitado',  '2025-10-01'),
            (3, 200.00, 'USD', '2026-03', 6, 6, 'Pendiente', '2025-10-01');

        -- ── Débitos contrato 4 — UYU $120/cuota (cuota 2 rechazada) ───────────
        INSERT INTO debitos (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales, Estado, FechaCreacion) VALUES
            (4, 120.00, 'UYU', '2026-01', 1, 6, 'Debitado',  '2026-01-01'),
            (4, 120.00, 'UYU', '2026-02', 2, 6, 'Rechazado', '2026-01-01'),
            (4, 120.00, 'UYU', '2026-03', 3, 6, 'Pendiente', '2026-01-01'),
            (4, 120.00, 'UYU', '2026-04', 4, 6, 'Pendiente', '2026-01-01'),
            (4, 120.00, 'UYU', '2026-05', 5, 6, 'Pendiente', '2026-01-01'),
            (4, 120.00, 'UYU', '2026-06', 6, 6, 'Pendiente', '2026-01-01');

        -- ── Débitos contrato 5 — UYU $300/cuota ───────────────────────────────
        INSERT INTO debitos (IdContrato, Monto, Moneda, AnioMes, NumeroCuota, CuotasTotales, Estado, FechaCreacion) VALUES
            (5, 300.00, 'UYU', '2026-02', 1, 3, 'Debitado',  '2026-02-01'),
            (5, 300.00, 'UYU', '2026-03', 2, 3, 'Pendiente', '2026-02-01'),
            (5, 300.00, 'UYU', '2026-04', 3, 3, 'Pendiente', '2026-02-01');
    "#)?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")?;

    Ok(())
}

/// Crea el usuario admin con contraseña "admin" si no existe ningún usuario.
fn seed_admin_user(conn: &Connection) -> AppResult<()> {
    let count: i64 =
        conn.query_row("SELECT COUNT(*) FROM usuarios", [], |r| r.get(0))?;
    if count > 0 {
        return Ok(());
    }

    let hash = bcrypt::hash("admin", bcrypt::DEFAULT_COST)
        .map_err(|e| crate::error::AppError::Io(e.to_string()))?;

    conn.execute(
        "INSERT INTO usuarios (Username, PasswordHash, NombreCompleto, Activo, FechaCreacion)
         VALUES (?1, ?2, ?3, 1, ?4)",
        rusqlite::params!["admin", hash, "Administrador", utils::hoy()],
    )?;

    Ok(())
}
