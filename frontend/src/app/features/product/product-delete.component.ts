import { Component, inject, OnInit } from '@angular/core';

import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { ProductService } from '../../services/product.service';
import { Product } from '../../models/product';

@Component({
    selector: 'app-product-delete',
    imports: [RouterLink],
    templateUrl: './product-delete.component.html',
    styleUrl: './product-delete.component.scss'
})
export class ProductDeleteComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private productService = inject(ProductService);
  private router = inject(Router);

  product: Product | null = null;
  loading = true;
  error: string | null = null;
  deleting = false;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/products']);
      return;
    }
    this.productService.getById(id).subscribe({
      next: (p: any) => {
        this.product = p;
        this.loading = false;
      },
      error: (err: any) => {
        this.error = err.message || 'Failed to load product';
        this.loading = false;
      },
    });
  }

  confirm(): void {
    if (!this.product?.IdProducto) return;
    this.deleting = true;
    this.error = null;
    this.productService.delete(this.product.IdProducto).subscribe({
      next: () => this.router.navigate(['/products']),
      error: (err: any) => {
        this.error = err.message || 'Failed to delete product';
        this.deleting = false;
      },
    });
  }
}
