/**
 * core/invoke.ts
 *
 * Wrapper delgado sobre @tauri-apps/api/core para centralizar el manejo de errores.
 * Todos los services deben importar `tauriInvoke` desde aquí en lugar de importar
 * `invoke` directamente.
 *
 * Diferencia arquitectónica clave:
 *   ANTES: this.http.get<T>('/api/...')  → Observable<T>
 *   AHORA: tauriInvoke<T>('command', payload) → Promise<T>
 */
import { invoke } from '@tauri-apps/api/core';

/**
 * Llama a un Tauri command y devuelve una Promise tipada.
 * Los errores de Rust se propagan como strings (AppError serializado).
 */
export async function tauriInvoke<T>(
  command: string,
  payload?: Record<string, unknown>
): Promise<T> {
  return invoke<T>(command, payload);
}
