import { Injectable, signal, computed } from '@angular/core';
import { from } from 'rxjs';
import { tauriInvoke } from '../core/invoke';
import { Product } from '../models/product';

interface ProductState {
  products: Product[];
  loading: boolean;
  error: string | null;
}

@Injectable({ providedIn: 'root' })
export class ProductService {
  #state = signal<ProductState>({ products: [], loading: false, error: null });

  products = computed(() => this.#state().products);
  loading  = computed(() => this.#state().loading);
  error    = computed(() => this.#state().error);

  async loadProducts(): Promise<void> {
    this.#state.update(s => ({ ...s, loading: true, error: null }));
    try {
      const products = await tauriInvoke<Product[]>('get_productos');
      this.#state.update(s => ({ ...s, products, loading: false }));
    } catch (err: unknown) {
      this.#state.update(s => ({ ...s, error: String(err), loading: false }));
    }
  }

  getById(id: number) {
    return from(tauriInvoke<Product>('get_producto', { id }));
  }

  addProduct(payload: Omit<Product, 'IdProducto'>) {
    return from(tauriInvoke<Product>('create_producto', { payload }));
  }

  update(id: number, payload: Omit<Product, 'IdProducto'>) {
    return from(tauriInvoke<Product>('update_producto', { id, payload }));
  }

  delete(id: number) {
    return from(tauriInvoke<void>('delete_producto', { id }));
  }
}
