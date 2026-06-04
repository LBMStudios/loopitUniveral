import { Component, inject, OnInit } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { SelloService } from '../../services/sello.service';

@Component({
    selector: 'app-sello-edit',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './sello-edit.component.html',
    styleUrl: './sello-edit.component.scss'
})
export class SelloEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private fb = inject(FormBuilder);
  private selloService = inject(SelloService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    Nombre:      ['', Validators.required],
    CodPesos:    [null],
    CodDolares:  [null],
    CodEmpresa:  [null],
    CodSucursal: [null],
    DiaCorte:    [null],
    DiaEnvioTxt: [null],
  });

  loading = true;
  error: string | null = null;

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/sellos']);
      return;
    }
    this.selloService.getById(id).subscribe({
      next: (s) => {
        this.form.patchValue({
          Nombre:      s.Nombre,
          CodPesos:    s.CodPesos ?? null,
          CodDolares:  s.CodDolares ?? null,
          CodEmpresa:  s.CodEmpresa ?? null,
          CodSucursal: s.CodSucursal ?? null,
          DiaCorte:    s.DiaCorte ?? null,
          DiaEnvioTxt: s.DiaEnvioTxt ?? null,
        });
        this.loading = false;
      },
      error: (err) => {
        this.error = err.message || 'Error al cargar sello';
        this.loading = false;
      },
    });
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const id = Number(this.route.snapshot.paramMap.get('id'));
    const value = this.form.getRawValue();
    this.selloService.update(id, value).subscribe({
      next: () => this.router.navigate(['/sellos']),
      error: (err) => (this.error = err.message || 'Error al actualizar sello'),
    });
  }
}
