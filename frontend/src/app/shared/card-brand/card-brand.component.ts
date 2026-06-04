import { Component, Input, OnChanges, SimpleChanges } from '@angular/core';
import { CommonModule } from '@angular/common';

@Component({
  selector: 'app-card-brand',
  standalone: true,
  imports: [CommonModule],
  templateUrl: './card-brand.component.html',
  styleUrl: './card-brand.component.scss',
})
export class CardBrandComponent implements OnChanges {
  @Input() brand: string | null | undefined = '';

  brandClass = 'unknown';
  brandName = '';

  ngOnChanges(changes: SimpleChanges): void {
    if (changes['brand']) {
      const b = (this.brand || '').trim().toLowerCase();
      this.brandName = this.brand || 'Otro';

      if (b.includes('visa')) {
        this.brandClass = 'visa';
      } else if (b.includes('master')) {
        this.brandClass = 'mastercard';
      } else if (b.includes('amex') || b.includes('american')) {
        this.brandClass = 'amex';
      } else if (b.includes('oca')) {
        this.brandClass = 'oca';
      } else if (b.includes('cabal')) {
        this.brandClass = 'cabal';
      } else if (b.includes('diners')) {
        this.brandClass = 'diners';
      } else {
        this.brandClass = 'unknown';
      }
    }
  }
}
