export interface ArchivoEnvio {
  IdArchivoEnvio: number;
  IdSello: number | null;
  AnioMes: string;
  FechaGeneracion: string;
  NombreArchivo: string;
  CantidadDebitos: number;
  MontoTotal: number;
  SelloNombre: string | null;
  Tipo: 'PROCESADORA' | 'ODOO';
  Estado: 'GENERADO' | 'ENVIADO';
  FechaEnvio: string | null;
}

export interface GenerarEnvioRequest {
  anio: number;
  mes: number;
  idSello: number;
}

export interface GenerarEnvioResponse {
  IdArchivoEnvio: number;
  CantidadDebitos: number;
  MontoTotal: number;
  NombreArchivo: string;
}
