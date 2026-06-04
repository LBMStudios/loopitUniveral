import { Injectable } from '@angular/core';
import { tauriInvoke } from '../core/invoke';
import { Contrato } from '../models/contrato';
import { Debito } from '../models/debito';
import { ArchivoEnvio } from '../models/archivo';
import { Tarjeta } from '../models/tarjeta';
import { Sello } from '../models/sello';

// ── Helpers ──────────────────────────────────────────────────────────────────

function addMonths(anioMes: string, delta: number): string {
  const [y, m] = anioMes.split('-').map(Number);
  const d = new Date(y, m - 1 + delta, 1);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
}

const MESES_CORTOS = ['Ene', 'Feb', 'Mar', 'Abr', 'May', 'Jun', 'Jul', 'Ago', 'Sep', 'Oct', 'Nov', 'Dic'];
const MESES_LARGOS = ['Enero', 'Febrero', 'Marzo', 'Abril', 'Mayo', 'Junio',
  'Julio', 'Agosto', 'Septiembre', 'Octubre', 'Noviembre', 'Diciembre'];

function mesLabelCorto(anioMes: string): string {
  const [y, m] = anioMes.split('-').map(Number);
  return `${MESES_CORTOS[m - 1]} ${String(y).slice(2)}`;
}

export function mesLabelLargo(anioMes: string): string {
  const [y, m] = anioMes.split('-').map(Number);
  return `${MESES_LARGOS[m - 1]} ${y}`;
}

// "YYYY-MM" → "MM/YYYY"
function formatVtoTarjeta(anioMes: string): string {
  const [y, m] = anioMes.split('-');
  return `${m}/${y}`;
}

// "YYYY-MM-DD" → "MM/YYYY"
function formatVigHasta(fecha?: string): string {
  if (!fecha) return '—';
  const parts = fecha.split('-');
  return `${parts[1]}/${parts[0]}`;
}

// "YYYY-MM-DD" → "YYYY-MM"
function fechaToAnioMes(fecha?: string): string | null {
  if (!fecha) return null;
  return fecha.slice(0, 7);
}

