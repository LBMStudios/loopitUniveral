import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { CommonModule } from '@angular/common';
import { ActivatedRoute } from '@angular/router';
import { FormsModule } from '@angular/forms';
import { DebitoService, DebitoFilters } from '../../services/debito.service';
import {
  Debito,
  ESTADOS_DEBITO,
  EstadoDebito,
  puedeAnular,
} from '../../models/debito';
import { RowMenuComponent, RowAction } from '../../shared/row-menu/row-menu.component';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-debito-list',
    imports: [CommonModule, FormsModule, RowMenuComponent, CardBrandComponent],
    templateUrl: './debito-list.component.html',
    styleUrl: './debito-list.component.scss'
})
export class DebitoListComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private debitoService = inject(DebitoService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  debitos = this.debitoService.debitos;
  loading = this.debitoService.loading;
  error = this.debitoService.error;

  estadosDebito = ESTADOS_DEBITO;

  filtroEstado: EstadoDebito | '' = '';
  filtroAnioMes: string = '';
  filtroIdContrato: number | null = null;
  searchText = signal('');

  filteredDebitos = computed(() => {
    const term = this.searchText().trim().toLowerCase();
    if (!term) return this.debitos();
    return this.debitos().filter(d => {
      const haystack = [
        d.IdDebito,
        d.IdContrato,
        d.AnioMes,
        d.Monto,
        d.Moneda,
        d.Estado,
        d.NumeroCuota,
        d.IdArchivoEnvio ?? '',
        d.ClienteNombre ?? '',
        d.SelloNombre ?? '',
        d.Ultimos4Digitos ?? '',
      ].join(' ').toLowerCase();
      return haystack.includes(term);
    });
  });

  ngOnInit(): void {
    this.route.queryParams.subscribe((params) => {
      if (params['idContrato']) {
        this.filtroIdContrato = Number(params['idContrato']);
      }
      if (params['anioMes']) {
        this.filtroAnioMes = params['anioMes'];
      }
      this.aplicarFiltros();
    });
  }

  aplicarFiltros(): void {
    const filters: DebitoFilters = {};
    if (this.filtroEstado) filters.Estado = this.filtroEstado;
    if (this.filtroAnioMes) filters.AnioMes = this.filtroAnioMes;
    if (this.filtroIdContrato != null) filters.IdContrato = this.filtroIdContrato;

    this.debitoService.loadDebitos(filters);
  }

  limpiarFiltros(): void {
    this.filtroEstado = '';
    this.filtroAnioMes = '';
    this.filtroIdContrato = null;
    this.searchText.set('');
    this.aplicarFiltros();
  }

  getEstadoBadgeClass(estado: EstadoDebito): string {
    const map: Record<string, string> = {
      Pendiente: 'badge--amber',
      Enviado:   'badge--green',
      Debitado:  'badge--teal',
      Rechazado: 'badge--red',
      Anulado:   'badge--gray',
    };
    return map[estado] ?? '';
  }

  puedeAnular = puedeAnular;

  debitoActions(d: Debito): (RowAction | null)[] {
    return [
      puedeAnular(d.Estado)
        ? { label: 'Anular', click: () => this.anularDebito(d.IdDebito), danger: true }
        : null,
    ];
  }

  anularDebito(id: number): void {
    if (!confirm('Anular este debito?')) return;
    this.debitoService.anular(id).subscribe({
      next: () => this.aplicarFiltros(),
      error: (err: any) => alert(err.error?.message || 'Error al anular'),
    });
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredDebitos().map(d => ({
      'ID': d.IdDebito,
      'Contrato': d.IdContrato,
      'Cliente': d.ClienteNombre ?? '',
      'Sello': d.SelloNombre ?? '',
      'Tarjeta (últ. 4)': d.Ultimos4Digitos ?? '',
      'Período': d.AnioMes,
      'Cuota': d.NumeroCuota,
      'Total Cuotas': d.CuotasTotales,
      'Monto': d.Monto,
      'Moneda': d.Moneda,
      'Estado': d.Estado,
      'Archivo Envío': d.IdArchivoEnvio ?? '',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `debitos_${this.exportService.today()}.xlsx`);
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
