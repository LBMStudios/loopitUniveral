pub mod commands;
pub mod crypto;
pub mod db;
pub mod error;
pub mod models;

use std::sync::Mutex;

/// Estado global de la aplicación compartido entre todos los commands.
/// - `db`: conexión SQLite protegida por Mutex (un solo writer a la vez — correcto para desktop)
/// - `session`: usuario autenticado en memoria (reemplaza JWT)
pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
    pub session: Mutex<Option<models::usuario::SessionUser>>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            // Obtener directorio de datos de la aplicación (ej: %APPDATA%/com.conexa.app)
            use tauri::Manager;
            let app_dir = app
                .path()
                .app_data_dir()
                .expect("No se pudo obtener el directorio de datos de la app");

            std::fs::create_dir_all(&app_dir)
                .expect("No se pudo crear el directorio de datos");

            let db_path = app_dir.join("conexa.db");

            let conn = db::init_db(&db_path)
                .expect("Error al inicializar la base de datos");

            app.manage(AppState {
                db: Mutex::new(conn),
                session: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Adhesiones de débito
            commands::adhesiones::get_adhesiones,
            commands::adhesiones::get_adhesion,
            commands::adhesiones::create_adhesion,
            commands::adhesiones::update_adhesion,
            commands::adhesiones::toggle_adhesion_activa,
            commands::adhesiones::delete_adhesion,
            // Auth
            commands::auth::login,
            commands::auth::logout,
            commands::auth::get_current_user,
            commands::auth::get_usuarios,
            commands::auth::get_usuario,
            commands::auth::create_usuario,
            commands::auth::update_usuario,
            commands::auth::toggle_usuario_activo,
            // Clientes
            commands::clientes::get_clientes,
            commands::clientes::get_cliente,
            commands::clientes::create_cliente,
            commands::clientes::update_cliente,
            commands::clientes::toggle_cliente_activo,
            commands::clientes::delete_cliente,
            // Clientes + Tarjetas (vista unificada)
            commands::clientes_tarjetas::get_clientes_tarjetas,
            commands::clientes_tarjetas::importar_clientes,
            commands::clientes_tarjetas::generar_template_importacion_clientes,
            // Productos
            commands::productos::get_productos,
            commands::productos::get_producto,
            commands::productos::create_producto,
            commands::productos::update_producto,
            commands::productos::delete_producto,
            // Sellos
            commands::sellos::get_sellos,
            commands::sellos::get_sello,
            commands::sellos::create_sello,
            commands::sellos::update_sello,
            commands::sellos::delete_sello,
            // Tarjetas
            commands::tarjetas::get_tarjetas,
            commands::tarjetas::get_tarjeta,
            commands::tarjetas::create_tarjeta,
            commands::tarjetas::update_tarjeta,
            commands::tarjetas::toggle_tarjeta_activa,
            commands::tarjetas::delete_tarjeta,
            // Contratos
            commands::contratos::get_contratos,
            commands::contratos::get_contrato,
            commands::contratos::get_contrato_lineas,
            commands::contratos::get_contrato_debitos,
            commands::contratos::create_contrato,
            commands::contratos::update_contrato,
            commands::contratos::create_contrato_completo,
            commands::contratos::update_contrato_completo,
            commands::contratos::toggle_contrato_activo,
            // Generación de archivos
            commands::generacion::get_resumen_debitos_por_sello,
            commands::generacion::generar_excel_odoo,
            commands::generacion::exportar_excel_odoo,
            // Débitos
            commands::debitos::get_debitos,
            commands::debitos::anular_debito,
            // Archivos de envío (historial de batches)
            commands::archivos::get_archivos_envio,
            commands::archivos::generar_archivo_envio,
            commands::archivos::exportar_excel,
            commands::archivos::marcar_enviado,
            // Utilidades
            commands::utils::abrir_path,
        ])
        .run(tauri::generate_context!())
        .expect("Error al ejecutar la aplicación Tauri");
}