// Compara dos "YYYY-MM": devuelve -1, 0, 1
function cmpAnioMes(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

// ── Interfaces públicas ───────────────────────────────────────────────────────

export interface DashboardKpis {
  // KPIs del mes (fila superior)
  debitosMes: number;
  montoMesUSD: number;
  montoMesUYU: number;
  tarjetasVencenMes: number;
  tarjetasVencenMonto: number;
  contratosFinalizanMes: number;
  contratosFinalizanMonto: number;
  // KPIs compatibles con usos existentes
  contratosActivos: number;
  debitosPendientes: number;
  debitosRechazados: number;
  archivosEnviadosMes: number;
  cantDebitosMes: number;
}

export interface DashboardKpisOps {
  debitosRechazados: number;
  montoRechazadosUSD: number;
  ingresoRiesgoUSD: number;
  tarjetasProximos30: number;
  contratosProximos30: number;
}

export interface MesData {
  mesLabel: string;
  anioMes: string;
  uyu: number;
  usd: number;
  esFuturo: boolean;
  esActual: boolean;
}

export interface SelloData {
  sello: string;
  montoUYU: number;
  montoUSD: number;
}

export interface TarjetaVenciendoMes {
  mes: string;
  anioMes: string;
  cantidad: number;
  montoUSD: number;
}

export interface ContratoFinalizandoMes {
  mes: string;
  anioMes: string;
  cantidad: number;
  montoUSD: number;
}

export interface GeneracionSello {
  sello: string;
  idSello: number;
  generado: boolean;
}

export interface AlertaDashboard {
  tipo: 'error' | 'warning' | 'info' | 'success';
  texto: string;
}

export type EstadoFila = 'activo' | 'riesgo' | 'vence' | 'pendiente';

export interface FilaDetalleOperativo {
  clienteNombre: string;
  contratoId: number;
  sello: string;
  cuotaUSD: number;
  vtoTarjeta: string;
  finContrato: string;
  estadoFila: EstadoFila;
  idContrato: number;
}

export interface DashboardData {
  kpis: DashboardKpis;
  kpisOps: DashboardKpisOps;
  debitosPorEstado: { name: string; value: number; itemStyle: { color: string } }[];
  debitosPorMes: MesData[];
  topSellosMes: SelloData[];
  debitosAlerta: Debito[];
  tarjetasVenciendoPorMes: TarjetaVenciendoMes[];
  contratosFinalizandoPorMes: ContratoFinalizandoMes[];
  generacionMes: GeneracionSello[];
  alertas: AlertaDashboard[];
  detalleOperativo: FilaDetalleOperativo[];
}

// ── Servicio ──────────────────────────────────────────────────────────────────

@Injectable({ providedIn: 'root' })
export class DashboardService {

  async loadDashboard(anioMes?: string): Promise<DashboardData> {
    const now = new Date();
    const currentAnioMes = anioMes
      ?? `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}`;

    // 13 meses: 6 pasados + actual + 6 futuros
    const meses13: string[] = [];
    for (let i = -6; i <= 6; i++) {
      meses13.push(addMonths(currentAnioMes, i));
    }

    const [contratos, debitosMes, todosDebitos, archivos, tarjetas, sellos] = await Promise.all([
      tauriInvoke<Contrato[]>('get_contratos'),
      tauriInvoke<Debito[]>('get_debitos', { filters: { AnioMes: currentAnioMes } }),
      tauriInvoke<Debito[]>('get_debitos', { filters: {} }),
      tauriInvoke<ArchivoEnvio[]>('get_archivos_envio'),
      tauriInvoke<Tarjeta[]>('get_tarjetas'),
      tauriInvoke<Sello[]>('get_sellos'),
    ]);

    // Maps para cross-reference eficiente
    const contratoMap = new Map<number, Contrato>(
      contratos.filter(c => c.IdContrato != null).map(c => [c.IdContrato!, c])
    );
    const tarjetaMap = new Map<number, Tarjeta>(
      tarjetas.filter(t => t.IdTarjeta != null).map(t => [t.IdTarjeta!, t])
    );

    // ── KPIs del mes ─────────────────────────────────────────────────────────
    const debMesVivos = debitosMes.filter(d => d.Estado !== 'Anulado');
    const montoMesUYU = debMesVivos.filter(d => d.Moneda === 'UYU').reduce((s, d) => s + d.Monto, 0);
    const montoMesUSD = debMesVivos.filter(d => d.Moneda === 'USD').reduce((s, d) => s + d.Monto, 0);
    const debitosRechazadosMes = debitosMes.filter(d => d.Estado === 'Rechazado');
    const montoRechazadosUSD = debitosRechazadosMes
      .filter(d => d.Moneda === 'USD').reduce((s, d) => s + d.Monto, 0);
    const debitosPendientes = debitosMes.filter(d => d.Estado === 'Pendiente').length;
    const archivosEnviadosMes = archivos.filter(a => a.AnioMes === currentAnioMes).length;
    const contratosActivos = contratos.filter(c => c.Activo).length;

    // ── Tarjetas que vencen (próximos 3 meses) ───────────────────────────────
    // FechaVencimiento almacenada como "YYYY-MM"
    const meses3 = [0, 1, 2].map(i => addMonths(currentAnioMes, i));

    const tarjetasVenciendoPorMes: TarjetaVenciendoMes[] = meses3.map(mes => {
      const tarsEnMes = tarjetas.filter(t => t.Activa && t.FechaVencimiento === mes);
      const idsTars = new Set(tarsEnMes.map(t => t.IdTarjeta!));
      const montoUSD = contratos
        .filter(c => c.Activo && c.Moneda === 'USD' && idsTars.has(c.IdTarjeta))
        .reduce((s, c) => s + c.Monto, 0);
      return { mes: mesLabelLargo(mes), anioMes: mes, cantidad: tarsEnMes.length, montoUSD };
    });

    const tarjetasVencenMes = tarjetasVenciendoPorMes[0].cantidad;
    const tarjetasVencenMonto = tarjetasVenciendoPorMes[0].montoUSD;
    const tarjetasProximos30 = tarjetasVenciendoPorMes.slice(0, 2).reduce((s, m) => s + m.cantidad, 0);

    // ── Contratos que finalizan (próximos 3 meses) ───────────────────────────
    // VigenciaHasta almacenada como "YYYY-MM-DD"
    const contratosFinalizandoPorMes: ContratoFinalizandoMes[] = meses3.map(mes => {
      const cFinalizan = contratos.filter(c => fechaToAnioMes(c.VigenciaHasta) === mes);
      const montoUSD = cFinalizan.filter(c => c.Moneda === 'USD').reduce((s, c) => s + c.Monto, 0);
      return { mes: mesLabelLargo(mes), anioMes: mes, cantidad: cFinalizan.length, montoUSD };
    });

    const contratosFinalizanMes = contratosFinalizandoPorMes[0].cantidad;
    const contratosFinalizanMonto = contratosFinalizandoPorMes[0].montoUSD;
    const contratosProximos30 = contratosFinalizandoPorMes.slice(0, 2).reduce((s, m) => s + m.cantidad, 0);

    // ── Ingreso en riesgo ────────────────────────────────────────────────────
    // Contratos USD activos cuya tarjeta ya venció o vence este mes,
    // o cuyo contrato finaliza en el período actual o siguiente
    const mesSiguiente = addMonths(currentAnioMes, 1);
    const tarjetasEnRiesgoIds = new Set(
      tarjetas
        .filter(t => t.Activa && cmpAnioMes(t.FechaVencimiento, currentAnioMes) <= 0)
        .map(t => t.IdTarjeta!)
    );
    const ingresoRiesgoUSD = contratos
      .filter(c => c.Activo && c.Moneda === 'USD' && (
        tarjetasEnRiesgoIds.has(c.IdTarjeta) ||
        (c.VigenciaHasta && cmpAnioMes(fechaToAnioMes(c.VigenciaHasta)!, mesSiguiente) <= 0)
      ))
      .reduce((s, c) => s + c.Monto, 0);

    // ── Débitos por estado (donut) ────────────────────────────────────────────
    const COLORES: Record<string, string> = {
      Pendiente: '#f59e0b',
      Enviado: '#16a34a',
      Debitado: '#0d9488',
      Rechazado: '#dc2626',
      Anulado: '#71717a',
    };
    const debitosPorEstado = (['Pendiente', 'Enviado', 'Debitado', 'Rechazado', 'Anulado'] as const)
      .map(estado => ({
        name: estado,
        value: debitosMes.filter(d => d.Estado === estado).length,
        itemStyle: { color: COLORES[estado] },
      }))
      .filter(e => e.value > 0);

    // ── Débitos por mes (13 meses: 6 pasados + actual + 6 futuros) ───────────
    const debitosPorMes: MesData[] = meses13.map(mes => {
      const debMes = todosDebitos.filter(d => d.AnioMes === mes && d.Estado !== 'Anulado');
      return {
        anioMes: mes,
        mesLabel: mesLabelCorto(mes),
        uyu: debMes.filter(d => d.Moneda === 'UYU').reduce((s, d) => s + d.Monto, 0),
        usd: debMes.filter(d => d.Moneda === 'USD').reduce((s, d) => s + d.Monto, 0),
        esFuturo: cmpAnioMes(mes, currentAnioMes) > 0,
        esActual: mes === currentAnioMes,
      };
    });

    // ── Top sellos mes (mantenido por compatibilidad) ─────────────────────────
    const sellosMap = new Map<string, { montoUYU: number; montoUSD: number }>();
    for (const d of debMesVivos) {
      const sello = d.SelloNombre ?? 'Sin sello';
      const entry = sellosMap.get(sello) ?? { montoUYU: 0, montoUSD: 0 };
      if (d.Moneda === 'UYU') entry.montoUYU += d.Monto;
      else entry.montoUSD += d.Monto;
      sellosMap.set(sello, entry);
    }
    const topSellosMes = [...sellosMap.entries()]
      .map(([sello, v]) => ({ sello, ...v }))
      .sort((a, b) => (b.montoUYU + b.montoUSD) - (a.montoUYU + a.montoUSD))
      .slice(0, 6);

    // ── Generación del mes por sello ──────────────────────────────────────────
    const generacionMes: GeneracionSello[] = sellos.map(s => ({
      sello: s.Nombre,
      idSello: s.IdSello,
      generado: archivos.some(a => a.IdSello === s.IdSello && a.AnioMes === currentAnioMes),
    }));

    // ── Alertas del período ───────────────────────────────────────────────────
    const alertas: AlertaDashboard[] = [];

    const tarjetasYaVencidas = tarjetas.filter(
      t => t.Activa && cmpAnioMes(t.FechaVencimiento, currentAnioMes) < 0
    );
    if (tarjetasYaVencidas.length > 0) {
      const n = tarjetasYaVencidas.length;
      alertas.push({ tipo: 'error', texto: `${n} tarjeta${n > 1 ? 's' : ''} ya vencida${n > 1 ? 's' : ''}` });
    }

    if (contratosFinalizanMes > 0) {
      const n = contratosFinalizanMes;
      alertas.push({ tipo: 'warning', texto: `${n} contrato${n > 1 ? 's' : ''} finaliza${n > 1 ? 'n' : ''} este mes` });
    }

    if (tarjetasVencenMes > 0) {
      const n = tarjetasVencenMes;
      alertas.push({ tipo: 'warning', texto: `${n} tarjeta${n > 1 ? 's' : ''} vence${n > 1 ? 'n' : ''} este mes` });
    }

    if (debitosRechazadosMes.length > 0) {
      const n = debitosRechazadosMes.length;
      alertas.push({ tipo: 'info', texto: `${n} débito${n > 1 ? 's' : ''} rechazado${n > 1 ? 's' : ''} pendiente${n > 1 ? 's' : ''} de revisión` });
    }

    const generadosCount = generacionMes.filter(g => g.generado).length;
    const pendientesArchivo = generacionMes.filter(g => !g.generado).length;
    if (generadosCount > 0) {
      alertas.push({ tipo: 'success', texto: `${generadosCount} archivo${generadosCount > 1 ? 's' : ''} generado${generadosCount > 1 ? 's' : ''} este mes` });
    }
    if (pendientesArchivo > 0 && sellos.length > 0) {
      alertas.push({ tipo: 'info', texto: `${pendientesArchivo} sello${pendientesArchivo > 1 ? 's' : ''} sin archivo generado` });
    }

    // ── Débitos con atención requerida ────────────────────────────────────────
    const debitosAlerta = debitosMes
      .filter(d => d.Estado === 'Rechazado' || d.Estado === 'Pendiente')
      .sort((a, b) => b.IdDebito - a.IdDebito)
      .slice(0, 10);

    // ── Detalle operativo del mes ─────────────────────────────────────────────
    const detalleOperativo: FilaDetalleOperativo[] = debMesVivos
      .slice(0, 20)
      .map(deb => {
        const contrato = contratoMap.get(deb.IdContrato);
        const tarjeta = contrato ? tarjetaMap.get(contrato.IdTarjeta) : undefined;
        const vtoTarjeta = tarjeta ? formatVtoTarjeta(tarjeta.FechaVencimiento) : '—';
        const finContrato = contrato ? formatVigHasta(contrato.VigenciaHasta) : '—';

        let estadoFila: EstadoFila = 'activo';
        if (tarjeta && cmpAnioMes(tarjeta.FechaVencimiento, currentAnioMes) < 0) {
          estadoFila = 'riesgo';
        } else if (tarjeta && cmpAnioMes(tarjeta.FechaVencimiento, currentAnioMes) === 0) {
          estadoFila = 'vence';
        } else if (deb.Estado === 'Pendiente') {
          estadoFila = 'pendiente';
        }

        return {
          clienteNombre: deb.ClienteNombre ?? '—',
          contratoId: deb.IdContrato,
          idContrato: deb.IdContrato,
          sello: deb.SelloNombre ?? '—',
          cuotaUSD: deb.Moneda === 'USD' ? deb.Monto : 0,
          vtoTarjeta,
          finContrato,
          estadoFila,
        };
      });

    return {
      kpis: {
        debitosMes: debMesVivos.length,
        montoMesUSD,
        montoMesUYU,
        tarjetasVencenMes,
        tarjetasVencenMonto,
        contratosFinalizanMes,
        contratosFinalizanMonto,
        contratosActivos,
        debitosPendientes,
        debitosRechazados: debitosRechazadosMes.length,
        archivosEnviadosMes,
        cantDebitosMes: debMesVivos.length,
      },
      kpisOps: {
        debitosRechazados: debitosRechazadosMes.length,
        montoRechazadosUSD,
        ingresoRiesgoUSD,
        tarjetasProximos30,
        contratosProximos30,
      },
      debitosPorEstado,
      debitosPorMes,
      topSellosMes,
      debitosAlerta,
      tarjetasVenciendoPorMes,
      contratosFinalizandoPorMes,
      generacionMes,
      alertas,
      detalleOperativo,
    };
  }
}
