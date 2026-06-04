import { Component, inject } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { SelloService } from '../../services/sello.service';

@Component({
    selector: 'app-sello-create',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './sello-create.component.html',
    styleUrl: './sello-create.component.scss'
})
export class SelloCreateComponent {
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

  error: string | null = null;

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) return;
    const value = this.form.getRawValue();
    this.selloService.create(value).subscribe({
      next: () => this.router.navigate(['/sellos']),
      error: (err: any) => (this.error = err.message || 'Error al crear sello'),
    });
  }
}
