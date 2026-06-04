import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { ReporteService } from '../../services/reporte.service';
import { filterItems } from '../../shared/filter-utils';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';

@Component({
    selector: 'app-reportes-list',
    imports: [CommonModule, FormsModule, CardBrandComponent],
    templateUrl: './reportes-list.component.html',
    styleUrl: './reportes-list.component.scss'
})
export class ReportesListComponent implements OnInit {
  reporteService = inject(ReporteService);

  envios = this.reporteService.envios;
  loading = this.reporteService.loading;
  error = this.reporteService.error;

  searchText = signal('');

  filteredEnvios = computed(() =>
    filterItems(this.envios(), this.searchText(), [
      'IdArchivoEnvio', 'SelloNombre', 'AnioMes', 'FechaGeneracion',
    ])
  );

  ngOnInit(): void {
    this.reporteService.loadEnviosParaReporte();
  }

  descargarExcel(idArchivoEnvio: number): void {
    this.reporteService.descargarExcel(idArchivoEnvio);
  }

  puedeDescargar(cantidadDebitos: number): boolean {
    return cantidadDebitos > 0;
  }
}
