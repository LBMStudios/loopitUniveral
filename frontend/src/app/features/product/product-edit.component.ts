import { Component, inject, OnInit } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ProductService } from '../../services/product.service';

@Component({
    selector: 'app-product-edit',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './product-edit.component.html',
    styleUrl: './product-edit.component.scss'
})
export class ProductEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private fb = inject(FormBuilder);
  private productService = inject(ProductService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    NombreProducto: ['', Validators.required],
    Moneda: ['USD', Validators.required],
    FacturaConIVA: [false],
  });

  loading = true;
  error: string | null = null;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/products']);
      return;
    }
    this.productService.getById(id).subscribe({
      next: (p: any) => {
        this.form.patchValue({
          NombreProducto: p.NombreProducto,
          Moneda: p.Moneda,
          FacturaConIVA: p.FacturaConIVA,
        });
        this.loading = false;
      },
      error: (err: any) => {
        this.error = err.message || 'Failed to load product';
        this.loading = false;
      },
    });
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const id = Number(this.route.snapshot.paramMap.get('id'));
    const value = this.form.getRawValue();
    this.productService.update(id, value).subscribe({
      next: () => this.router.navigate(['/products']),
      error: (err: any) => (this.error = err.message || 'Failed to update product'),
    });
  }
}
