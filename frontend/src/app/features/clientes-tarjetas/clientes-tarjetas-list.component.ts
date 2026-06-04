import { Component, inject, OnInit, signal, computed, ViewChild, ElementRef } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import * as XLSX from 'xlsx';
import { ClientesTarjetasService } from '../../services/clientes-tarjetas.service';
import { ClienteService } from '../../services/cliente.service';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteTarjetaRow } from '../../models/cliente-tarjeta';
import { Sello } from '../../models/sello';
import { RowMenuComponent, RowAction } from '../../shared/row-menu/row-menu.component';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import { tauriInvoke } from '../../core/invoke';
import { ExcelExportService } from '../../shared/excel-export.service';
import { ToastService } from '../../shared/toast.service';

type SortField = keyof ClienteTarjetaRow | '';
type SortDir = 'asc' | 'desc';

interface ClienteGroup {
  cliente: ClienteTarjetaRow;
  tarjetas: ClienteTarjetaRow[];
}

interface ImportResult {
  exitosos: number;
  errores: number;
  detalleErrores: string[];
}

interface ImportModalState {
  visible: boolean;
  sellos: Sello[];
  selloId: number | null;
  cargandoSellos: boolean;
}

@Component({
  selector: 'app-clientes-tarjetas-list',
  imports: [FormsModule, RouterLink, RowMenuComponent, CardBrandComponent],
  templateUrl: './clientes-tarjetas-list.component.html',
  styleUrl: './clientes-tarjetas-list.component.scss',
})
export class ClientesTarjetasListComponent implements OnInit {
  private svc = inject(ClientesTarjetasService);
  private clienteService = inject(ClienteService);
  private tarjetaService = inject(TarjetaService);
  private router = inject(Router);
  private exportService = inject(ExcelExportService);
  private toastService  = inject(ToastService);

  @ViewChild('fileInput') fileInput!: ElementRef<HTMLInputElement>;

  rows    = this.svc.rows;
  loading = this.svc.loading;
  error   = this.svc.error;

  searchText  = signal('');
  sortField   = signal<SortField>('');
  sortDir     = signal<SortDir>('asc');
  actionError = signal<string | null>(null);

  importModal = signal<ImportModalState>({
    visible: false,
    sellos: [],
    selloId: null,
    cargandoSellos: false,
  });
  importando   = signal(false);
  importResult = signal<ImportResult | null>(null);

  // Filas planas filtradas por texto (sin sort): base para grupos y para exportación
  private filteredFlat = computed(() => {
    const term = this.searchText().trim().toLowerCase();
    if (!term) return this.rows();
    return this.rows().filter(r => {
      const haystack = [
        r.NombreRazonSocial,
        r.TipoDocumento,
        r.NumeroDocumento ?? '',
        r.Email,
        r.Telefono ?? '',
        r.Ultimos4Digitos ?? '',
        r.NumeroAdhesion ?? '',
        r.SelloNombre ?? '',
        r.FechaVencimiento ?? '',
      ].join(' ').toLowerCase();
      return haystack.includes(term);
    });
  });

  // Lista plana con sort aplicado: usada solo para exportación a Excel
  filteredRows = computed(() => {
    const field = this.sortField();
    if (!field) return this.filteredFlat();
    const dir = this.sortDir() === 'asc' ? 1 : -1;
    return [...this.filteredFlat()].sort((a, b) => {
      const av = String(a[field] ?? '').toLowerCase();
      const bv = String(b[field] ?? '').toLowerCase();
      return av < bv ? -dir : av > bv ? dir : 0;
    });
  });

  // Grupos para renderizado: agrupa por titular, sort aplicado por nivel semántico
  groupedRows = computed((): ClienteGroup[] => {
    const field = this.sortField();
    const dir = this.sortDir() === 'asc' ? 1 : -1;

    // Campos que pertenecen al titular (sort ordena grupos)
    const clienteFields = new Set<SortField>(['NombreRazonSocial', 'TipoDocumento', 'NumeroDocumento', 'Email']);

    // Agrupar por IdCliente (preservando orden de llegada del backend)
    const map = new Map<number, ClienteGroup>();
    for (const row of this.filteredFlat()) {
      const existing = map.get(row.IdCliente);
      if (existing) {
        existing.tarjetas.push(row);
      } else {
        map.set(row.IdCliente, { cliente: row, tarjetas: [row] });
      }
    }

    let groups = Array.from(map.values());

    if (field) {
      if (clienteFields.has(field)) {
        // Ordenar grupos por el campo del titular
        groups = groups.sort((a, b) => {
          const av = String(a.cliente[field] ?? '').toLowerCase();
          const bv = String(b.cliente[field] ?? '').toLowerCase();
          return av < bv ? -dir : av > bv ? dir : 0;
        });
      } else {
        // Ordenar tarjetas dentro de cada grupo por el campo de tarjeta
        for (const g of groups) {
          g.tarjetas.sort((a, b) => {
            const av = String(a[field] ?? '').toLowerCase();
            const bv = String(b[field] ?? '').toLowerCase();
            return av < bv ? -dir : av > bv ? dir : 0;
          });
        }
      }
    }

    return groups;
  });

