import { Component, inject, OnInit } from '@angular/core';

import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { UsuarioService } from '../../services/usuario.service';
import { Usuario } from '../../models/usuario';

@Component({
    selector: 'app-usuario-disable',
    imports: [RouterLink],
    templateUrl: './usuario-disable.component.html',
    styleUrl: './usuario-disable.component.scss'
})
export class UsuarioDisableComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private usuarioService = inject(UsuarioService);
  private router = inject(Router);

  usuario: Usuario | null = null;
  loading = true;
  error: string | null = null;
  saving = false;
  isEnable = false;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    this.isEnable = this.router.url.includes('/enable/');
    if (Number.isNaN(id)) {
      this.router.navigate(['/usuarios']);
      return;
    }
    this.usuarioService.getById(id).subscribe({
      next: (u: Usuario) => {
        this.usuario = u;
        this.loading = false;
      },
      error: (err: unknown) => {
        this.error = (err as Error)?.message || 'Error al cargar usuario';
        this.loading = false;
      },
    });
  }

  confirm(): void {
    if (!this.usuario?.IdUsuario) return;
    this.saving = true;
    this.error = null;
    const activo = this.isEnable;
    this.usuarioService.setActivo(this.usuario.IdUsuario, activo).subscribe({
      next: () => this.router.navigate(['/usuarios']),
      error: (err: unknown) => {
        this.error = (err as Error)?.message || 'Error al actualizar estado';
        this.saving = false;
      },
    });
  }
}
