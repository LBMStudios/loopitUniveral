/// Fila plana del JOIN Clientes ⟕ Tarjetas ⟕ Sellos.
/// Coincide con el struct `ClienteTarjetaRow` del backend Rust.
export interface ClienteTarjetaRow {
  // Datos del cliente
  IdCliente: number;
  NombreRazonSocial: string;
  TipoDocumento: string;
  NumeroDocumento?: string;
  Email: string;
  Telefono?: string;
  ClienteActivo: boolean;

  // Datos de la tarjeta (null si el cliente no tiene tarjetas)
  IdTarjeta?: number;
  Ultimos4Digitos?: string;
  IdSello?: number;
  SelloNombre?: string;
  FechaVencimiento?: string;
  TarjetaActiva?: boolean;
  NumeroAdhesion?: string;

  // Cantidad de adhesiones activas (para indicador visual en la lista)
  CantAdhesiones: number;
}
