import { Component, OnInit, inject, signal, computed } from '@angular/core';
import { RouterLink } from '@angular/router';
import { NgxEchartsDirective } from 'ngx-echarts';
import { AuthService } from '../../services/auth.service';
import { CardBrandComponent } from '../../shared/card-brand/card-brand.component';
import {
  DashboardService,
  DashboardData,
  EstadoFila,
  mesLabelLargo,
} from '../../services/dashboard.service';
import type { EChartsOption } from 'echarts';

function fmtNum(v: number): string {
  if (v === 0) return '0';
  if (v >= 1_000_000) return `${(v / 1_000_000).toFixed(1)}M`;
  if (v >= 1_000) return `${(v / 1_000).toFixed(0)}K`;
  return v.toFixed(0);
}

function nowAnioMes(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
}

function addMonths(anioMes: string, delta: number): string {
  const [y, m] = anioMes.split('-').map(Number);
  const d = new Date(y, m - 1 + delta, 1);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
}

@Component({
  selector: 'app-home',
  imports: [NgxEchartsDirective, RouterLink, CardBrandComponent],
  templateUrl: './home.component.html',
  styleUrl: './home.component.scss'
})
export class HomeComponent implements OnInit {
  private dashboardService = inject(DashboardService);
  authService = inject(AuthService);

  loading = signal(true);
  error = signal<string | null>(null);
  data = signal<DashboardData | null>(null);
  selectedAnioMes = signal(nowAnioMes());

  readonly todayAnioMes = nowAnioMes();

  get d() { return this.data(); }

  get greeting(): string {
    const h = new Date().getHours();
    if (h < 12) return 'Buenos días';
    if (h < 19) return 'Buenas tardes';
    return 'Buenas noches';
  }

  currentMonthLabel = computed(() => mesLabelLargo(this.selectedAnioMes()));
  isCurrentMonth = computed(() => this.selectedAnioMes() === this.todayAnioMes);

  prevMonth(): void {
    this.selectedAnioMes.update(m => addMonths(m, -1));
    this.reloadDashboard();
  }

  nextMonth(): void {
    this.selectedAnioMes.update(m => addMonths(m, 1));
    this.reloadDashboard();
  }

  goToToday(): void {
    this.selectedAnioMes.set(this.todayAnioMes);
    this.reloadDashboard();
  }

  private async reloadDashboard(): Promise<void> {
    this.loading.set(true);
    this.error.set(null);
    try {
      const data = await this.dashboardService.loadDashboard(this.selectedAnioMes());
      this.data.set(data);
    } catch {
      this.error.set('Error al cargar el dashboard. Intentá de nuevo más tarde.');
    } finally {
      this.loading.set(false);
    }
  }

  ngOnInit(): void {
    this.reloadDashboard();
  }

