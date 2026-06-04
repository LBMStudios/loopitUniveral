import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Tarjeta, CreateTarjetaPayload, UpdateTarjetaPayload } from '../models/tarjeta';

interface TarjetaState {
  tarjetas: Tarjeta[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class TarjetaService {
  #state = signal<TarjetaState>({ tarjetas: [], loading: false, error: null });

  tarjetas = computed(() => this.#state().tarjetas);
  loading  = computed(() => this.#state().loading);
  error    = computed(() => this.#state().error);

  async loadTarjetas(idCliente?: number): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const tarjetas = await tauriInvoke<Tarjeta[]>('get_tarjetas', { idCliente });
      this.#state.update(s => ({ ...s, tarjetas, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number) {
    return from(tauriInvoke<Tarjeta>('get_tarjeta', { id }));
  }

  create(payload: CreateTarjetaPayload) {
    return from(tauriInvoke<Tarjeta>('create_tarjeta', { payload }));
  }

  update(id: number, payload: UpdateTarjetaPayload) {
    return from(tauriInvoke<Tarjeta>('update_tarjeta', { id, payload }));
  }

  setActiva(id: number, activa: boolean) {
    return from(tauriInvoke<Tarjeta>('toggle_tarjeta_activa', { id, activa }));
  }

  delete(id: number) {
    return from(tauriInvoke<void>('delete_tarjeta', { id }));
  }
}
