import { Component, inject, OnInit } from '@angular/core';

import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { SelloService } from '../../services/sello.service';

@Component({
    selector: 'app-sello-delete',
    imports: [RouterLink],
    templateUrl: './sello-delete.component.html',
    styleUrl: './sello-delete.component.scss'
})
export class SelloDeleteComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private selloService = inject(SelloService);
  private router = inject(Router);

  selloName: string | null = null;
  loading = true;
  error: string | null = null;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/sellos']);
      return;
    }
    this.selloService.getById(id).subscribe({
      next: (s: any) => {
        this.selloName = s.Nombre;
        this.loading = false;
      },
      error: () => {
        this.loading = false;
        this.error = 'No se pudo cargar el sello';
      },
    });
  }

  confirmDelete(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    this.selloService.delete(id).subscribe({
      next: () => this.router.navigate(['/sellos']),
      error: (err: any) => (this.error = err.message || 'Error al eliminar sello'),
    });
  }
}
