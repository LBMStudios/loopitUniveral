/// Schema SQL embebido. Se ejecuta al iniciar si la DB está vacía.
/// Idéntico al schema.sql del backend Node.js original.
pub const SCHEMA_SQL: &str = r#"
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS usuarios (
  IdUsuario      INTEGER PRIMARY KEY AUTOINCREMENT,
  Username       TEXT    NOT NULL UNIQUE,
  PasswordHash   TEXT    NOT NULL,
  NombreCompleto TEXT    NOT NULL,
  Activo         INTEGER NOT NULL DEFAULT 1,
  FechaCreacion  TEXT    NOT NULL
);

CREATE TABLE IF NOT EXISTS productos (
  IdProducto     INTEGER PRIMARY KEY AUTOINCREMENT,
  NombreProducto TEXT    NOT NULL,
  Moneda         TEXT    NOT NULL CHECK(Moneda IN ('USD','UYU')),
  FacturaConIVA  INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS clientes (
  IdCliente         INTEGER PRIMARY KEY AUTOINCREMENT,
  NombreRazonSocial TEXT    NOT NULL,
  TipoDocumento     TEXT    NOT NULL CHECK(TipoDocumento IN ('CI','RUT','Otro')),
  NumeroDocumento   TEXT,
  Email             TEXT    NOT NULL,
  Telefono          TEXT,
  Activo            INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS sellos (
  IdSello     INTEGER PRIMARY KEY AUTOINCREMENT,
  Nombre      TEXT    NOT NULL UNIQUE,
  CodPesos    TEXT,
  CodDolares  TEXT,
  CodEmpresa  TEXT,
  CodSucursal TEXT,
  DiaCorte    INTEGER,
  DiaEnvioTxt INTEGER
);

CREATE TABLE IF NOT EXISTS tarjetas (
  IdTarjeta        INTEGER PRIMARY KEY AUTOINCREMENT,
  IdCliente        INTEGER NOT NULL REFERENCES clientes(IdCliente),
  Ultimos4Digitos  TEXT    NOT NULL,
  NumeroTarjetaEnc TEXT,
  IdSello          INTEGER NOT NULL REFERENCES sellos(IdSello),
  FechaVencimiento TEXT    NOT NULL,
  Activa           INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS contratos (
  IdContrato     INTEGER PRIMARY KEY AUTOINCREMENT,
  IdCliente      INTEGER NOT NULL REFERENCES clientes(IdCliente),
  IdTarjeta      INTEGER NOT NULL REFERENCES tarjetas(IdTarjeta),
  Monto          REAL    NOT NULL DEFAULT 0,
  Moneda         TEXT    NOT NULL CHECK(Moneda IN ('USD','UYU')),
  VigenciaDesde  TEXT    NOT NULL,
  VigenciaHasta  TEXT,
  CantidadCuotas INTEGER NOT NULL DEFAULT 1,
  Activo         INTEGER NOT NULL DEFAULT 1,
  NroSocio       TEXT,
  Comentario     TEXT,
  MultiVoucher   INTEGER NOT NULL DEFAULT 0,
  Vendedora      TEXT
);

CREATE TABLE IF NOT EXISTS contrato_lineas (
  IdContratoLinea INTEGER PRIMARY KEY AUTOINCREMENT,
  IdContrato      INTEGER NOT NULL REFERENCES contratos(IdContrato),
  IdProducto      INTEGER NOT NULL REFERENCES productos(IdProducto),
  Voucher         TEXT    NOT NULL,
  Importe         REAL    NOT NULL CHECK(Importe > 0),
  FechaCreacion   TEXT    NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_contrato_lineas_contrato ON contrato_lineas(IdContrato);
CREATE INDEX IF NOT EXISTS idx_contrato_lineas_voucher  ON contrato_lineas(Voucher);

CREATE TABLE IF NOT EXISTS archivos_envio (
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

CREATE TABLE IF NOT EXISTS debitos (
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

-- TODO: IdSello aquí actúa como proxy del adquirente/red-de-pago.
-- Por ahora reutilizamos la tabla `sellos` existente (que ya tiene CodPesos,
-- CodDolares, DiaCorte, etc.) en lugar de crear una entidad separada "Adquirente".
-- Si en el futuro los conceptos divergen (ej: un adquirente con múltiples sellos,
-- o configuración de archivo independiente por adquirente), se deberá introducir
-- esa distinción como migración explícita sin romper esta tabla.
CREATE TABLE IF NOT EXISTS adhesiones_debito (
  IdAdhesion     INTEGER PRIMARY KEY AUTOINCREMENT,
  IdCliente      INTEGER NOT NULL REFERENCES clientes(IdCliente),
  NumeroAdhesion TEXT    NOT NULL,
  IdTarjeta      INTEGER REFERENCES tarjetas(IdTarjeta),
  IdSello        INTEGER NOT NULL REFERENCES sellos(IdSello),
  Estado         TEXT    NOT NULL DEFAULT 'Activa'
                 CHECK(Estado IN ('Activa','Inactiva')),
  FechaAlta      TEXT    NOT NULL,
  UNIQUE(IdCliente, IdSello, NumeroAdhesion)
);

CREATE INDEX IF NOT EXISTS idx_debitos_contrato        ON debitos(IdContrato);
CREATE INDEX IF NOT EXISTS idx_debitos_estado          ON debitos(Estado);
CREATE INDEX IF NOT EXISTS idx_debitos_anio_mes        ON debitos(AnioMes);
CREATE INDEX IF NOT EXISTS idx_debitos_archivo_envio   ON debitos(IdArchivoEnvio);
CREATE INDEX IF NOT EXISTS idx_tarjetas_cliente        ON tarjetas(IdCliente);
CREATE INDEX IF NOT EXISTS idx_tarjetas_sello          ON tarjetas(IdSello);
CREATE INDEX IF NOT EXISTS idx_contratos_cliente       ON contratos(IdCliente);
CREATE INDEX IF NOT EXISTS idx_archivos_envio_sello    ON archivos_envio(IdSello);
-- Cubre la subquery de enriquecimiento: WHERE IdCliente=? AND IdSello=? AND Estado='Activa'
CREATE INDEX IF NOT EXISTS idx_adhesiones_cliente_sello_estado
  ON adhesiones_debito(IdCliente, IdSello, Estado);
"#;
