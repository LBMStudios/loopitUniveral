import { Injectable, signal, computed } from '@angular/core';
import { tauriInvoke } from '../core/invoke';
import { ClienteTarjetaRow } from '../models/cliente-tarjeta';

interface State {
  rows: ClienteTarjetaRow[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ClientesTarjetasService {
  #state = signal<State>({ rows: [], loading: false, error: null });

  rows    = computed(() => this.#state().rows);
  loading = computed(() => this.#state().loading);
  error   = computed(() => this.#state().error);

  async load(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const rows = await tauriInvoke<ClienteTarjetaRow[]>('get_clientes_tarjetas');
      this.#state.update(s => ({ ...s, rows, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }
}
