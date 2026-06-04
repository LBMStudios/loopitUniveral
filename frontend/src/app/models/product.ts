// This interface must be kept in sync with the backend's Product model
export interface Product {
  IdProducto?: number; // Optional because it's not present on creation
  NombreProducto: string;
  Moneda: 'USD' | 'UYU';
  FacturaConIVA: boolean;
}
