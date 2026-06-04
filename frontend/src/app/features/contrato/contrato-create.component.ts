import { Component, inject, OnInit } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ReactiveFormsModule, FormBuilder, FormGroup, FormArray, Validators, AbstractControl } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { ContratoService } from '../../services/contrato.service';
import { SelloService } from '../../services/sello.service';
import { ProductService } from '../../services/product.service';
import { addMonths } from '../../utils/date-utils';

@Component({
    selector: 'app-contrato-create',
    imports: [CommonModule, ReactiveFormsModule, RouterLink],
    templateUrl: './contrato-create.component.html',
    styleUrl: './contrato-create.component.scss'
})
export class ContratoCreateComponent implements OnInit {
  private fb = inject(FormBuilder);
  private contratoService = inject(ContratoService);
  private selloService = inject(SelloService);
  private productService = inject(ProductService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    // Cliente
    NombreRazonSocial: ['', Validators.required],
    TipoDocumento:     ['CI', Validators.required],
    NumeroDocumento:   [''],
    Email:             ['', [Validators.required, Validators.email]],
    Telefono:          [''],
    // Tarjeta
    IdSello:          [null as number | null, Validators.required],
    Ultimos4Digitos:  ['', [Validators.required, Validators.minLength(4), Validators.maxLength(4), Validators.pattern(/^\d{4}$/)]],
    FechaVencimiento: ['', Validators.required],
    // Contrato
    Moneda:         ['USD', Validators.required],
    VigenciaDesde:  ['', Validators.required],
    CantidadCuotas: [1, [Validators.required, Validators.min(1)]],
    Activo:         [true],
    NroSocio:       [''],
    Comentario:     [''],
    MultiVoucher:   [false],
    Vendedora:      [''],
    lineas: this.fb.array([this.createLinea()]),
  });

  sellos   = this.selloService.sellos;
  products = this.productService.products;
  error: string | null = null;

  vigenciaHastaPreview: string | null = null;

  get lineas(): FormArray {
    return this.form.get('lineas') as FormArray;
  }

  get montoTotal(): number {
    return this.lineas.controls
      .map(c => Number(c.get('Importe')?.value) || 0)
      .reduce((a, b) => a + b, 0);
  }

  get montoPorCuota(): number | null {
    const cuotas = this.form.get('CantidadCuotas')?.value;
    if (!cuotas || cuotas < 1 || this.montoTotal <= 0) return null;
    return Math.round((this.montoTotal / cuotas) * 100) / 100;
  }

  get montoUltimaCuota(): number | null {
    const por = this.montoPorCuota;
    const cuotas = this.form.get('CantidadCuotas')?.value;
    if (por === null || !cuotas) return null;
    return Math.round((this.montoTotal - por * (cuotas - 1)) * 100) / 100;
  }

  get isMultiVoucher(): boolean {
    return !!this.form.get('MultiVoucher')?.value;
  }

  ngOnInit(): void {
    this.selloService.loadSellos();
    this.productService.loadProducts();
    this.form.get('VigenciaDesde')?.valueChanges.subscribe(() => this.calcularVigencia());
    this.form.get('CantidadCuotas')?.valueChanges.subscribe(() => this.calcularVigencia());
    this.form.get('MultiVoucher')?.valueChanges.subscribe((multi) => {
      if (!multi && this.lineas.length > 1) {
        while (this.lineas.length > 1) this.lineas.removeAt(this.lineas.length - 1);
      }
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
    const index = typeof control === 'number'
      ? control
      : this.lineas.controls.indexOf(control as AbstractControl);
    if (index < 0) return;
    if (!confirm('¿Eliminar esta línea?')) return;
    this.lineas.removeAt(index);
  }

  calcularVigencia(): void {
    const vigenciaDesde = this.form.get('VigenciaDesde')?.value;
    const cantidadCuotas = this.form.get('CantidadCuotas')?.value;
    this.vigenciaHastaPreview = vigenciaDesde && cantidadCuotas > 0
      ? addMonths(vigenciaDesde, cantidadCuotas)
      : null;
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const v = this.form.getRawValue();
    if (v.IdSello == null) return;

    // Validar unicidad (voucher + productoId)
    const seen = new Set<string>();
    for (const linea of v.lineas) {
      const key = `${linea.Voucher}::${linea.IdProducto}`;
      if (seen.has(key)) {
        this.error = `Línea duplicada: voucher "${linea.Voucher}" con el mismo producto`;
        return;
      }
      seen.add(key);
    }

    this.contratoService.createCompleto({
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
      CantidadCuotas:    v.CantidadCuotas,
      Activo:            v.Activo,
      NroSocio:          v.NroSocio || undefined,
      Comentario:        v.Comentario || undefined,
      MultiVoucher:      v.MultiVoucher,
      Vendedora:         v.Vendedora || undefined,
    }).subscribe({
      next: () => this.router.navigate(['/contratos']),
      error: (err: any) => (this.error = err.error?.message || err.message || 'Error al crear contrato'),
    });
  }
}
