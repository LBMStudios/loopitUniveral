import { Injectable } from '@angular/core';
import { save } from '@tauri-apps/plugin-dialog';
import { writeFile } from '@tauri-apps/plugin-fs';
import { tauriInvoke } from '../core/invoke';
import * as XLSX from 'xlsx';

@Injectable({ providedIn: 'root' })
export class ExcelExportService {

  async exportToExcel(rows: any[], filename: string): Promise<string | null> {
    try {
      const worksheet = XLSX.utils.json_to_sheet(rows);
      const workbook = XLSX.utils.book_new();
      XLSX.utils.book_append_sheet(workbook, worksheet, 'Datos');

      const excelBuffer = XLSX.write(workbook, { bookType: 'xlsx', type: 'array' });
      const bytes = new Uint8Array(excelBuffer);

      const path = await save({
        defaultPath: filename,
        filters: [{ name: 'Excel', extensions: ['xlsx'] }],
      });

      if (!path) return null;

      await writeFile(path, bytes);
      return path;
    } catch (error) {
      console.error('Error al exportar Excel:', error);
      throw error;
    }
  }

  async descargarBase64(base64: string, filename: string): Promise<string | null> {
    try {
      const path = await save({
        defaultPath: filename,
        filters: [{ name: 'Excel', extensions: ['xlsx'] }],
      });

      if (!path) return null;

      const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
      await writeFile(path, bytes);
      return path;
    } catch (error) {
      console.error('Error al descargar base64:', error);
      throw error;
    }
  }


  today(): string {
    const d = new Date();
    const year = d.getFullYear();
    const month = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${year}${month}${day}`;
  }

  async abrirArchivo(path: string): Promise<void> {
    await tauriInvoke('abrir_path', { path });
  }

  async abrirCarpeta(path: string): Promise<void> {
    // Normalizar barras para compatibilidad
    const normalizedPath = path.replace(/\\/g, '/');
    const lastSlash = normalizedPath.lastIndexOf('/');
    if (lastSlash !== -1) {
      const dir = path.substring(0, lastSlash);
      await tauriInvoke('abrir_path', { path: dir });
    }
  }
}