  ngOnInit(): void {
    this.svc.load();
  }

  setSort(field: SortField): void {
    if (this.sortField() === field) {
      this.sortDir.update(d => d === 'asc' ? 'desc' : 'asc');
    } else {
      this.sortField.set(field);
      this.sortDir.set('asc');
    }
  }

  sortIcon(field: SortField): string {
    if (this.sortField() !== field) return '↕';
    return this.sortDir() === 'asc' ? '↑' : '↓';
  }

  toggleClienteActivo(row: ClienteTarjetaRow): void {
    this.actionError.set(null);
    this.clienteService.setActivo(row.IdCliente, !row.ClienteActivo).subscribe({
      next: () => this.svc.load(),
      error: (err) => this.actionError.set(String(err)),
    });
  }

  toggleTarjetaActiva(row: ClienteTarjetaRow): void {
    if (!row.IdTarjeta) return;
    this.actionError.set(null);
    this.tarjetaService.setActiva(row.IdTarjeta, !row.TarjetaActiva).subscribe({
      next: () => this.svc.load(),
      error: (err) => this.actionError.set(String(err)),
    });
  }

  deleteCliente(row: ClienteTarjetaRow): void {
    if (!confirm(`¿Eliminar el cliente "${row.NombreRazonSocial}"?`)) return;
    this.actionError.set(null);
    this.clienteService.delete(row.IdCliente).subscribe({
      next: () => this.svc.load(),
      error: (err) => this.actionError.set(String(err)),
    });
  }

  deleteTarjeta(row: ClienteTarjetaRow): void {
    if (!row.IdTarjeta) return;
    if (!confirm(`¿Eliminar la tarjeta **** ${row.Ultimos4Digitos}?`)) return;
    this.actionError.set(null);
    this.tarjetaService.delete(row.IdTarjeta).subscribe({
      next: () => this.svc.load(),
      error: (err) => this.actionError.set(String(err)),
    });
  }

  nuevaTarjetaParaCliente(idCliente: number): void {
    this.router.navigate(['/tarjetas/create'], {
      queryParams: { idCliente, returnUrl: '/clientes-tarjetas' },
    });
  }

  buildActions(row: ClienteTarjetaRow, isFirst: boolean): RowAction[] {
    const actions: RowAction[] = [];

    // Acciones de cliente (solo en la primera fila del grupo)
    if (isFirst) {
      actions.push({
        label: 'Editar cliente',
        routerLink: ['/clientes/edit', row.IdCliente],
      });
      actions.push({
        label: row.ClienteActivo ? 'Desactivar cliente' : 'Activar cliente',
        click: () => this.toggleClienteActivo(row),
      });
      actions.push({
        label: 'Nueva tarjeta',
        click: () => this.nuevaTarjetaParaCliente(row.IdCliente),
      });
      actions.push({
        label: 'Gestionar adhesiones',
        click: () => this.router.navigate(['/adhesiones'], {
          queryParams: { idCliente: row.IdCliente, returnUrl: '/clientes-tarjetas' },
        }),
      });
      actions.push({
        label: 'Eliminar cliente',
        click: () => this.deleteCliente(row),
        danger: true,
      });
    }

    // Acciones de tarjeta
    if (row.IdTarjeta) {
      actions.push({
        label: 'Editar tarjeta',
        click: () => this.router.navigate(['/tarjetas/edit', row.IdTarjeta], {
          queryParams: { returnUrl: '/clientes-tarjetas' },
        }),
      });
      actions.push({
        label: row.TarjetaActiva ? 'Desactivar tarjeta' : 'Activar tarjeta',
        click: () => this.toggleTarjetaActiva(row),
      });
      actions.push({
        label: 'Eliminar tarjeta',
        click: () => this.deleteTarjeta(row),
        danger: true,
      });
    }

    return actions;
  }

  // ─── Importación desde Excel ────────────────────────────────────────────────

