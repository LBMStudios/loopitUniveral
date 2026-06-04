import { Injectable, signal, computed } from '@angular/core';
import { tauriInvoke } from '../core/invoke';
import { ArchivoEnvio } from '../models/archivo';

interface ReporteState {
  envios: ArchivoEnvio[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ReporteService {
  #state = signal<ReporteState>({ envios: [], loading: false, error: null });

  envios = computed(() => this.#state().envios);
  loading = computed(() => this.#state().loading);
  error = computed(() => this.#state().error);

  async loadEnviosParaReporte(): Promise<void> {
    this.#state.update((s) => ({ ...s, loading: true, error: null }));
    try {
      const todos = await tauriInvoke<ArchivoEnvio[]>('get_archivos_envio');
      const envios = todos.filter(e => e.Tipo === 'PROCESADORA');
      this.#state.update((s) => ({ ...s, envios, loading: false }));
    } catch (err: unknown) {
      this.#state.update((s) => ({ ...s, error: String(err), loading: false }));
    }
  }

  async descargarExcel(idArchivoEnvio: number): Promise<void> {
    const base64 = await tauriInvoke<string>('exportar_excel', { idArchivo: idArchivoEnvio });

    const byteChars = atob(base64);
    const byteArray = new Uint8Array(byteChars.length);
    for (let i = 0; i < byteChars.length; i++) {
      byteArray[i] = byteChars.charCodeAt(i);
    }
    const blob = new Blob([byteArray], {
      type: 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    });

    const downloadUrl = window.URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = downloadUrl;
    link.download = `envio_${idArchivoEnvio}.xlsx`;
    link.click();
    window.URL.revokeObjectURL(downloadUrl);
  }
}
