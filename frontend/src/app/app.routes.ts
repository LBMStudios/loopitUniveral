import { Routes } from '@angular/router';
import { authGuard } from './guards/auth.guard';

export const routes: Routes = [
  {
    path: '',
    redirectTo: 'home',
    pathMatch: 'full',
  },
  {
    path: 'home',
    loadComponent: () => import('./features/home/home.component').then((c) => c.HomeComponent),
    canActivate: [authGuard],
  },
  {
    path: 'login',
    loadComponent: () => import('./features/login/login.component').then((c) => c.LoginComponent),
  },
  {
    path: 'reportes',
    loadComponent: () =>
      import('./features/reportes/reportes-list.component').then((c) => c.ReportesListComponent),
    canActivate: [authGuard],
  },
  {
    path: 'products',
    loadComponent: () =>
      import('./features/product/product-list.component').then((c) => c.ProductListComponent),
    canActivate: [authGuard],
  },
  {
    path: 'products/create',
    loadComponent: () =>
      import('./features/product/product-create.component').then((c) => c.ProductCreateComponent),
    canActivate: [authGuard],
  },
  {
    path: 'products/edit/:id',
    loadComponent: () =>
      import('./features/product/product-edit.component').then((c) => c.ProductEditComponent),
    canActivate: [authGuard],
  },
  {
    path: 'products/delete/:id',
    loadComponent: () =>
      import('./features/product/product-delete.component').then((c) => c.ProductDeleteComponent),
    canActivate: [authGuard],
  },
  {
    path: 'sellos',
    loadComponent: () => import('./features/sello/sello-list.component').then((c) => c.SelloListComponent),
    canActivate: [authGuard],
  },
  {
    path: 'sellos/create',
    loadComponent: () => import('./features/sello/sello-create.component').then((c) => c.SelloCreateComponent),
    canActivate: [authGuard],
  },
  {
    path: 'sellos/edit/:id',
    loadComponent: () => import('./features/sello/sello-edit.component').then((c) => c.SelloEditComponent),
    canActivate: [authGuard],
  },
  {
    path: 'sellos/delete/:id',
    loadComponent: () => import('./features/sello/sello-delete.component').then((c) => c.SelloDeleteComponent),
    canActivate: [authGuard],
  },
  // Clientes + Tarjetas (vista unificada)
  { path: 'clientes-tarjetas', loadComponent: () => import('./features/clientes-tarjetas/clientes-tarjetas-list.component').then((c) => c.ClientesTarjetasListComponent), canActivate: [authGuard] },
  // Adhesiones (por cliente, accedido desde clientes-tarjetas)
  { path: 'adhesiones', loadComponent: () => import('./features/adhesion/adhesion-list.component').then((c) => c.AdhesionListComponent), canActivate: [authGuard] },
  // Clientes (CRUD)
  { path: 'clientes/create', loadComponent: () => import('./features/cliente/cliente-create.component').then((c) => c.ClienteCreateComponent), canActivate: [authGuard] },
  { path: 'clientes/edit/:id', loadComponent: () => import('./features/cliente/cliente-edit.component').then((c) => c.ClienteEditComponent), canActivate: [authGuard] },
  { path: 'clientes/disable/:id', loadComponent: () => import('./features/cliente/cliente-disable.component').then((c) => c.ClienteDisableComponent), canActivate: [authGuard] },
  { path: 'clientes/enable/:id', loadComponent: () => import('./features/cliente/cliente-disable.component').then((c) => c.ClienteDisableComponent), canActivate: [authGuard] },
  // Tarjetas
  { path: 'tarjetas', loadComponent: () => import('./features/tarjeta/tarjeta-list.component').then((c) => c.TarjetaListComponent), canActivate: [authGuard] },
  { path: 'tarjetas/create', loadComponent: () => import('./features/tarjeta/tarjeta-create.component').then((c) => c.TarjetaCreateComponent), canActivate: [authGuard] },
  { path: 'tarjetas/edit/:id', loadComponent: () => import('./features/tarjeta/tarjeta-edit.component').then((c) => c.TarjetaEditComponent), canActivate: [authGuard] },
  { path: 'tarjetas/disable/:id', loadComponent: () => import('./features/tarjeta/tarjeta-disable.component').then((c) => c.TarjetaDisableComponent), canActivate: [authGuard] },
  { path: 'tarjetas/enable/:id', loadComponent: () => import('./features/tarjeta/tarjeta-disable.component').then((c) => c.TarjetaDisableComponent), canActivate: [authGuard] },
  // Contratos
  { path: 'contratos', loadComponent: () => import('./features/contrato/contrato-list.component').then((c) => c.ContratoListComponent), canActivate: [authGuard] },
  { path: 'contratos/create', loadComponent: () => import('./features/contrato/contrato-create.component').then((c) => c.ContratoCreateComponent), canActivate: [authGuard] },
  { path: 'contratos/edit/:id', loadComponent: () => import('./features/contrato/contrato-edit.component').then((c) => c.ContratoEditComponent), canActivate: [authGuard] },
  { path: 'contratos/disable/:id', loadComponent: () => import('./features/contrato/contrato-disable.component').then((c) => c.ContratoDisableComponent), canActivate: [authGuard] },
  { path: 'contratos/enable/:id', loadComponent: () => import('./features/contrato/contrato-disable.component').then((c) => c.ContratoDisableComponent), canActivate: [authGuard] },
  // Débitos
  { path: 'debitos', loadComponent: () => import('./features/debito/debito-list.component').then((c) => c.DebitoListComponent), canActivate: [authGuard] },
  // Envíos (historial de batches generados — solo lectura, sin creación manual)
  { path: 'archivos', loadComponent: () => import('./features/archivo/archivo-list.component').then((c) => c.ArchivoListComponent), canActivate: [authGuard] },
  // Generación de archivos
  { path: 'generacion-archivos', loadComponent: () => import('./features/generacion-archivos/generacion-archivos.component').then((c) => c.GeneracionArchivosComponent), canActivate: [authGuard] },
  // Usuarios
  { path: 'usuarios', loadComponent: () => import('./features/usuario/usuario-list.component').then((c) => c.UsuarioListComponent), canActivate: [authGuard] },
  { path: 'usuarios/create', loadComponent: () => import('./features/usuario/usuario-create.component').then((c) => c.UsuarioCreateComponent), canActivate: [authGuard] },
  { path: 'usuarios/edit/:id', loadComponent: () => import('./features/usuario/usuario-edit.component').then((c) => c.UsuarioEditComponent), canActivate: [authGuard] },
  { path: 'usuarios/disable/:id', loadComponent: () => import('./features/usuario/usuario-disable.component').then((c) => c.UsuarioDisableComponent), canActivate: [authGuard] },
  { path: 'usuarios/enable/:id', loadComponent: () => import('./features/usuario/usuario-disable.component').then((c) => c.UsuarioDisableComponent), canActivate: [authGuard] },
];
