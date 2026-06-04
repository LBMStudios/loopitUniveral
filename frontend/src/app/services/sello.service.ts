/**
 * sello.service.ts — Adaptado para Tauri
 */
import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Sello } from '../models/sello';

interface SelloState {
  sellos: Sello[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class SelloService {
  #state = signal<SelloState>({ sellos: [], loading: false, error: null });

  sellos = computed(() => this.#state().sellos);
  loading = computed(() => this.#state().loading);
  error = computed(() => this.#state().error);

  async loadSellos(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const sellos = await tauriInvoke<Sello[]>('get_sellos');
      this.#state.update(s => ({ ...s, sellos, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number) {
    return from(tauriInvoke<Sello>('get_sello', { id }));
  }

  create(data: Omit<Sello, 'IdSello'>) {
    return from(tauriInvoke<{ id: number }>('create_sello', { payload: data }));
  }

  update(id: number, data: Omit<Sello, 'IdSello'>) {
    return from(tauriInvoke<Sello>('update_sello', { id, payload: data }));
  }

  delete(id: number) {
    return from(tauriInvoke<void>('delete_sello', { id }));
  }
}
