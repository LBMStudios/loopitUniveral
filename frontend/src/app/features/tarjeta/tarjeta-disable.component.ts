import { Component, inject, OnInit } from '@angular/core';

import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteService } from '../../services/cliente.service';
import { Tarjeta } from '../../models/tarjeta';

@Component({
    selector: 'app-tarjeta-disable',
    imports: [RouterLink],
    templateUrl: './tarjeta-disable.component.html',
    styleUrl: './tarjeta-disable.component.scss'
})
export class TarjetaDisableComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private tarjetaService = inject(TarjetaService);
  private clienteService = inject(ClienteService);
  private router = inject(Router);

  tarjeta: Tarjeta | null = null;
  clientes = this.clienteService.clientes;
  loading = true;
  error: string | null = null;
  saving = false;
  isEnable = false;

  ngOnInit(): void {
    this.clienteService.loadClientes();
    const id = Number(this.route.snapshot.paramMap.get('id'));
    this.isEnable = this.router.url.includes('/enable/');
    if (Number.isNaN(id)) {
      this.router.navigate(['/tarjetas']);
      return;
    }
    this.tarjetaService.getById(id).subscribe({
      next: (t) => {
        this.tarjeta = t;
        this.loading = false;
      },
      error: (err) => {
        this.error = err.message || 'Error al cargar tarjeta';
        this.loading = false;
      },
    });
  }

  clienteNombre(idCliente: number): string {
    const c = this.clientes().find((x) => x.IdCliente === idCliente);
    return c ? c.NombreRazonSocial : String(idCliente);
  }

  confirm(): void {
    if (!this.tarjeta?.IdTarjeta) return;
    this.saving = true;
    this.error = null;
    const activa = this.isEnable;
    this.tarjetaService.setActiva(this.tarjeta.IdTarjeta, activa).subscribe({
      next: () => this.router.navigate(['/tarjetas']),
      error: (err) => {
        this.error = err.message || 'Error al actualizar estado';
        this.saving = false;
      },
    });
  }
}
