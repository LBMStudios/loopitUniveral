import { Component, inject } from '@angular/core';
import { ReactiveFormsModule, FormBuilder, Validators } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { ClienteService } from '../../services/cliente.service';

@Component({
  selector: 'app-cliente-create',
  imports: [ReactiveFormsModule, RouterLink],
  templateUrl: './cliente-create.component.html',
})
export class ClienteCreateComponent {
  private fb = inject(FormBuilder);
  private clienteService = inject(ClienteService);
  private router = inject(Router);

  form = this.fb.group({
    NombreRazonSocial: ['', Validators.required],
    TipoDocumento: ['CI' as string, Validators.required],
    NumeroDocumento: [''],
    Email: ['', [Validators.required, Validators.email]],
    Telefono: [''],
    Activo: [true],
  });

  error: string | null = null;

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const v = this.form.getRawValue();
    this.clienteService.create({
      NombreRazonSocial: v.NombreRazonSocial!,
      TipoDocumento: v.TipoDocumento as 'CI' | 'RUT' | 'Otro',
      NumeroDocumento: v.NumeroDocumento || undefined,
      Email: v.Email!,
      Telefono: v.Telefono || undefined,
      Activo: v.Activo!,
    }).subscribe({
      next: () => this.router.navigate(['/clientes-tarjetas']),
      error: (err) => (this.error = String(err)),
    });
  }
}
