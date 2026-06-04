import { Injectable, signal, computed } from '@angular/core';
import { save } from '@tauri-apps/plugin-dialog';
import { writeFile } from '@tauri-apps/plugin-fs';
import { tauriInvoke } from '../core/invoke';
import { ResumeDebitoSello } from '../models/resumen-debito-sello';

interface GeneracionState {
  resumenes: ResumeDebitoSello[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class GeneracionArchivosService {
  #state = signal<GeneracionState>({ resumenes: [], loading: false, error: null });

  resumenes = computed(() => this.#state().resumenes);
  loading   = computed(() => this.#state().loading);
  error     = computed(() => this.#state().error);

  async loadResumenes(periodo: string): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const resumenes = await tauriInvoke<ResumeDebitoSello[]>(
        'get_resumen_debitos_por_sello',
        { periodo },
      );
      this.#state.update(s => ({ ...s, resumenes, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  /**
   * Genera el batch Odoo para el período dado (formato "YYYY-MM"):
   *   1. Llama al backend → crea el batch, vincula débitos, retorna base64.
   *   2. Abre diálogo de guardado.
   *   3. Si el usuario confirma: escribe el archivo y retorna la ruta.
   *   4. Si cancela: el batch ya fue creado; retorna null.
   *
   * En ambos casos el batch queda registrado en Envíos y puede re-descargarse desde allí.
   */
  async generarExcelOdoo(periodo: string): Promise<string | null> {
    const base64 = await tauriInvoke<string>('generar_excel_odoo', { periodo });

    const path = await save({
      defaultPath: `facturacion_odoo_${periodo}.xlsx`,
      filters: [{ name: 'Excel', extensions: ['xlsx'] }],
    });
    if (!path) return null;

    const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
    await writeFile(path, bytes);
    return path;
  }
}
