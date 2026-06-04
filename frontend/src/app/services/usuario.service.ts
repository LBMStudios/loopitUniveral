import { Injectable, signal, computed } from '@angular/core';
import { from, Observable } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Usuario } from '../models/usuario';

interface UsuarioState {
  usuarios: Usuario[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class UsuarioService {
  #state = signal<UsuarioState>({
    usuarios: [],
    loading: false,
    error: null,
  });

  usuarios = computed(() => this.#state().usuarios);
  loading = computed(() => this.#state().loading);
  error = computed(() => this.#state().error);

  async loadUsuarios(): Promise<void> {
    this.#state.update((s) => ({ ...s, loading: true, error: null }));
    try {
      const usuarios = await tauriInvoke<Usuario[]>('get_usuarios');
      this.#state.update((s) => ({ ...s, usuarios, loading: false }));
    } catch (err: unknown) {
      this.#state.update((s) => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number): Observable<Usuario> {
    return from(tauriInvoke<Usuario>('get_usuario', { id }));
  }

  create(data: { Username: string; Password: string; NombreCompleto: string }): Observable<Usuario> {
    return from(tauriInvoke<Usuario>('create_usuario', { payload: data }));
  }

  update(id: number, data: { NombreCompleto: string; Password?: string }): Observable<Usuario> {
    return from(tauriInvoke<Usuario>('update_usuario', { id, payload: data }));
  }

  setActivo(id: number, activo: boolean): Observable<Usuario> {
    return from(tauriInvoke<Usuario>('toggle_usuario_activo', { id, activo }));
  }
}
