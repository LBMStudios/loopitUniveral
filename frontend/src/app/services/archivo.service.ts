import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { save } from '@tauri-apps/plugin-dialog';
import { writeFile } from '@tauri-apps/plugin-fs';
import { tauriInvoke } from '../core/invoke';
import { ArchivoEnvio, GenerarEnvioRequest, GenerarEnvioResponse } from '../models/archivo';

interface ArchivoEnvioState {
  archivos: ArchivoEnvio[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ArchivoService {
  #state = signal<ArchivoEnvioState>({ archivos: [], loading: false, error: null });

  archivos = computed(() => this.#state().archivos);
  loading  = computed(() => this.#state().loading);
  error    = computed(() => this.#state().error);

  async loadArchivos(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const archivos = await tauriInvoke<ArchivoEnvio[]>('get_archivos_envio');
      this.#state.update(s => ({ ...s, archivos, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  /** Genera un batch de PROCESADORA. Llamado desde la pantalla de Generación. */
  generar(data: GenerarEnvioRequest) {
    return from(tauriInvoke<GenerarEnvioResponse>('generar_archivo_envio', { payload: data }));
  }

  /** Marca un batch como enviado (Estado → ENVIADO). */
  async marcarEnviado(id: number): Promise<void> {
    await tauriInvoke('marcar_enviado', { idArchivo: id });
  }

  /**
   * Descarga el Excel de un batch de PROCESADORA abriendo el diálogo de guardado.
   * Retorna la ruta guardada, o null si el usuario canceló.
   */
  async descargarExcel(id: number, nombreArchivo = `envio_${id}.xlsx`): Promise<string | null> {
    const path = await save({
      defaultPath: nombreArchivo,
      filters: [{ name: 'Excel', extensions: ['xlsx'] }],
    });
    if (!path) return null;

    const base64 = await tauriInvoke<string>('exportar_excel', { idArchivo: id });
    const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    await writeFile(path, bytes);
    return path;
  }

  /**
   * Re-descarga el Excel de un batch de ODOO abriendo el diálogo de guardado.
   * Retorna la ruta guardada, o null si el usuario canceló.
   */
  async descargarExcelOdoo(id: number, nombreArchivo = `facturacion_odoo_${id}.xlsx`): Promise<string | null> {
    const path = await save({
      defaultPath: nombreArchivo,
      filters: [{ name: 'Excel', extensions: ['xlsx'] }],
    });
    if (!path) return null;

    const base64 = await tauriInvoke<string>('exportar_excel_odoo', { idArchivo: id });
    const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    await writeFile(path, bytes);
    return path;
  }
}
