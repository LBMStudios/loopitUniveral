import { Component, inject, OnInit } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators, AbstractControl, ValidationErrors } from '@angular/forms';
import { ActivatedRoute, Router, RouterLink } from '@angular/router';
import { UsuarioService } from '../../services/usuario.service';

@Component({
    selector: 'app-usuario-edit',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './usuario-edit.component.html',
    styleUrl: './usuario-edit.component.scss'
})
export class UsuarioEditComponent implements OnInit {
  private route = inject(ActivatedRoute);
  private fb = inject(FormBuilder);
  private usuarioService = inject(UsuarioService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    NombreCompleto: ['', Validators.required],
    Password: [''],
    ConfirmPassword: [''],
  }, { validators: this.passwordsMatchValidator });

  loading = true;
  error: string | null = null;
  username = '';

  passwordsMatchValidator(group: AbstractControl): ValidationErrors | null {
    const password = group.get('Password')?.value;
    const confirm = group.get('ConfirmPassword')?.value;
    if (!password && !confirm) return null;
    return password === confirm ? null : { passwordsMismatch: true };
  }

  ngOnInit(): void {
    const id = Number(this.route.snapshot.paramMap.get('id'));
    if (Number.isNaN(id)) {
      this.router.navigate(['/usuarios']);
      return;
    }
    this.usuarioService.getById(id).subscribe({
      next: (u: import('../../models/usuario').Usuario) => {
        this.username = u.Username;
        this.form.patchValue({
          NombreCompleto: u.NombreCompleto,
        });
        this.loading = false;
      },
      error: (err: unknown) => {
        this.error = (err as Error)?.message || 'Error al cargar usuario';
        this.loading = false;
      },
    });
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) {
      if (this.form.errors?.['passwordsMismatch']) {
        this.error = 'Las contraseñas no coinciden';
      }
      return;
    }
    const id = Number(this.route.snapshot.paramMap.get('id'));
    const { NombreCompleto, Password } = this.form.getRawValue();
    const data: { NombreCompleto: string; Password?: string } = { NombreCompleto };
    if (Password) {
      if (Password.length < 4) {
        this.error = 'La contraseña debe tener al menos 4 caracteres';
        return;
      }
      data.Password = Password;
    }
    this.usuarioService.update(id, data).subscribe({
      next: () => this.router.navigate(['/usuarios']),
      error: (err: unknown) => (this.error = (err as Error)?.message || 'Error al actualizar usuario'),
    });
  }
}
