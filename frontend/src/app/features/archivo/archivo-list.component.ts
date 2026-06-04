import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { ArchivoService } from '../../services/archivo.service';
import { ToastService } from '../../shared/toast.service';
import { filterItems } from '../../shared/filter-utils';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import { RowMenuComponent, RowAction } from '../../shared/row-menu/row-menu.component';
import { ArchivoEnvio } from '../../models/archivo';

@Component({
  selector: 'app-archivo-list',
  imports: [CommonModule, FormsModule, CardBrandComponent, RowMenuComponent],
  templateUrl: './archivo-list.component.html',
  styleUrl: './archivo-list.component.scss',
})
export class ArchivoListComponent implements OnInit {
  archivoService = inject(ArchivoService);
  private toast          = inject(ToastService);

  archivos = this.archivoService.archivos;
  loading  = this.archivoService.loading;
  error    = this.archivoService.error;

  searchText = signal('');

  filteredArchivos = computed(() =>
    filterItems(this.archivos(), this.searchText(), [
      'Tipo', 'SelloNombre', 'AnioMes', 'FechaGeneracion', 'Estado',
    ])
  );

  ngOnInit(): void {
    this.archivoService.loadArchivos();
  }

  rowActions(a: ArchivoEnvio): RowAction[] {
    const acciones: RowAction[] = [
      {
        label: 'Descargar archivo',
        click: () => this.descargar(a),
      },
      {
        label: 'Marcar como enviado',
        click: () => this.marcarEnviado(a),
      },
    ];
    return acciones;
  }

  private async descargar(a: ArchivoEnvio): Promise<void> {
    try {
      const path = a.Tipo === 'ODOO'
        ? await this.archivoService.descargarExcelOdoo(a.IdArchivoEnvio, a.NombreArchivo)
        : await this.archivoService.descargarExcel(a.IdArchivoEnvio, a.NombreArchivo);
      if (path) {
        this.toast.show({ type: 'success', message: `Archivo guardado correctamente.` });
      }
    } catch (err: unknown) {
      this.toast.show({ type: 'error', message: String(err) });
    }
  }

  private async marcarEnviado(a: ArchivoEnvio): Promise<void> {
    if (a.Estado === 'ENVIADO') {
      this.toast.show({ type: 'error', message: 'El archivo ya fue marcado como enviado.' });
      return;
    }
    try {
      await this.archivoService.marcarEnviado(a.IdArchivoEnvio);
      this.toast.show({ type: 'success', message: `Batch ${a.AnioMes} marcado como enviado.` });
      await this.archivoService.loadArchivos();
    } catch (err: unknown) {
      this.toast.show({ type: 'error', message: String(err) });
    }
  }
}
