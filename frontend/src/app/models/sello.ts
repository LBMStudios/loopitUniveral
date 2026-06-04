export interface Sello {
  IdSello:     number;
  Nombre:      string;
  CodPesos?:    string | null;
  CodDolares?:  string | null;
  CodEmpresa?:  string | null;
  CodSucursal?: string | null;
  DiaCorte?:    number | null;
  DiaEnvioTxt?: number | null;
}
