export type EstadoAdhesion = 'Activa' | 'Inactiva';

export interface AdhesionDebito {
  IdAdhesion: number;
  IdCliente: number;
  NumeroAdhesion: string;
  IdTarjeta?: number;
  IdSello: number;
  SelloNombre: string;
  Estado: EstadoAdhesion;
  FechaAlta: string;
}

export interface CreateAdhesionPayload {
  IdCliente: number;
  NumeroAdhesion: string;
  IdTarjeta?: number;
  IdSello: number;
}

export interface UpdateAdhesionPayload {
  NumeroAdhesion: string;
  IdTarjeta?: number;
  IdSello: number;
}
