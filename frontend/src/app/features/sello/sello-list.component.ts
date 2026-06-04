import { Component, inject, OnInit, signal, computed } from '@angular/core';

import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { SelloService } from '../../services/sello.service';
import { RowMenuComponent } from '../../shared/row-menu/row-menu.component';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import { filterItems } from '../../shared/filter-utils';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-sello-list',
    imports: [FormsModule, RouterLink, RowMenuComponent, CardBrandComponent],
    templateUrl: './sello-list.component.html',
    styleUrl: './sello-list.component.scss'
})
export class SelloListComponent implements OnInit {
  selloService = inject(SelloService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  sellos = this.selloService.sellos;
  loading = this.selloService.loading;
  error = this.selloService.error;

  searchText = signal('');

  filteredSellos = computed(() =>
    filterItems(this.sellos(), this.searchText(), ['IdSello', 'Nombre', 'CodPesos', 'CodDolares', 'CodEmpresa'])
  );

  ngOnInit(): void {
    this.selloService.loadSellos();
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredSellos().map(s => ({
      'ID': s.IdSello,
      'Nombre': s.Nombre,
      'Cód. Pesos': s.CodPesos ?? '',
      'Cód. Dólares': s.CodDolares ?? '',
      'Empresa': s.CodEmpresa ?? '',
      'Sucursal': s.CodSucursal ?? '',
      'Día Corte': s.DiaCorte ?? '',
      'Día Envío': s.DiaEnvioTxt ?? '',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `sellos_${this.exportService.today()}.xlsx`);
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
