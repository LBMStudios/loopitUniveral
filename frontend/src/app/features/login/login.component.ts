import { Component, inject, signal } from '@angular/core';
import { FormsModule } from '@angular/forms';
import { AuthService } from '../../services/auth.service';

@Component({
    selector: 'app-login',
    imports: [FormsModule],
    templateUrl: './login.component.html',
    styleUrl: './login.component.scss'
})
export class LoginComponent {
  private authService = inject(AuthService);

  username = '';
  password = '';
  error = signal<string | null>(null);
  loading = this.authService.loading;

  async onSubmit(): Promise<void> {
    this.error.set(null);
    try {
      await this.authService.login({ Username: this.username, Password: this.password });
    } catch (err) {
      console.error('Login caught error:', err);
      this.error.set('Usuario o contraseña incorrectos');
    }
  }
}
