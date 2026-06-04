export interface Tarjeta {
  IdTarjeta?: number;
  IdCliente: number;
  Ultimos4Digitos: string;
  IdSello: number;
  FechaVencimiento: string;
  Activa: boolean;
  SelloNombre?: string;
}

/** Payload para crear una tarjeta. El backend valida, cifra y deriva Ultimos4Digitos. */
export interface CreateTarjetaPayload {
  IdCliente: number;
  NumeroTarjeta: string;
  IdSello: number;
  FechaVencimiento: string;
  Activa: boolean;
}

/** Payload para editar una tarjeta. NumeroTarjeta es opcional: si se omite conserva el PAN. */
export interface UpdateTarjetaPayload {
  IdCliente: number;
  NumeroTarjeta?: string;
  IdSello: number;
  FechaVencimiento: string;
  Activa: boolean;
}
