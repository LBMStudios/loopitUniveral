import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Cliente } from '../models/cliente';

interface ClienteState {
  clientes: Cliente[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ClienteService {
  #state = signal<ClienteState>({ clientes: [], loading: false, error: null });

  clientes = computed(() => this.#state().clientes);
  loading  = computed(() => this.#state().loading);
  error    = computed(() => this.#state().error);

  async loadClientes(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const clientes = await tauriInvoke<Cliente[]>('get_clientes');
      this.#state.update(s => ({ ...s, clientes, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number) {
    return from(tauriInvoke<Cliente>('get_cliente', { id }));
  }

  create(payload: Omit<Cliente, 'IdCliente'>) {
    return from(tauriInvoke<Cliente>('create_cliente', { payload }));
  }

  update(id: number, payload: Omit<Cliente, 'IdCliente'>) {
    return from(tauriInvoke<Cliente>('update_cliente', { id, payload }));
  }

  setActivo(id: number, activo: boolean) {
    return from(tauriInvoke<Cliente>('toggle_cliente_activo', { id, activo }));
  }

  delete(id: number) {
    return from(tauriInvoke<void>('delete_cliente', { id }));
  }
}
