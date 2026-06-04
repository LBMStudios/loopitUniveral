/**
 * contrato.service.ts — Adaptado para Tauri
 *
 * ANTES: HttpClient + Observable  (http.get/post/put/patch)
 * AHORA: tauriInvoke + Promise    (invoke('command', payload))
 *
 * El estado reactivo (signal + computed) se mantiene idéntico al original.
 */
import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import {
  Contrato,
  ContratoLinea,
  CreateContrato,
  UpdateContrato,
  CreateContratoCompleto,
  UpdateContratoCompleto,
} from '../models/contrato';
import { Debito } from '../models/debito';

interface ContratoState {
  contratos: Contrato[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ContratoService {
  #state = signal<ContratoState>({ contratos: [], loading: false, error: null });

  contratos = computed(() => this.#state().contratos);
  loading   = computed(() => this.#state().loading);
  error     = computed(() => this.#state().error);

  /** Reemplaza: GET /api/contratos */
  async loadContratos(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const contratos = await tauriInvoke<Contrato[]>('get_contratos');
      this.#state.update(s => ({ ...s, contratos, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  /** Reemplaza: GET /api/contratos/:id */
  getById(id: number) {
    return from(tauriInvoke<Contrato>('get_contrato', { id }));
  }

  /** Reemplaza: GET /api/contratos/:id/debitos */
  getDebitos(id: number) {
    return from(tauriInvoke<Debito[]>('get_contrato_debitos', { id }));
  }

  /** Reemplaza: GET /api/contratos/:id/lineas */
  getLineas(id: number) {
    return from(tauriInvoke<ContratoLinea[]>('get_contrato_lineas', { id }));
  }

  /** Reemplaza: POST /api/contratos */
  create(data: CreateContrato) {
    return from(tauriInvoke('create_contrato', { payload: data }));
  }

  /** Reemplaza: PUT /api/contratos/:id */
  update(id: number, data: UpdateContrato) {
    return from(tauriInvoke('update_contrato', { id, payload: data }));
  }

  /** Reemplaza: POST /api/contratos/completo */
  createCompleto(data: CreateContratoCompleto) {
    return from(tauriInvoke('create_contrato_completo', { payload: data }));
  }

  /** Reemplaza: PUT /api/contratos/:id/completo */
  updateCompleto(id: number, data: UpdateContratoCompleto) {
    return from(tauriInvoke('update_contrato_completo', { id, payload: data }));
  }

  /** Reemplaza: PATCH /api/contratos/:id/activo */
  setActivo(id: number, activo: boolean) {
    return from(tauriInvoke('toggle_contrato_activo', { id, activo }));
  }
}
