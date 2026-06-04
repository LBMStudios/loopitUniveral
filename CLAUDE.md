# CLAUDE.md — LoopIT / Conexa

Guía de referencia para el asistente de IA. Leer antes de cualquier tarea de código.

---

## 1. Qué es este proyecto

**Conexa** (nombre comercial de LoopIT) es una aplicación de escritorio para gestión de pagos por débito automático y suscripciones con tarjetas de crédito/débito. Es completamente autocontenida: no requiere servidor externo. Toda la lógica, la base de datos y el cifrado viven en el binario instalado.

### Flujo de negocio central

```
Cliente → tiene Tarjetas → asociadas a un Sello (procesadora)
         ↓
      Contrato (cliente + tarjeta + productos + monto + cuotas)
         ↓
      Débitos (generados automáticamente, 1 por cuota)
         ↓
      Archivo de Envío (lote de débitos → enviado a la procesadora)
```

Los **Débitos** recorren el ciclo: `Pendiente → Enviado → Debitado | Rechazado | Anulado`.
Solo se pueden **anular** débitos en estado `Pendiente`.
Al generar un **Archivo de Envío**, todos los débitos incluidos pasan a `Enviado` en una transacción atómica.

---

## 2. Stack tecnológico

| Capa | Tecnología |
|------|-----------|
| UI | Angular 21 (standalone components, Signals, `@for`/`@if`) |
| Estilos | SCSS modular (`src/styles/`) |
| Shell de escritorio | Tauri 2 |
| Lógica de negocio | Rust (rusqlite, bcrypt, chrono, aes_gcm, hmac, rust_xlsxwriter) |
| Base de datos | SQLite embebida |
| IPC frontend↔backend | `invoke()` de Tauri (Promise-based, sin HTTP) |
| Gráficos | ECharts vía ngx-echarts |
| Excel (frontend) | xlsx (lectura + generación) |
| Excel (backend) | rust_xlsxwriter (generación en memoria, exportado como base64) |
| Plugins Tauri | tauri-plugin-fs, tauri-plugin-dialog, tauri-plugin-shell |
| Cifrado tarjetas | AES-256-GCM (PAN completo) + HMAC-SHA256 (deduplicación) |
| Contraseñas | bcrypt |

**No se usa HttpClient.** Todo el acceso a datos pasa por `tauriInvoke<T>(command, payload)`.

---

## 3. Estructura de carpetas

```
LoopIT/
├── frontend/
│   └── src/app/
│       ├── features/           # Un subdirectorio por pantalla/feature
│       ├── services/           # Servicios con estado (Signals)
│       ├── models/             # Interfaces TypeScript
│       ├── guards/             # auth.guard.ts
│       ├── shared/             # Componentes reutilizables + utilidades
│       ├── core/               # invoke.ts (wrapper Tauri)
│       └── app.routes.ts       # Rutas lazy-loaded
├── src-tauri/
│   └── src/
│       ├── commands/           # Handlers Tauri (#[tauri::command])
│       ├── models/             # Structs Rust (serde)
│       ├── db/                 # init_db, schema, migrations
│       ├── crypto.rs           # Cifrado PAN + hash
│       └── lib.rs              # Setup Tauri + registro de comandos
└── CLAUDE.md
```

---

## 4. Entidades del dominio

### Clientes
Persona física o empresa. Campos: nombre/razón social, tipo documento (CI/RUT/Otro), número de documento (nullable), email, teléfono, activo. Nunca se elimina físicamente; se desactiva.

### Tarjetas
Tarjeta de crédito/débito de un Cliente. El PAN completo se almacena cifrado (AES-256-GCM, base64). En la UI solo se muestran los últimos 4 dígitos. Asociada a un Sello. Tiene fecha de vencimiento. Puede estar activa/inactiva.

### Sellos
Procesadora o adquiriente (ej.: Visa, Mastercard, OCA). Tiene código de empresa, código de sucursal, moneda base, día de corte, día de envío TXT. CRUD completo.

### Productos
Artículo o servicio facturable. Tiene nombre, moneda (USD/UYU) y flag de IVA. CRUD completo.

