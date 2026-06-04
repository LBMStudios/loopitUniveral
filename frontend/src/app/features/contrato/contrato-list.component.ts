import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { CommonModule } from '@angular/common';
import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { RowMenuComponent } from '../../shared/row-menu/row-menu.component';
import { ContratoService } from '../../services/contrato.service';
import { ClienteService } from '../../services/cliente.service';
import { TarjetaService } from '../../services/tarjeta.service';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-contrato-list',
    imports: [CommonModule, FormsModule, RouterLink, RowMenuComponent],
    templateUrl: './contrato-list.component.html',
    styleUrl: './contrato-list.component.scss'
})
export class ContratoListComponent implements OnInit {
  contratoService = inject(ContratoService);
  clienteService  = inject(ClienteService);
  tarjetaService  = inject(TarjetaService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  contratos = this.contratoService.contratos;
  clientes  = this.clienteService.clientes;
  tarjetas  = this.tarjetaService.tarjetas;
  loading   = this.contratoService.loading;
  error     = this.contratoService.error;

  searchText = signal('');

  filteredContratos = computed(() => {
    const term = this.searchText().trim().toLowerCase();
    if (!term) return this.contratos();
    return this.contratos().filter(c => {
      const haystack = [
        c.IdContrato,
        this.clienteNombre(c.IdCliente),
        this.tarjetaUltimos4(c.IdTarjeta),
        c.Monto,
        c.Moneda,
        c.VigenciaDesde,
        c.VigenciaHasta ?? '',
        c.NroSocio ?? '',
        c.Vendedora ?? '',
      ].join(' ').toLowerCase();
      return haystack.includes(term);
    });
  });

  ngOnInit(): void {
    this.clienteService.loadClientes();
    this.tarjetaService.loadTarjetas();
    this.contratoService.loadContratos();
  }

  clienteNombre(id: number): string {
    return this.clientes().find((c) => c.IdCliente === id)?.NombreRazonSocial ?? String(id);
  }

  tarjetaUltimos4(id: number): string {
    return this.tarjetas().find((t) => t.IdTarjeta === id)?.Ultimos4Digitos ?? String(id);
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredContratos().map(c => ({
      'ID': c.IdContrato,
      'Cliente': this.clienteNombre(c.IdCliente),
      'Tarjeta (últ. 4)': this.tarjetaUltimos4(c.IdTarjeta),
      'Monto': c.Monto,
      'Moneda': c.Moneda,
      'Cuotas': c.CantidadCuotas,
      'Vigencia Desde': c.VigenciaDesde,
      'Vigencia Hasta': c.VigenciaHasta ?? '',
      'Activo': c.Activo ? 'Sí' : 'No',
      'Voucher/Nro. Socio': c.NroSocio ?? '',
      'Multi Voucher': c.MultiVoucher ? 'Sí' : 'No',
      'Vendedora': c.Vendedora ?? '',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `contratos_${this.exportService.today()}.xlsx`);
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
