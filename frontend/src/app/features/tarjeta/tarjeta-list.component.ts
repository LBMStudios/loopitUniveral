import { Component, inject, OnInit, signal, computed } from '@angular/core';

import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteService } from '../../services/cliente.service';
import { RowMenuComponent } from '../../shared/row-menu/row-menu.component';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-tarjeta-list',
    imports: [FormsModule, RouterLink, RowMenuComponent, CardBrandComponent],
    templateUrl: './tarjeta-list.component.html',
    styleUrl: './tarjeta-list.component.scss'
})
export class TarjetaListComponent implements OnInit {
  tarjetaService = inject(TarjetaService);
  clienteService = inject(ClienteService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  tarjetas = this.tarjetaService.tarjetas;
  clientes = this.clienteService.clientes;
  loading = this.tarjetaService.loading;
  error = this.tarjetaService.error;

  filterClienteId: number | null = null;
  searchText = signal('');

  filteredTarjetas = computed(() => {
    const term = this.searchText().trim().toLowerCase();
    if (!term) return this.tarjetas();
    return this.tarjetas().filter(t => {
      const haystack = [
        t.IdTarjeta,
        this.clienteNombre(t.IdCliente),
        t.Ultimos4Digitos,
        t.SelloNombre ?? '',
        t.FechaVencimiento,
      ].join(' ').toLowerCase();
      return haystack.includes(term);
    });
  });

  ngOnInit(): void {
    this.clienteService.loadClientes();
    this.tarjetaService.loadTarjetas();
  }

  clienteNombre(idCliente: number): string {
    const c = this.clientes().find((x) => x.IdCliente === idCliente);
    return c ? c.NombreRazonSocial : String(idCliente);
  }

  applyFilter(): void {
    this.tarjetaService.loadTarjetas(this.filterClienteId ?? undefined);
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredTarjetas().map(t => ({
      'ID': t.IdTarjeta,
      'Cliente': this.clienteNombre(t.IdCliente),
      'Últimos 4': t.Ultimos4Digitos,
      'Sello': t.SelloNombre ?? '',
      'Vencimiento': t.FechaVencimiento,
      'Activa': t.Activa ? 'Sí' : 'No',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `tarjetas_${this.exportService.today()}.xlsx`);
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
