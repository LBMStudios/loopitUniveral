export interface ContratoLinea {
  IdContratoLinea?: number;
  IdContrato?: number;
  Voucher: string;
  IdProducto: number;
  Importe: number;
}

export interface Contrato {
  IdContrato?: number;
  IdCliente: number;
  IdTarjeta: number;
  Monto: number;
  Moneda: 'USD' | 'UYU';
  VigenciaDesde: string;
  VigenciaHasta?: string;
  CantidadCuotas: number;
  Activo: boolean;
  NroSocio?: string;
  Comentario?: string;
  MultiVoucher: boolean;
  Vendedora?: string;
}

export interface CreateContrato {
  IdCliente: number;
  IdTarjeta: number;
  Lineas: ContratoLinea[];
  Moneda: 'USD' | 'UYU';
  VigenciaDesde: string;
  CantidadCuotas: number;
  Activo: boolean;
  NroSocio?: string;
  Comentario?: string;
  MultiVoucher: boolean;
  Vendedora?: string;
}

export interface UpdateContrato {
  IdCliente: number;
  IdTarjeta: number;
  Lineas: ContratoLinea[];
  Moneda: 'USD' | 'UYU';
  VigenciaDesde: string;
  Activo: boolean;
  NroSocio?: string;
  Comentario?: string;
  MultiVoucher: boolean;
  Vendedora?: string;
}

export interface CreateContratoCompleto {
  NombreRazonSocial: string;
  TipoDocumento: 'CI' | 'RUT' | 'Otro';
  NumeroDocumento: string;
  Email: string;
  Telefono?: string;
  Ultimos4Digitos: string;
  IdSello: number;
  FechaVencimiento: string;
  Lineas: ContratoLinea[];
  Moneda: 'USD' | 'UYU';
  VigenciaDesde: string;
  CantidadCuotas: number;
  Activo: boolean;
  NroSocio?: string;
  Comentario?: string;
  MultiVoucher: boolean;
  Vendedora?: string;
}

export interface UpdateContratoCompleto {
  NombreRazonSocial: string;
  TipoDocumento: 'CI' | 'RUT' | 'Otro';
  NumeroDocumento: string;
  Email: string;
  Telefono?: string;
  Ultimos4Digitos: string;
  IdSello: number;
  FechaVencimiento: string;
  Lineas: ContratoLinea[];
  Moneda: 'USD' | 'UYU';
  VigenciaDesde: string;
  Activo: boolean;
  NroSocio?: string;
  Comentario?: string;
  MultiVoucher: boolean;
  Vendedora?: string;
}
