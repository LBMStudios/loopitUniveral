import { Component, inject } from '@angular/core';
import { NavigationEnd, Router, RouterLink, RouterLinkActive, RouterOutlet } from '@angular/router';
import { filter } from 'rxjs/operators';
import { AuthService } from './services/auth.service';
import { ToastComponent } from './shared/toast/toast.component';

@Component({
    selector: 'app-root',
    imports: [RouterOutlet, RouterLink, RouterLinkActive, ToastComponent],
    templateUrl: './app.component.html',
    styleUrl: './app.component.scss'
})
export class AppComponent {
  private router = inject(Router);
  authService = inject(AuthService);

  sidebarCollapsed = false;
  gestionExpanded = true;
  isGestionActive = false;
  seguridadExpanded = false;
  isSeguridadActive = false;
  isFullPage = true;

  constructor() {
    // Restore session on page refresh
    if (this.authService.getToken()) {
      this.authService.checkAuth();
    }

    this.updateActiveState(this.router.url);
    this.router.events
      .pipe(filter((e): e is NavigationEnd => e instanceof NavigationEnd))
      .subscribe((e) => {
        this.updateActiveState(e.urlAfterRedirects);
        if (['/products', '/sellos', '/contratos', '/debitos', '/archivos', '/clientes', '/clientes-tarjetas', '/tarjetas', '/generacion-archivos']
            .some(p => e.urlAfterRedirects.startsWith(p))) {
          this.gestionExpanded = true;
        }
        if (e.urlAfterRedirects.startsWith('/usuarios')) {
          this.seguridadExpanded = true;
        }
      });
  }

  private updateActiveState(url: string): void {
    this.isFullPage = url === '/login';
    this.isGestionActive = ['/products', '/sellos', '/contratos', '/debitos', '/archivos', '/clientes', '/clientes-tarjetas', '/tarjetas', '/generacion-archivos'].some((p) => url.startsWith(p));
    this.isSeguridadActive = url.startsWith('/usuarios');
  }

  isHomeActive(url: string): boolean {
    return url === '/home' || url === '/';
  }

  toggleSidebar(): void {
    this.sidebarCollapsed = !this.sidebarCollapsed;
  }

  toggleGestion(): void {
    this.gestionExpanded = !this.gestionExpanded;
  }

  toggleSeguridad(): void {
    this.seguridadExpanded = !this.seguridadExpanded;
  }

  onLogout(): void {
    this.authService.logout();
  }
}
