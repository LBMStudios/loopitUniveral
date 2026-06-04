import { Component, inject } from '@angular/core';

import { ReactiveFormsModule, FormBuilder, FormGroup, Validators, AbstractControl, ValidationErrors } from '@angular/forms';
import { Router, RouterLink } from '@angular/router';
import { UsuarioService } from '../../services/usuario.service';

@Component({
    selector: 'app-usuario-create',
    imports: [ReactiveFormsModule, RouterLink],
    templateUrl: './usuario-create.component.html',
    styleUrl: './usuario-create.component.scss'
})
export class UsuarioCreateComponent {
  private fb = inject(FormBuilder);
  private usuarioService = inject(UsuarioService);
  private router = inject(Router);

  form: FormGroup = this.fb.group({
    Username: ['', [Validators.required, Validators.minLength(3)]],
    Password: ['', [Validators.required, Validators.minLength(4)]],
    ConfirmPassword: ['', Validators.required],
    NombreCompleto: ['', Validators.required],
  }, { validators: this.passwordsMatchValidator });

  error: string | null = null;

  passwordsMatchValidator(group: AbstractControl): ValidationErrors | null {
    const password = group.get('Password')?.value;
    const confirm = group.get('ConfirmPassword')?.value;
    return password === confirm ? null : { passwordsMismatch: true };
  }

  onSubmit(): void {
    this.error = null;
    if (this.form.invalid) {
      if (this.form.errors?.['passwordsMismatch']) {
        this.error = 'Las contraseñas no coinciden';
      }
      return;
    }
    const { Username, Password, NombreCompleto } = this.form.getRawValue();
    this.usuarioService.create({ Username, Password, NombreCompleto }).subscribe({
      next: () => this.router.navigate(['/usuarios']),
      error: (err: unknown) => (this.error = (err as Error)?.message || 'Error al crear usuario'),
    });
  }
}
