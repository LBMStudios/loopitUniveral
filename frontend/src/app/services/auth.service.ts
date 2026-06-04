/**
 * auth.service.ts — Adaptado para Tauri
 *
 * ANTES: POST /api/auth/login → JWT almacenado en localStorage
 * AHORA: invoke('login')      → sesión en memoria en Rust (AppState.session)
 *
 * No hay token. La sesión vive mientras la app está abierta.
 * Al iniciar, se llama get_current_user para verificar si ya hay sesión.
 */
import { Injectable, signal, computed, inject } from '@angular/core';
import { Router } from '@angular/router';
import { tauriInvoke } from '../core/invoke';

export interface SessionUser {
  IdUsuario: number;
  Username: string;
  NombreCompleto: string;
}

export interface LoginRequest {
  Username: string;
  Password: string;
}

@Injectable({ providedIn: 'root' })
export class AuthService {
  private router = inject(Router);

  #user = signal<SessionUser | null>(null);
  #loading = signal(false);

  user = computed(() => this.#user());
  loading = computed(() => this.#loading());
  isAuthenticated = computed(() => this.#user() !== null);

  async login(credentials: LoginRequest): Promise<void> {
    this.#loading.set(true);
    try {
      const user = await tauriInvoke<SessionUser>('login', {
        payload: credentials,
      });
      this.#user.set(user);
      this.router.navigateByUrl('/home');
    } finally {
      this.#loading.set(false);
    }
  }

  async logout(): Promise<void> {
    await tauriInvoke('logout');
    this.#user.set(null);
    this.router.navigateByUrl('/login');
  }

  getToken(): boolean {
    return this.isAuthenticated();
  }

  /**
   * Verifica si hay sesión activa en Rust.
   * Se llama en el guard de rutas al iniciar la app.
   */
  async checkAuth(): Promise<boolean> {
    try {
      const user = await tauriInvoke<SessionUser>('get_current_user');
      this.#user.set(user);
      return true;
    } catch {
      this.#user.set(null);
      return false;
    }
  }
}