  async abrirModalImport(): Promise<void> {
    this.importResult.set(null);
    this.actionError.set(null);
    this.importModal.update(s => ({ ...s, visible: true, cargandoSellos: true, selloId: null }));
    try {
      const sellos = await tauriInvoke<Sello[]>('get_sellos');
      this.importModal.update(s => ({ ...s, sellos, cargandoSellos: false }));
    } catch (err) {
      this.importModal.update(s => ({ ...s, visible: false, cargandoSellos: false }));
      this.actionError.set(`Error al cargar sellos: ${err}`);
    }
  }

  cerrarModalImport(): void {
    this.importModal.update(s => ({ ...s, visible: false }));
  }

  confirmarSello(): void {
    if (!this.importModal().selloId) return;
    this.cerrarModalImport();
    this.fileInput.nativeElement.value = '';
    this.fileInput.nativeElement.click();
  }

  async descargarTemplate(): Promise<void> {
    const selloId = this.importModal().selloId;
    if (!selloId) return;

    try {
      const base64 = await tauriInvoke<string>('generar_template_importacion_clientes', { selloId });
      const sello = this.importModal().sellos.find(s => s.IdSello === selloId);
      const filename = `template_importacion_${sello?.Nombre.toLowerCase() || 'sello'}.xlsx`;
      this.exportService.descargarBase64(base64, filename);
      this.toastService.show({ message: 'Template descargado correctamente', type: 'success' });
    } catch (err) {
      this.toastService.show({ message: `Error al descargar template: ${err}`, type: 'error' });
    }
  }

  onFileSelected(event: Event): void {
    const file = (event.target as HTMLInputElement).files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = async (e) => {
      this.importando.set(true);
      this.importResult.set(null);

      try {
        const data = new Uint8Array(e.target?.result as ArrayBuffer);
        const workbook = XLSX.read(data, { type: 'array' });
        const sheet = workbook.Sheets[workbook.SheetNames[0]];
        const rows: Record<string, unknown>[] = XLSX.utils.sheet_to_json(sheet);

        const selloId = this.importModal().selloId!;

        let clientes = rows.map(row => ({
          nombre: String(row['S_Nom_Clie'] ?? '').trim(),
          email: row['S_Email'] ? String(row['S_Email']).trim() : null,
          telefono: row['N_Tel'] ? String(row['N_Tel']).trim() : null,
          tipoDocumento: null as string | null,
          numeroDocumento: null as string | null,
          tarjeta: {
            numero: String(row['tarjeta'] ?? '').padStart(16, '0'),
            selloId,
            fechaVencimiento: this.parsearFecha(String(row['venctarjeta'] ?? '')),
            nroSocio: row['nro_socio'] ? String(row['nro_socio']).trim() : null,
          },
        }));

        try {
          const result = await tauriInvoke<ImportResult>('importar_clientes', { clientes });
          this.importResult.set(result);
          if (result.exitosos > 0) {
            this.svc.load();
          }
        } finally {
          // Limpiar PANs de memoria una vez enviados a Tauri
          clientes.forEach(c => { c.tarjeta.numero = ''; });
          clientes = [];
        }
      } catch (err) {
        this.actionError.set(`Error al procesar el archivo: ${err}`);
      } finally {
        this.importando.set(false);
      }
    };
    reader.readAsArrayBuffer(file);
  }

  parsearFecha(raw: string): string {
    if (!raw) return '';
    const [datePart] = raw.split(' ');
    const parts = datePart.split('/');
    if (parts.length !== 3) return '';
    const [mm, dd, yy] = parts;
    const year = parseInt(yy, 10) + 2000;
    return `${year}-${mm.padStart(2, '0')}-${dd.padStart(2, '0')}`;
  }

  async exportarExcel(): Promise<void> {
    const rows = this.filteredRows().map(r => ({
      'Cliente': r.NombreRazonSocial,
      'Tipo Doc.': r.TipoDocumento,
      'Nro. Documento': r.NumeroDocumento ?? '',
      'Email': r.Email,
      'Teléfono': r.Telefono ?? '',
      'Últimos 4': r.Ultimos4Digitos ?? '',
      'Sello': r.SelloNombre ?? '',
      'Vto. Tarjeta': r.FechaVencimiento ?? '',
      'Cliente Activo': r.ClienteActivo ? 'Sí' : 'No',
      'Tarjeta Activa': r.TarjetaActiva ? 'Sí' : 'No',
    }));
    try {
      const path = await this.exportService.exportToExcel(rows, `clientes_tarjetas_${this.exportService.today()}.xlsx`);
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
