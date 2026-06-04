export interface LoginRequest {
  username: string;
  password: string;
}

export interface AuthUser {
  IdUsuario: number;
  Username: string;
  NombreCompleto: string;
  Activo: boolean;
  FechaCreacion: string;
}

export interface LoginResponse {
  token: string;
  user: AuthUser;
}
