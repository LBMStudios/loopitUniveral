import { Component, inject, OnInit } from '@angular/core';
import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteService } from '../../services/cliente.service';
import { SelloService } from '../../services/sello.service';

@Component({
  selector: 'app-tarjeta-create',
  imports: [ReactiveFormsModule, RouterLink],
  templateUrl: './tarjeta-create.component.html',
  styleUrl: './tarjeta-create.component.scss',
})
export class TarjetaCreateComponent implements OnInit {
  private fb = inject(FormBuilder);
  private tarjetaService = inject(TarjetaService);
  private clienteService = inject(ClienteService);
  private selloService = inject(SelloService);
  private router = inject(Router);
  private route = inject(ActivatedRoute);

  form: FormGroup = this.fb.group({
    IdCliente: [null as number | null, Validators.required],
    NumeroTarjeta: ['', [Validators.required, Validators.minLength(16), Validators.maxLength(16), Validators.pattern(/^\d{16}$/)]],
    IdSello: [null as number | null, Validators.required],
    FechaVencimiento: ['', Validators.required],
    Activa: [true],
  });

  clientes = this.clienteService.clientes;
  sellos = this.selloService.sellos;
  error: string | null = null;
  returnUrl = '/tarjetas';

  ngOnInit(): void {
    this.clienteService.loadClientes();
    this.selloService.loadSellos();

    const qp = this.route.snapshot.queryParamMap;
    this.returnUrl = qp.get('returnUrl') ?? '/tarjetas';

    const idCliente = qp.get('idCliente');
    if (idCliente) {
      this.form.patchValue({ IdCliente: Number(idCliente) });
    }
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const value = this.form.getRawValue();
    if (value.IdCliente == null || value.IdSello == null) return;
    this.tarjetaService.create(value).subscribe({
      next: () => this.router.navigateByUrl(this.returnUrl),
      error: (err) => (this.error = String(err)),
    });
  }
}
