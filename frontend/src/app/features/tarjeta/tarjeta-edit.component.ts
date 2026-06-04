import { Component, inject, OnInit } from '@angular/core';
import { ReactiveFormsModule, FormBuilder, FormGroup, Validators, AbstractControl, ValidationErrors } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteService } from '../../services/cliente.service';
import { SelloService } from '../../services/sello.service';

/** Valida que el campo sea un PAN de 16 dígitos solo si se ingresó algo. */
function panOptionalValidator(control: AbstractControl): ValidationErrors | null {
  const v: string = control.value ?? '';
  if (v === '') return null;
  return /^\d{16}$/.test(v) ? null : { panInvalido: true };
}

@Component({
  selector: 'app-tarjeta-edit',
  imports: [ReactiveFormsModule, RouterLink],
  templateUrl: './tarjeta-edit.component.html',
  styleUrl: './tarjeta-edit.component.scss',
})
export class TarjetaEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private fb = inject(FormBuilder);
  private tarjetaService = inject(TarjetaService);
  private clienteService = inject(ClienteService);
  private selloService = inject(SelloService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    IdCliente: [null as number | null, Validators.required],
    NumeroTarjeta: ['', panOptionalValidator],
    IdSello: [null as number | null, Validators.required],
    FechaVencimiento: ['', Validators.required],
    Activa: [true],
  });

  clientes = this.clienteService.clientes;
  sellos = this.selloService.sellos;
  loading = true;
  error: string | null = null;
  returnUrl = '/tarjetas';
  ultimos4actual = '';

  ngOnInit(): void {
    this.clienteService.loadClientes();
    this.selloService.loadSellos();

    const qp = this.route.snapshot.queryParamMap;
    this.returnUrl = qp.get('returnUrl') ?? '/tarjetas';

    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigateByUrl(this.returnUrl);
      return;
    }
    this.tarjetaService.getById(id).subscribe({
      next: (t) => {
        this.ultimos4actual = t.Ultimos4Digitos;
        this.form.patchValue({
          IdCliente: t.IdCliente,
          NumeroTarjeta: '',
          IdSello: t.IdSello,
          FechaVencimiento: t.FechaVencimiento,
          Activa: t.Activa,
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
    if (v.IdCliente == null || v.IdSello == null) return;

    const payload = {
      IdCliente: v.IdCliente,
      NumeroTarjeta: v.NumeroTarjeta || undefined,
      IdSello: v.IdSello,
      FechaVencimiento: v.FechaVencimiento,
      Activa: v.Activa,
    };

    this.tarjetaService.update(id, payload).subscribe({
      next: () => this.router.navigateByUrl(this.returnUrl),
      error: (err) => (this.error = String(err)),
    });
  }
}
