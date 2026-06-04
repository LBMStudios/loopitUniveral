import { CanActivateFn, Router } from '@angular/router';
import { inject } from '@angular/core';
import { AuthService } from '../services/auth.service';

export const authGuard: CanActivateFn = async () => {
  const authService = inject(AuthService);
  const router = inject(Router);

  if (authService.isAuthenticated()) {
    return true;
  }

  // Token exists but user not loaded yet (page refresh)
  const token = authService.getToken();
  if (token) {
    const valid = await authService.checkAuth();
    if (valid) return true;
  }

  router.navigateByUrl('/login');
  return false;
};
