import { Component, inject, OnInit, signal, computed } from '@angular/core';

import { FormsModule } from '@angular/forms';
import { RouterLink } from '@angular/router';
import { UsuarioService } from '../../services/usuario.service';
import { RowMenuComponent } from '../../shared/row-menu/row-menu.component';
import { filterItems } from '../../shared/filter-utils';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

@Component({
    selector: 'app-usuario-list',
    imports: [FormsModule, RouterLink, RowMenuComponent],
    templateUrl: './usuario-list.component.html',
    styleUrl: './usuario-list.component.scss'
})
export class UsuarioListComponent implements OnInit {
  usuarioService = inject(UsuarioService);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  usuarios = this.usuarioService.usuarios;
  loading = this.usuarioService.loading;
  error = this.usuarioService.error;

  searchText = signal('');

  filteredUsuarios = computed(() =>
    filterItems(this.usuarios(), this.searchText(), [
      'IdUsuario', 'Username', 'NombreCompleto',
    ])
  );

  ngOnInit(): void {
    this.usuarioService.loadUsuarios();
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredUsuarios().map(u => ({
      'ID': u.IdUsuario,
      'Usuario': u.Username,
      'Nombre Completo': u.NombreCompleto,
      'Activo': u.Activo ? 'Sí' : 'No',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `usuarios_${this.exportService.today()}.xlsx`);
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
