import { Component, inject, OnInit, signal, computed } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { DecimalPipe } from '@angular/common';
import { GeneracionArchivosService } from '../../services/generacion-archivos.service';
import { ArchivoService } from '../../services/archivo.service';
import { ToastService } from '../../shared/toast.service';
import { ResumeDebitoSello } from '../../models/resumen-debito-sello';
import { GenerarEnvioResponse } from '../../models/archivo';

@Component({
  selector: 'app-generacion-archivos',
  imports: [FormsModule, DecimalPipe],
  templateUrl: './generacion-archivos.component.html',
  styleUrl: './generacion-archivos.component.scss',
})
export class GeneracionArchivosComponent implements OnInit {
  private service      = inject(GeneracionArchivosService);
  private archivoSvc   = inject(ArchivoService);
  private toast        = inject(ToastService);

  resumenes = this.service.resumenes;
  loading   = this.service.loading;
  error     = this.service.error;

  /** Valor del input[type=month]: "YYYY-MM" */
  periodoInput = signal(this.#currentMonthValue());

  /** Total global del período: suma de todos los sellos. */
  totalGlobal = computed(() =>
    this.resumenes().reduce((acc, r) => acc + r.TotalImporte, 0),
  );

  generandoOdoo = signal(false);
  generandoSello = signal<number | null>(null);

  ngOnInit(): void {
    this.cargar();
  }

  onPeriodoChange(value: string): void {
    this.periodoInput.set(value);
    if (value) this.cargar();
  }

  cargar(): void {
    const periodo = this.periodoInput();
    if (!periodo) return;
    this.service.loadResumenes(periodo);
  }

  async generarArchivo(resumen: ResumeDebitoSello): Promise<void> {
    if (this.generandoSello() !== null) return;
    const [anio, mes] = this.periodoInput().split('-').map(Number);
    this.generandoSello.set(resumen.IdSello);
    try {
      await new Promise<GenerarEnvioResponse>((resolve, reject) => {
        this.archivoSvc.generar({ anio, mes, idSello: resumen.IdSello }).subscribe({
          next: resolve,
          error: reject,
        });
      }).then((res: GenerarEnvioResponse) => {
        this.toast.show({
          type: 'success',
          message: `Archivo generado para ${resumen.SelloNombre}: ${res.CantidadDebitos} débito(s), $${res.MontoTotal.toFixed(2)}. Disponible en Envíos.`,
        });
        this.cargar();
      });
    } catch (err: unknown) {
      this.toast.show({ type: 'error', message: String(err) });
    } finally {
      this.generandoSello.set(null);
    }
  }

  async generarArchivoOdoo(): Promise<void> {
    const periodo = this.periodoInput();
    if (!periodo) return;
    this.generandoOdoo.set(true);
    try {
      const path = await this.service.generarExcelOdoo(periodo);
      if (path) {
        this.toast.show({ type: 'success', message: `Excel Odoo guardado. Batch registrado en Envíos.` });
      } else {
        this.toast.show({ type: 'success', message: `Batch Odoo creado para ${periodo}. Puede descargarlo desde la pantalla de Envíos.` });
      }
      this.cargar();
    } catch (err: unknown) {
      this.toast.show({ type: 'error', message: String(err) });
    } finally {
      this.generandoOdoo.set(false);
    }
  }

  /** Retorna el mes actual en formato "YYYY-MM" para el input. */
  #currentMonthValue(): string {
    const now = new Date();
    const mm = String(now.getMonth() + 1).padStart(2, '0');
    return `${now.getFullYear()}-${mm}`;
  }
}
