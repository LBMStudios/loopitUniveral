import { Injectable, signal } from '@angular/core';

export interface ToastAction {
  label: string;
  click: () => void;
}

export interface ToastConfig {
  id?: number;
  message: string;
  type: 'success' | 'error' | 'info' | 'warning';
  duration?: number;
  actions?: ToastAction[];
}

@Injectable({ providedIn: 'root' })
export class ToastService {
  toasts = signal<ToastConfig[]>([]);
  private nextId = 0;

  show(config: Omit<ToastConfig, 'id'> | ToastConfig): void {
    const id = this.nextId++;
    const duration = config.duration ?? 5000;
    const toast: ToastConfig = {
      ...config,
      id,
    };

    this.toasts.update(current => [...current, toast]);

    if (duration > 0) {
      setTimeout(() => {
        this.remove(id);
      }, duration);
    }
  }

  remove(id: number): void {
    this.toasts.update(current => current.filter(t => t.id !== id));
  }

  success(message: string): void {
    this.show({ message, type: 'success' });
  }

  error(message: string): void {
    this.show({ message, type: 'error' });
  }

  runAction(id: number, action: ToastAction): void {
    action.click();
    this.remove(id);
  }
}
