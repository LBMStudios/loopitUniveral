import { Component, inject, OnInit } from '@angular/core';

import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ContratoService } from '../../services/contrato.service';
import { ClienteService } from '../../services/cliente.service';
import { TarjetaService } from '../../services/tarjeta.service';
import { ProductService } from '../../services/product.service';
import { Contrato, ContratoLinea } from '../../models/contrato';

@Component({
    selector: 'app-contrato-disable',
    imports: [RouterLink],
    templateUrl: './contrato-disable.component.html',
    styleUrl: './contrato-disable.component.scss'
})
export class ContratoDisableComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private contratoService = inject(ContratoService);
  private clienteService = inject(ClienteService);
  private tarjetaService = inject(TarjetaService);
  private productService = inject(ProductService);
  private router = inject(Router);

  contrato: Contrato | null = null;
  /** líneas del contrato; cargadas por separado porque el objeto Contrato no las incluye */
  lineas: ContratoLinea[] = [];

  clientes = this.clienteService.clientes;
  tarjetas = this.tarjetaService.tarjetas;
  products = this.productService.products;
  loading = true;
  error: string | null = null;
  saving = false;
  isEnable = false;

  ngOnInit(): void {
    this.clienteService.loadClientes();
    this.tarjetaService.loadTarjetas();
    this.productService.loadProducts();
    const id = Number(this.route.snapshot.paramMap.get('id'));
    this.isEnable = this.router.url.includes('/enable/');
    if (Number.isNaN(id)) {
      this.router.navigate(['/contratos']);
      return;
    }
    // fetch contract details and its lines in parallel
    this.contratoService.getById(id).subscribe({
      next: (c: any) => {
        this.contrato = c;
        this.loading = false;
      },
      error: (err: any) => {
        this.error = err.message || 'Error al cargar contrato';
        this.loading = false;
      },
    });
    // lines used only for presentation of product(s)
    this.contratoService.getLineas(id).subscribe({
      next: (l: any) => (this.lineas = l),
      error: () => {
        /* ignore; we only use lineas for display */
      },
    });
  }

  clienteNombre(id: number): string {
    return this.clientes().find((c) => c.IdCliente === id)?.NombreRazonSocial ?? String(id);
  }
  tarjetaUltimos4(id: number): string {
    return this.tarjetas().find((t) => t.IdTarjeta === id)?.Ultimos4Digitos ?? String(id);
  }
  productNombre(id: number): string {
    return this.products().find((p) => p.IdProducto === id)?.NombreProducto ?? String(id);
  }

  confirm(): void {
    if (!this.contrato?.IdContrato) return;
    this.saving = true;
    this.error = null;
    const activo = this.isEnable;
    this.contratoService.setActivo(this.contrato.IdContrato, activo).subscribe({
      next: () => this.router.navigate(['/contratos']),
      error: (err: any) => {
        this.error = err.message || 'Error al actualizar estado';
        this.saving = false;
      },
    });
  }
}
