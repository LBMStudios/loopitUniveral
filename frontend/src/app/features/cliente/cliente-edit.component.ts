import { Component, inject, OnInit } from '@angular/core';
import { ReactiveFormsModule, FormBuilder, Validators } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ClienteService } from '../../services/cliente.service';

@Component({
  selector: 'app-cliente-edit',
  imports: [ReactiveFormsModule, RouterLink],
  templateUrl: './cliente-edit.component.html',
})
export class ClienteEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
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

  loading = true;
  error: string | null = null;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/clientes-tarjetas']);
      return;
    }
    this.clienteService.getById(id).subscribe({
      next: (c) => {
        this.form.patchValue({
          NombreRazonSocial: c.NombreRazonSocial,
          TipoDocumento: c.TipoDocumento,
          NumeroDocumento: c.NumeroDocumento ?? '',
          Email: c.Email,
          Telefono: c.Telefono ?? '',
          Activo: c.Activo,
        });
        this.loading = false;
      },
      error: (err) => {
        this.error = String(err);
        this.loading = false;
      },
    });
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const id = Number(this.route.snapshot.paramMap.get('id'));
    const v = this.form.getRawValue();
    this.clienteService.update(id, {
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
