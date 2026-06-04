# LoopIT — Setup inicial

App de escritorio construida con **Tauri 2** (Rust) + **Angular 21**.

---

## 1. Prerequisitos

### Node.js
Descargá la versión LTS desde https://nodejs.org
Verificá la instalación:
```bash
node -v   # >= 18
npm -v
```

### Rust
Instalá `rustup` desde https://rustup.rs
En Windows ejecutá el instalador `.exe`. Luego:
```bash
rustup update stable
rustc --version
cargo --version
```

### Visual Studio Build Tools (solo Windows)
Requerido por Rust para compilar código nativo.
Descargá desde https://visualstudio.microsoft.com/visual-cpp-build-tools/
Durante la instalación seleccioná **"Desarrollo de escritorio con C++"**.

> **Nota:** Windows 10/11 ya incluye WebView2, que Tauri también necesita. No hace falta instalarlo por separado.

### Tauri CLI
```bash
cargo install tauri-cli --version "^2"
```

---

## 2. Clonar el repositorio

```bash
git clone <url-del-repo>
cd LoopIT
```

---

## 3. Instalar dependencias del frontend

```bash
cd frontend
npm install
cd ..
```

---

## 4. Levantar en modo desarrollo

Desde la raíz del proyecto:
```bash
cargo tauri dev
```

Esto hace automáticamente:
1. Inicia `ng serve` en `http://localhost:4200`
2. Compila el backend Rust
3. Abre la ventana de la app

> La primera compilación de Rust tarda varios minutos (descarga e instala todas las dependencias). Las siguientes son mucho más rápidas.

---

## 5. Generar build de producción

```bash
cargo tauri build
```

El instalador generado queda en `src-tauri/target/release/bundle/`.

---

## Resumen de dependencias del proyecto

| Capa | Tecnología |
|------|-----------|
| Frontend | Angular 21, TypeScript, SCSS, ngx-echarts |
| Desktop | Tauri 2 |
| Backend (Rust) | rusqlite (SQLite embebido), bcrypt, chrono, rust_xlsxwriter |
| Base de datos | SQLite (sin servidor externo, embebida en la app) |

No se requiere ningún servidor ni base de datos externo.
