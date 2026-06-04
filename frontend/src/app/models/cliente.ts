export type TipoDocumento = 'CI' | 'RUT' | 'Otro';

export interface Cliente {
  IdCliente?: number;
  NombreRazonSocial: string;
  TipoDocumento: TipoDocumento;
  NumeroDocumento?: string;
  Email: string;
  Telefono?: string;
  Activo: boolean;
}
