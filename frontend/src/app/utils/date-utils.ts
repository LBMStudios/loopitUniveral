/**
 * Suma `months` meses a una fecha YYYY-MM-DD con clamping de fin de mes.
 * Ej: addMonths('2025-01-31', 1) => '2025-02-28'
 * No usa toISOString() para evitar problemas de timezone.
 */
export function addMonths(dateStr: string, months: number): string {
  const [y, m, d] = dateStr.split('-').map(Number);
  const targetMonth = m - 1 + months; // 0-based
  const targetYear = y + Math.floor(targetMonth / 12);
  const targetMon = ((targetMonth % 12) + 12) % 12; // 0-based
  const lastDay = new Date(targetYear, targetMon + 1, 0).getDate();
  const clampedDay = Math.min(d, lastDay);
  const mm = String(targetMon + 1).padStart(2, '0');
  const dd = String(clampedDay).padStart(2, '0');
  return `${targetYear}-${mm}-${dd}`;
}