  fmtMoney(value: number, moneda: 'UYU' | 'USD'): string {
    if (value === 0) return '—';
    return moneda === 'UYU'
      ? `$ ${value.toLocaleString('es-UY', { maximumFractionDigits: 0 })}`
      : `U$S ${value.toLocaleString('es-UY', { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
  }

  fmtMoneyUSD(value: number): string {
    if (value === 0) return '—';
    return `U$S ${value.toLocaleString('es-UY', { maximumFractionDigits: 0 })}`;
  }

  estadoFilaClass(estadoFila: EstadoFila): string {
    const map: Record<EstadoFila, string> = {
      activo: 'badge--green',
      riesgo: 'badge--red',
      vence: 'badge--amber',
      pendiente: 'badge--amber',
    };
    return `badge ${map[estadoFila]}`;
  }

  estadoFilaLabel(estadoFila: EstadoFila): string {
    const map: Record<EstadoFila, string> = {
      activo: 'Activo',
      riesgo: 'Riesgo',
      vence: 'Vence',
      pendiente: 'Pendiente',
    };
    return map[estadoFila];
  }

  estadoDebito(estado: string): string {
    const map: Record<string, string> = {
      Pendiente: 'badge--amber',
      Enviado: 'badge--green',
      Debitado: 'badge--teal',
      Rechazado: 'badge--red',
      Anulado: 'badge--gray',
    };
    return `badge ${map[estado] ?? ''}`;
  }

  donutOptions = computed<EChartsOption>(() => {
    const d = this.data();
    if (!d) return {};
    return {
      tooltip: {
        trigger: 'item',
        formatter: '{b}: <b>{c}</b> ({d}%)',
        backgroundColor: '#fff',
        borderColor: '#e4e4e7',
        borderWidth: 1,
        textStyle: { color: '#27272a' },
      },
      legend: {
        bottom: '4%',
        left: 'center',
        textStyle: { color: '#3f3f46', fontSize: 12 },
        icon: 'circle',
        itemWidth: 10,
        itemHeight: 10,
      },
      series: [
        {
          name: 'Estado',
          type: 'pie',
          radius: ['48%', '72%'],
          center: ['50%', '44%'],
          avoidLabelOverlap: false,
          itemStyle: { borderRadius: 6, borderColor: '#fff', borderWidth: 2 },
          label: { show: false },
          emphasis: {
            label: {
              show: true,
              fontSize: 15,
              fontWeight: 'bold',
              formatter: '{b}\n{c}',
            },
            itemStyle: { shadowBlur: 8, shadowColor: 'rgba(0,0,0,0.15)' },
          },
          labelLine: { show: false },
          data: d.debitosPorEstado,
        },
      ],
    };
  });

  barOptions = computed<EChartsOption>(() => {
    const d = this.data();
    if (!d) return {};
    return {
      tooltip: {
        trigger: 'axis',
        axisPointer: { type: 'shadow' },
        backgroundColor: '#fff',
        borderColor: '#e4e4e7',
        borderWidth: 1,
        textStyle: { color: '#27272a' },
        // eslint-disable-next-line @typescript-eslint/no-explicit-any
        formatter: (params: any) => {
          let html = `<b>${params[0].axisValue}</b><br/>`;
          for (const p of params) {
            if (p.value > 0) {
              html += `${p.marker}${p.seriesName}: <b>${fmtNum(p.value)}</b><br/>`;
            }
          }
          return html;
        },
      },
      legend: {
        bottom: 0,
        textStyle: { color: '#3f3f46', fontSize: 12 },
        icon: 'circle',
        itemWidth: 10,
        itemHeight: 10,
      },
      grid: { left: '2%', right: '2%', bottom: '14%', top: '6%', containLabel: true },
      xAxis: {
        type: 'category',
        data: d.debitosPorMes.map(m => m.mesLabel),
        axisLabel: { color: '#71717a', fontSize: 10, rotate: 30 },
        axisLine: { lineStyle: { color: '#e4e4e7' } },
        axisTick: { show: false },
      },
      yAxis: {
        type: 'value',
        axisLabel: {
          color: '#71717a',
          fontSize: 10,
          // eslint-disable-next-line @typescript-eslint/no-explicit-any
          formatter: (v: any) => fmtNum(v),
        },
        splitLine: { lineStyle: { color: '#f4f4f5' } },
      },
      series: [
        {
          name: 'UYU',
          type: 'bar',
          barMaxWidth: 20,
          data: d.debitosPorMes.map(m => ({
            value: m.uyu,
            itemStyle: {
              color: m.esFuturo ? '#c7d2fe' : '#2563eb',
              borderRadius: [4, 4, 0, 0],
              opacity: m.esFuturo ? 0.75 : 1,
            },
          })),
        },
        {
          name: 'USD',
          type: 'bar',
          barMaxWidth: 20,
          data: d.debitosPorMes.map(m => ({
            value: m.usd,
            itemStyle: {
              color: m.esFuturo ? '#99f6e4' : '#0d9488',
              borderRadius: [4, 4, 0, 0],
              opacity: m.esFuturo ? 0.75 : 1,
            },
          })),
        },
      ],
    };
  });
}
