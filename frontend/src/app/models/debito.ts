export type EstadoDebito = 'Pendiente' | 'Enviado' | 'Debitado' | 'Rechazado' | 'Anulado';
export type Moneda = 'USD' | 'UYU';

export interface Debito {
  IdDebito: number;
  IdContrato: number;
  Monto: number;
  Moneda: Moneda;
  AnioMes: string;
  NumeroCuota: number;
  CuotasTotales: number;
  Estado: EstadoDebito;
  IdArchivoEnvio?: number | null;
  FechaCreacion: string;
  FechaAnulacion?: string | null;
  ClienteNombre?: string;
  Ultimos4Digitos?: string;
  SelloNombre?: string;
}

export const ESTADOS_DEBITO: { value: EstadoDebito; label: string; color: string }[] = [
  { value: 'Pendiente', label: 'Pendiente', color: '#ffc107' },
  { value: 'Enviado', label: 'Enviado', color: '#198754' },
  { value: 'Debitado', label: 'Debitado', color: '#20c997' },
  { value: 'Rechazado', label: 'Rechazado', color: '#dc3545' },
  { value: 'Anulado', label: 'Anulado', color: '#adb5bd' },
];

export const MONEDAS: { value: Moneda; label: string }[] = [
  { value: 'USD', label: 'USD' },
  { value: 'UYU', label: 'UYU' },
];

export function puedeAnular(estado: EstadoDebito): boolean {
  return estado === 'Pendiente';
}
