import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import {
  AdhesionDebito,
  CreateAdhesionPayload,
  UpdateAdhesionPayload,
} from '../models/adhesion-debito';

interface AdhesionState {
  adhesiones: AdhesionDebito[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class AdhesionService {
  #state = signal<AdhesionState>({ adhesiones: [], loading: false, error: null });

  adhesiones = computed(() => this.#state().adhesiones);
  loading    = computed(() => this.#state().loading);
  error      = computed(() => this.#state().error);

  async loadAdhesiones(idCliente?: number): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const adhesiones = await tauriInvoke<AdhesionDebito[]>('get_adhesiones', { idCliente });
      this.#state.update(s => ({ ...s, adhesiones, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number) {
    return from(tauriInvoke<AdhesionDebito>('get_adhesion', { id }));
  }

  create(payload: CreateAdhesionPayload) {
    return from(tauriInvoke<AdhesionDebito>('create_adhesion', { payload }));
  }

  update(id: number, payload: UpdateAdhesionPayload) {
    return from(tauriInvoke<AdhesionDebito>('update_adhesion', { id, payload }));
  }

  setActiva(id: number, activa: boolean) {
    return from(tauriInvoke<AdhesionDebito>('toggle_adhesion_activa', { id, activa }));
  }

  delete(id: number) {
    return from(tauriInvoke<void>('delete_adhesion', { id }));
  }
}
