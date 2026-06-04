import { Component, inject, OnInit, signal, computed } from '@angular/core';

import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { ProductService } from '../../services/product.service';
import { RowMenuComponent } from '../../shared/row-menu/row-menu.component';
import { filterItems } from '../../shared/filter-utils';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-product-list',
    imports: [FormsModule, RouterLink, RowMenuComponent],
    templateUrl: './product-list.component.html',
    styleUrl: './product-list.component.scss'
})
export class ProductListComponent implements OnInit {
  productService = inject(ProductService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  products = this.productService.products;
  loading = this.productService.loading;
  error = this.productService.error;

  searchText = signal('');

  filteredProducts = computed(() =>
    filterItems(this.products(), this.searchText(), [
      'IdProducto', 'NombreProducto', 'Moneda',
    ])
  );

  ngOnInit(): void {
    this.productService.loadProducts();
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredProducts().map(p => ({
      'ID': p.IdProducto,
      'Nombre': p.NombreProducto,
      'Moneda': p.Moneda,
      'Factura c/IVA': p.FacturaConIVA ? 'Sí' : 'No',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `productos_${this.exportService.today()}.xlsx`);
      if (!path) return;
      this.toastService.show({
        message: 'Archivo exportado correctamente',
        type: 'success',
        actions: [
          { label: 'Abrir archivo',    click: () => this.exportService.abrirArchivo(path) },
          { label: 'Mostrar en carpeta', click: () => this.exportService.abrirCarpeta(path) },
        ],
      });
    } catch (err) {
      this.toastService.show({ message: `Error al exportar: ${err}`, type: 'error' });
    }
  }
}