### Contratos
Acuerdo de débito entre un Cliente y una Tarjeta para un conjunto de Productos. Campos clave: monto, moneda, fechas de vigencia, cantidad de cuotas, flag multi-voucher, razón social del comercio. Al crear un Contrato se generan automáticamente N Débitos (uno por cuota). Se puede activar/desactivar.

### Débitos
Instrucción de cobro individual. Ligada a un Contrato. Campos: monto, moneda, período (YYYYMM), número de cuota, estado, IdArchivoEnvio (NULL hasta que se lote). Estados: `Pendiente | Enviado | Debitado | Rechazado | Anulado`.

### Archivos de Envío
Lote de Débitos agrupados por Sello + período. Generación transaccional: crea el registro y actualiza todos los débitos incluidos en una sola operación. Exportable a Excel (descarga local vía dialog de Tauri).

### Adhesiones de Débito
Mandato de débito automático: vincula Cliente + Tarjeta + Sello. Tiene número de consentimiento y estado activo/inactivo.

### Usuarios
Cuentas del personal. Contraseña hasheada con bcrypt. La sesión se guarda en memoria en el `AppState` de Rust (se pierde al cerrar la app). No hay JWT ni cookies.

---

## 5. Arquitectura Frontend

### Servicios — patrón obligatorio

```typescript
// Estado privado
#state = signal<XState>({ items: [], loading: false, error: null });

// Selectores públicos
items   = computed(() => this.#state().items);
loading = computed(() => this.#state().loading);
error   = computed(() => this.#state().error);

// Cargador
async loadItems(): Promise<void> {
  this.#state.update(s => ({ ...s, loading: true, error: null }));
  try {
    const items = await tauriInvoke<X[]>('get_xs');
    this.#state.update(s => ({ ...s, items, loading: false }));
  } catch (err) {
    this.#state.update(s => ({ ...s, error: String(err), loading: false }));
  }
}

// Métodos de escritura: retornan Observable via from()
create(payload: CreateX): Observable<X> {
  return from(tauriInvoke<X>('create_x', { payload }));
}
```

No usar RxJS BehaviorSubject ni NgRx. No usar HttpClient.

### Componentes — patrón obligatorio

1. Inyectar servicio + `Router` (y `ActivatedRoute` si hay params).
2. Exponer señales del servicio directamente en el template.
3. Señales locales para UI: `searchText = signal('')`, filtros, loading local si aplica.
4. `computed()` para listas derivadas (filtrado, ordenamiento).
5. `ngOnInit` llama al método de carga del servicio.
6. Manejadores de submit verifican `form.invalid` antes de llamar al servicio.
7. `.subscribe({ next: () => router.navigate(...), error: (e) => toast.error(e) })`.

### Formularios

- ReactiveFormsModule + FormBuilder.
- `getRawValue()` para incluir campos desactivados.
- Validadores Angular (`Validators.required`, `Validators.email`, etc.).
- Mostrar errores solo cuando el control está `dirty || touched`.

### Filtro de texto

- Utilidad en `src/app/shared/filter-utils.ts` → `filterItems<T>(items, search, keys)`.
- Señal `searchText = signal('')` + `computed()` en cada componente de lista.
- Para entidades con FK (contrato, tarjeta) se construye un string haystack antes de filtrar.
- Estilo: `.search-bar` / `.search-bar__input`.

### Notificaciones

- Usar siempre `ToastService` (inyectar, llamar `.success(msg)` o `.error(msg)`).
- No usar `alert()` ni `console.error()` visibles al usuario.

---

## 6. Arquitectura Backend (Rust / Tauri)

### Comandos

Todos los handlers viven en `src-tauri/src/commands/`. Cada uno recibe `State<AppState>` y retorna `Result<T, AppError>`. Los errores se serializan como strings para el frontend.

### Base de datos

- SQLite con WAL mode y `PRAGMA foreign_keys = ON`.
- Schema en `src-tauri/src/db/schema.rs` (sentencias `CREATE TABLE IF NOT EXISTS`).
- Migraciones en `src-tauri/src/db/mod.rs` → función `run_migrations()` que ejecuta ALTER TABLE idempotentes.
- No borrar datos: usar soft-delete con columna `Activo INTEGER DEFAULT 1`.

