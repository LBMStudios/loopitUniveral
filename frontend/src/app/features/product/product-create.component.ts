import { Component, inject } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { ProductService } from '../../services/product.service';

@Component({
    selector: 'app-product-create',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './product-create.component.html',
    styleUrl: './product-create.component.scss'
})
export class ProductCreateComponent {
  private fb = inject(FormBuilder);
  private productService = inject(ProductService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    NombreProducto: ['', Validators.required],
    Moneda: ['USD', Validators.required],
    FacturaConIVA: [false],
  });

  error: string | null = null;

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const value = this.form.getRawValue();
    this.productService.addProduct(value).subscribe({
      next: () => this.router.navigate(['/products']),
      error: (err: any) => (this.error = err.message || 'Failed to create product'),
    });
  }
}
