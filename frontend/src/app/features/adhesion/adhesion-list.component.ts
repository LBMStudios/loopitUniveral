import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { ActivatedRoute, Router } from '@angular/router';
import { AdhesionService } from '../../services/adhesion.service';
import { SelloService } from '../../services/sello.service';
import { TarjetaService } from '../../services/tarjeta.service';
import { ClienteService } from '../../services/cliente.service';
import { AdhesionDebito } from '../../models/adhesion-debito';
import { RowMenuComponent, RowAction } from '../../shared/row-menu/row-menu.component';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';

interface FormData {
  NumeroAdhesion: string;
  IdSello: number | null;
  IdTarjeta: number | null;
}

@Component({
  selector: 'app-adhesion-list',
  imports: [FormsModule, RowMenuComponent, CardBrandComponent],
  templateUrl: './adhesion-list.component.html',
  styleUrl: './adhesion-list.component.scss',
})
export class AdhesionListComponent implements OnInit {
  private adhesionService = inject(AdhesionService);
  private selloService    = inject(SelloService);
  private tarjetaService  = inject(TarjetaService);
  private clienteService  = inject(ClienteService);
  private route           = inject(ActivatedRoute);
  private router          = inject(Router);

  idCliente     = signal(0);
  clienteNombre = signal('');
  returnUrl     = '/clientes-tarjetas';

  adhesiones     = this.adhesionService.adhesiones;
  loading        = this.adhesionService.loading;
  error          = this.adhesionService.error;
  sellos         = this.selloService.sellos;
  tarjetasCliente = this.tarjetaService.tarjetas;

  formVisible = signal(false);
  editingId   = signal<number | null>(null);
  formError   = signal<string | null>(null);
  saving      = signal(false);
  searchText  = signal('');

  formData = signal<FormData>({ NumeroAdhesion: '', IdSello: null, IdTarjeta: null });

  formInvalid = computed(() => {
    const d = this.formData();
    return !d.NumeroAdhesion.trim() || d.IdSello === null;
  });

  filteredAdhesiones = computed(() => {
    const term = this.searchText().trim().toLowerCase();
    if (!term) return this.adhesiones();
    return this.adhesiones().filter(a => {
      const haystack = [a.NumeroAdhesion, a.SelloNombre, a.Estado].join(' ').toLowerCase();
      return haystack.includes(term);
    });
  });

  ngOnInit(): void {
    const qp = this.route.snapshot.queryParamMap;
    const id = Number(qp.get('idCliente'));
    this.returnUrl = qp.get('returnUrl') ?? '/clientes-tarjetas';
    this.idCliente.set(id);

    this.selloService.loadSellos();
    this.tarjetaService.loadTarjetas(id);
    this.adhesionService.loadAdhesiones(id);

    this.clienteService.getById(id).subscribe({
      next: c => this.clienteNombre.set(c.NombreRazonSocial),
      error: () => {},
    });
  }

  abrirFormNuevo(): void {
    this.editingId.set(null);
    this.formData.set({ NumeroAdhesion: '', IdSello: null, IdTarjeta: null });
    this.formError.set(null);
    this.formVisible.set(true);
  }

  abrirFormEditar(a: AdhesionDebito): void {
    this.editingId.set(a.IdAdhesion);
    this.formData.set({
      NumeroAdhesion: a.NumeroAdhesion,
      IdSello: a.IdSello,
      IdTarjeta: a.IdTarjeta ?? null,
    });
    this.formError.set(null);
    this.formVisible.set(true);
  }

  cancelarForm(): void {
    this.formVisible.set(false);
  }

  guardar(): void {
    const data = this.formData();
    if (!data.NumeroAdhesion.trim() || data.IdSello === null) return;

    this.saving.set(true);
    this.formError.set(null);
    const editingId = this.editingId();

    const op = editingId === null
      ? this.adhesionService.create({
          IdCliente: this.idCliente(),
          NumeroAdhesion: data.NumeroAdhesion.trim(),
          IdSello: data.IdSello,
          IdTarjeta: data.IdTarjeta ?? undefined,
        })
      : this.adhesionService.update(editingId, {
          NumeroAdhesion: data.NumeroAdhesion.trim(),
          IdSello: data.IdSello,
          IdTarjeta: data.IdTarjeta ?? undefined,
        });

    op.subscribe({
      next: () => {
        this.saving.set(false);
        this.formVisible.set(false);
        this.adhesionService.loadAdhesiones(this.idCliente());
      },
      error: (err) => {
        this.saving.set(false);
        this.formError.set(String(err));
      },
    });
  }

  toggleActiva(a: AdhesionDebito): void {
    this.adhesionService.setActiva(a.IdAdhesion, a.Estado === 'Inactiva').subscribe({
      next: () => this.adhesionService.loadAdhesiones(this.idCliente()),
      error: (err) => this.formError.set(String(err)),
    });
  }

  eliminar(a: AdhesionDebito): void {
    if (!confirm(`¿Eliminar la adhesión "${a.NumeroAdhesion}"?`)) return;
    this.adhesionService.delete(a.IdAdhesion).subscribe({
      next: () => this.adhesionService.loadAdhesiones(this.idCliente()),
      error: (err) => this.formError.set(String(err)),
    });
  }

  rowActions(a: AdhesionDebito): RowAction[] {
    return [
      { label: 'Editar', click: () => this.abrirFormEditar(a) },
      { label: a.Estado === 'Activa' ? 'Desactivar' : 'Activar', click: () => this.toggleActiva(a) },
      { label: 'Eliminar', click: () => this.eliminar(a), danger: true },
    ];
  }

  volver(): void {
    this.router.navigateByUrl(this.returnUrl);
  }
}