### Cifrado

- `crypto.rs` expone: `encrypt_pan(pan) → String`, `decrypt_pan(enc) → String`, `hash_pan(pan) → String`, `extract_ultimos4(pan) → String`.
- El hash se almacena como índice UNIQUE para evitar duplicados sin exponer el PAN.
- La clave de cifrado está embebida en el binario.

### AppState

```rust
pub struct AppState {
    pub db: Mutex<Connection>,
    pub session: Mutex<Option<SessionUser>>,
}
```

La sesión es volátil (solo en RAM). Si la app se cierra, el usuario debe volver a iniciar sesión.

---

## 7. Pantallas y rutas

| Ruta | Componente | Descripción |
|------|-----------|-------------|
| `/login` | LoginComponent | Autenticación |
| `/home` | HomeComponent | Dashboard KPIs + gráficos |
| `/clientes-tarjetas` | ClientesTarjetasListComponent | Vista unificada clientes+tarjetas; import/export Excel |
| `/clientes/nuevo` | ClienteCreateComponent | Alta de cliente |
| `/clientes/:id/editar` | ClienteEditComponent | Edición de cliente |
| `/tarjetas/nueva` | TarjetaCreateComponent | Alta de tarjeta |
| `/tarjetas/:id/editar` | TarjetaEditComponent | Edición de tarjeta |
| `/contratos` | ContratoListComponent | Lista de contratos + filtros |
| `/contratos/nuevo` | ContratoCreateComponent | Alta de contrato + líneas + débitos |
| `/contratos/:id/editar` | ContratoEditComponent | Edición de contrato |
| `/debitos` | DebitoListComponent | Lista de débitos; filtros por estado, mes, contrato |
| `/archivos` | ArchivoListComponent | Lotes enviados + descarga Excel |
| `/reportes` | ReportesComponent | Vista alternativa de archivos/reportes |
| `/productos` | ProductoListComponent | CRUD productos |
| `/sellos` | SelloListComponent | CRUD sellos/procesadoras |
| `/adhesiones` | AdhesionListComponent | Mandatos de débito (query param `?idCliente=`) |
| `/usuarios` | UsuarioListComponent | Gestión de usuarios del sistema |

Todas las rutas excepto `/login` están protegidas por `authGuard`.
Las rutas son lazy-loaded (`loadComponent`).

---

## 8. Estilos globales

Los estilos globales están en `frontend/src/styles/` e importados en `styles.scss`. **No duplicar en componentes lo que ya está definido globalmente.**

### Clases disponibles (usar siempre estas primero)

| Clase | Uso |
|-------|-----|
| `.page` | Contenedor principal de cada pantalla |
| `.page__header` | Cabecera de pantalla (título + acciones) |
| `.section.card` | Tarjeta/sección de contenido |
| `.table-wrapper` | Envoltorio scroll horizontal de tablas |
| `.table` | Tabla de datos |
| `.form__input` | Input de formulario |
| `.form__select` | Select de formulario |
| `.btn` | Botón base |
| `.btn--primary` | Botón primario |
| `.btn--danger` | Botón destructivo |
| `.filters` | Contenedor de filtros |
| `.search-bar` / `.search-bar__input` | Barra de búsqueda |

### Colores de estado de débito (usar exactos)

| Estado | Color |
|--------|-------|
| Pendiente | `#ffc107` (ámbar) |
| Enviado | `#16a34a` (verde) |
| Debitado | `#0d9488` (teal) |
| Rechazado | `#dc3545` (rojo) |
| Anulado | `#adb5bd` (gris) |

---

## 9. Consistencia entre pantallas — reglas obligatorias

Estas reglas aplican a **todas** las pantallas, sin excepción. Al agregar o modificar una pantalla, verificar que las siguientes convenciones se respeten:

1. **Estructura de layout**: Toda pantalla usa `.page` > `.page__header` > `.section.card`. No inventar estructuras alternativas.

