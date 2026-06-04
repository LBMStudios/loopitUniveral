/**
 * debito.service.ts — Adaptado para Tauri
 *
 * ANTES: GET /api/debitos?estado=...&idContrato=...
 * AHORA: invoke('get_debitos', { filters: { Estado, IdContrato, ... } })
 */
import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Debito, EstadoDebito } from '../models/debito';

interface DebitoState {
  debitos: Debito[];
  loading: boolean;
  error: string | null;
}

export interface DebitoFilters {
  Estado?: EstadoDebito;
  IdContrato?: number;
  AnioMes?: string;
  IdArchivoEnvio?: number;
}

@Injectable({ providedIn: 'root' })
export class DebitoService {
  #state = signal<DebitoState>({ debitos: [], loading: false, error: null });

  debitos = computed(() => this.#state().debitos);
  loading = computed(() => this.#state().loading);
  error   = computed(() => this.#state().error);

  /** Reemplaza: GET /api/debitos (con filtros opcionales) */
  async loadDebitos(filters?: DebitoFilters): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const debitos = await tauriInvoke<Debito[]>('get_debitos', { filters });
      this.#state.update(s => ({ ...s, debitos, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  /** Reemplaza: POST /api/debitos/:id/anular */
  anular(id: number) {
    return from(tauriInvoke<Debito>('anular_debito', { id }));
  }
}
