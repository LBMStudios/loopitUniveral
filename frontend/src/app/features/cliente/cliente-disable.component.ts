import { Component, inject, OnInit } from '@angular/core';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ClienteService } from '../../services/cliente.service';
import { Cliente } from '../../models/cliente';

@Component({
  selector: 'app-cliente-disable',
  imports: [RouterLink],
  templateUrl: './cliente-disable.component.html',
})
export class ClienteDisableComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private clienteService = inject(ClienteService);
  private router = inject(Router);

  cliente: Cliente | null = null;
  loading = true;
  saving = false;
  error: string | null = null;
  isEnable = false;

  ngOnInit(): void {
    this.isEnable = this.router.url.includes('/enable/');
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/clientes-tarjetas']);
      return;
    }
    this.clienteService.getById(id).subscribe({
      next: (c) => { this.cliente = c; this.loading = false; },
      error: (err) => { this.error = String(err); this.loading = false; },
    });
  }

  confirm(): void {
    if (!this.cliente?.IdCliente) return;
    this.saving = true;
    this.clienteService.setActivo(this.cliente.IdCliente, this.isEnable).subscribe({
      next: () => this.router.navigate(['/clientes-tarjetas']),
      error: (err) => { this.error = String(err); this.saving = false; },
    });
  }
}
