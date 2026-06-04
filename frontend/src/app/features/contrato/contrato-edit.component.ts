import { Component, inject, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule, FormBuilder, FormGroup, FormArray, Validators, AbstractControl } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { forkJoin } from 'rxjs';
import { ContratoService } from '../../services/contrato.service';
import { ClienteService } from '../../services/cliente.service';
import { TarjetaService } from '../../services/tarjeta.service';
import { SelloService } from '../../services/sello.service';
import { ProductService } from '../../services/product.service';
import { Contrato } from '../../models/contrato';
import { Tarjeta } from '../../models/tarjeta';

@Component({
    selector: 'app-contrato-edit',
    imports: [CommonModule, ReactiveFormsModule, RouterLink],
    templateUrl: './contrato-edit.component.html',
    styleUrl: './contrato-edit.component.scss'
})
export class ContratoEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private fb = inject(FormBuilder);
  private contratoService = inject(ContratoService);
  private clienteService = inject(ClienteService);
  private tarjetaService = inject(TarjetaService);
  private selloService = inject(SelloService);
  private productService = inject(ProductService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    NombreRazonSocial: ['', Validators.required],
    TipoDocumento:     ['CI', Validators.required],
    NumeroDocumento:   [''],
    Email:             ['', [Validators.required, Validators.email]],
    Telefono:          [''],
    IdSello:           [null as number | null, Validators.required],
    Ultimos4Digitos:   ['', [Validators.required, Validators.minLength(4), Validators.maxLength(4), Validators.pattern(/^\d{4}$/)]],
    FechaVencimiento:  ['', Validators.required],
    Moneda:            ['USD', Validators.required],
    VigenciaDesde:     ['', Validators.required],
    Activo:            [true],
    NroSocio:          [''],
    Comentario:        [''],
    MultiVoucher:      [false],
    Vendedora:         [''],
    lineas: this.fb.array([this.createLinea()]),
  });

  sellos   = this.selloService.sellos;
  products = this.productService.products;
  loading  = true;
  error: string | null = null;

  contratoOriginal: Contrato | null = null;
  tarjetaOriginal: Tarjeta | null = null;
  showConfirmDialog = false;

  get lineas(): FormArray {
    return this.form.get('lineas') as FormArray;
  }

  get montoTotal(): number {
    return this.lineas.controls
      .map(c => Number(c.get('Importe')?.value) || 0)
      .reduce((a, b) => a + b, 0);
  }

  get montoPorCuota(): number | null {
    const cuotas = this.contratoOriginal?.CantidadCuotas ?? 1;
    if (this.montoTotal <= 0 || cuotas < 1) return null;
    return Math.round((this.montoTotal / cuotas) * 100) / 100;
  }

  get montoUltimaCuota(): number | null {
    const por = this.montoPorCuota;
    const cuotas = this.contratoOriginal?.CantidadCuotas ?? 1;
    if (por === null) return null;
    return Math.round((this.montoTotal - por * (cuotas - 1)) * 100) / 100;
  }

  get isMultiVoucher(): boolean {
    return !!this.form.get('MultiVoucher')?.value;
  }

  ngOnInit(): void {
    this.selloService.loadSellos();
    this.productService.loadProducts();

    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) { this.router.navigate(['/contratos']); return; }

    this.form.get('MultiVoucher')?.valueChanges.subscribe((multi) => {
      if (!multi && this.lineas.length > 1) {
        while (this.lineas.length > 1) this.lineas.removeAt(this.lineas.length - 1);
      }
    });

    forkJoin({
      contrato: this.contratoService.getById(id),
      lineas:   this.contratoService.getLineas(id),
    }).subscribe({
      next: ({ contrato, lineas }) => {
        this.contratoOriginal = contrato;
        forkJoin({
          cliente: this.clienteService.getById(contrato.IdCliente),
          tarjeta: this.tarjetaService.getById(contrato.IdTarjeta),
        }).subscribe({
          next: ({ cliente, tarjeta }) => {
            this.tarjetaOriginal = tarjeta;

            // Poblar lineas en el FormArray
            this.lineas.clear();
            for (const linea of lineas) {
              this.lineas.push(this.fb.group({
                Voucher:    [linea.Voucher, Validators.required],
                IdProducto: [linea.IdProducto, Validators.required],
                Importe:    [linea.Importe, [Validators.required, Validators.min(0.01)]],
              }));
            }

            this.form.patchValue({
              NombreRazonSocial: cliente.NombreRazonSocial,
              TipoDocumento:     cliente.TipoDocumento,
              NumeroDocumento:   cliente.NumeroDocumento ?? '',
              Email:             cliente.Email,
              Telefono:          cliente.Telefono ?? '',
              IdSello:           tarjeta.IdSello,
              Ultimos4Digitos:   tarjeta.Ultimos4Digitos,
              FechaVencimiento:  tarjeta.FechaVencimiento,
              Moneda:            contrato.Moneda,
              VigenciaDesde:     contrato.VigenciaDesde,
              Activo:            contrato.Activo,
              NroSocio:          contrato.NroSocio ?? '',
              Comentario:        contrato.Comentario ?? '',
              MultiVoucher:      contrato.MultiVoucher ?? false,
              Vendedora:         contrato.Vendedora ?? '',
            });
            this.loading = false;
          },
          error: (err) => { this.error = err.message || 'Error al cargar datos'; this.loading = false; },
        });
      },
      error: (err) => { this.error = err.message || 'Error al cargar contrato'; this.loading = false; },
    });
  }

  createLinea(): FormGroup {
    return this.fb.group({
      Voucher:    ['', Validators.required],
      IdProducto: [null as number | null, Validators.required],
      Importe:    [null as number | null, [Validators.required, Validators.min(0.01)]],
    });
  }

  agregarLinea(): void {
    this.lineas.push(this.createLinea());
  }

  eliminarLinea(control: AbstractControl | number): void {
    if (this.lineas.length === 1) return;
    const idx = typeof control === 'number'
      ? control
      : this.lineas.controls.indexOf(control as AbstractControl);
    if (idx < 0) return;
    if (!confirm('¿Eliminar esta línea?')) return;
    this.lineas.removeAt(idx);
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const v = this.form.getRawValue();

    const seen = new Set<string>();
    for (const linea of v.lineas) {
      const key = `${linea.Voucher}::${linea.IdProducto}`;
      if (seen.has(key)) {
        this.error = `Línea duplicada: voucher "${linea.Voucher}" con el mismo producto`;
        return;
      }
      seen.add(key);
    }

    const montoChanged  = this.contratoOriginal && Math.abs(this.montoTotal - this.contratoOriginal.Monto) > 0.001;
    const tarjetaChanged = this.tarjetaOriginal &&
      (v.Ultimos4Digitos !== this.tarjetaOriginal.Ultimos4Digitos || v.IdSello !== this.tarjetaOriginal.IdSello);

    if (montoChanged || tarjetaChanged) {
      this.showConfirmDialog = true;
      return;
    }

    this.doUpdate();
  }

  confirmUpdate(): void { this.showConfirmDialog = false; this.doUpdate(); }
  cancelUpdate():  void { this.showConfirmDialog = false; }

  private doUpdate(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    const v = this.form.getRawValue();
    this.contratoService.updateCompleto(id, {
      NombreRazonSocial: v.NombreRazonSocial,
      TipoDocumento:     v.TipoDocumento,
      NumeroDocumento:   v.NumeroDocumento,
      Email:             v.Email,
      Telefono:          v.Telefono || undefined,
      IdSello:           v.IdSello,
      Ultimos4Digitos:   v.Ultimos4Digitos,
      FechaVencimiento:  v.FechaVencimiento,
      Lineas:            v.lineas.map((l: any) => ({ Voucher: l.Voucher, IdProducto: Number(l.IdProducto), Importe: Number(l.Importe) })),
      Moneda:            v.Moneda,
      VigenciaDesde:     v.VigenciaDesde,
      Activo:            v.Activo,
      NroSocio:          v.NroSocio || undefined,
      Comentario:        v.Comentario || undefined,
      MultiVoucher:      v.MultiVoucher,
      Vendedora:         v.Vendedora || undefined,
    }).subscribe({
      next: () => this.router.navigate(['/contratos']),
      error: (err: any) => (this.error = err.error?.message || err.message || 'Error al actualizar contrato'),
    });
  }
}