2. **Tablas**: Toda lista de entidades usa `.table-wrapper` > `.table`. La última columna de acciones usa el componente `RowMenuComponent` (no botones inline).

3. **Formularios**: Todo formulario usa las clases globales `.form__input` / `.form__select`. Los botones de submit usan `.btn.btn--primary`. El botón cancelar usa `.btn` sin modificador.

4. **Feedback al usuario**: Toda operación async (crear, editar, eliminar, exportar) muestra un toast de éxito o error vía `ToastService`. Nunca dejar operaciones silenciosas.

5. **Estado vacío**: Toda lista que puede estar vacía muestra un mensaje descriptivo (ej.: "No hay contratos registrados").

6. **Loading**: Toda pantalla que carga datos muestra un indicador de carga mientras `loading()` es `true`.

7. **Filtro de texto**: Toda pantalla de lista incluye una barra de búsqueda (`.search-bar`) que filtra en tiempo real.

8. **Soft-delete**: Las entidades no se eliminan físicamente. Se desactivan con un campo `Activo`. El menú de fila ofrece "Activar" o "Desactivar" según el estado actual.

9. **Exportar a Excel**: Las pantallas que exportan usan `ExcelExportService.exportToExcel(rows, filename)` que abre el diálogo de guardado de Tauri y luego ofrece un toast con "Abrir archivo" / "Mostrar en carpeta".

10. **Nombres en español**: Todos los labels, placeholders, mensajes de error y textos de UI están en español (Uruguay). No mezclar idiomas en la UI.

---

## 10. Convenciones de código

### TypeScript / Angular

- **Standalone components** con `imports: []` explícitos. No usar NgModules.
- **`@for` y `@if`** en lugar de `*ngFor` y `*ngIf`.
- **Signals** para todo estado reactivo. No usar `BehaviorSubject` ni `Subject` para estado de UI.
- **`[(ngModel)]`** para formularios simples con propiedades planas. Para signals: split binding `[ngModel]="sig()" (ngModelChange)="sig.set($event)"`.
- Los componentes de lista tienen: `searchText = signal('')`, `filtered<Entity> = computed(...)`.
- `ngOnInit` solo llama métodos de carga; sin lógica compleja.
- Evitar `any`; tipar siempre con las interfaces de `src/app/models/`.

### Rust

- Toda función de comando devuelve `Result<T, AppError>`.
- Obtener conexión DB: `let db = state.db.lock().unwrap();`
- Obtener sesión: `let session = state.session.lock().unwrap(); let user = session.as_ref().ok_or(AppError::Unauthorized)?;`
- No hacer `unwrap()` en operaciones que pueden fallar en producción; usar `?` o mapear el error.
- Usar `rusqlite::params![]` para todos los parámetros SQL (nunca interpolación de strings).

---

## 11. Qué NO hacer

- **No agregar HttpClient** — todo IPC va por `tauriInvoke`.
- **No crear NgModules** — solo standalone components.
- **No usar `localStorage` o `sessionStorage`** — el estado de sesión vive en Rust.
- **No hardcodear colores en estilos de componente** — usar las variables CSS globales o las clases definidas.
- **No borrar registros físicamente** desde el frontend (salvo Productos y Sellos que sí tienen delete hard en el backend).
- **No agregar dependencias npm** sin confirmar con el usuario.
- **No generar archivos de migración nuevos** sin actualizar también `run_migrations()` en `src-tauri/src/db/mod.rs`.
- **No cambiar el esquema de cifrado** del PAN sin migrar los datos existentes.

---

## 12. Comandos de desarrollo

```bash
# Instalar dependencias frontend (primera vez)
cd frontend && npm install && cd ..

# Modo desarrollo (abre ventana Tauri + hot-reload Angular)
cargo tauri dev

# Build de producción (genera instalador)
cargo tauri build

# Solo frontend (sin Tauri, para pruebas de UI)
cd frontend && npm start
```

La app se identifica como **"Conexa"** en la ventana de escritorio y en los bundles. El nombre interno del proyecto es LoopIT.
