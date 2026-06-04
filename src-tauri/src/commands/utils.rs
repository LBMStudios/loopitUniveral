/// Abre un archivo o carpeta con la aplicación por defecto del sistema.
/// Funciona para ambos casos: abrir el archivo (ej. Excel) o abrir la carpeta en el explorador.
#[tauri::command]
pub fn abrir_path(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Error al abrir: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Error al abrir: {e}"))?;
    }
    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Error al abrir: {e}"))?;
    }
    Ok(())
}
