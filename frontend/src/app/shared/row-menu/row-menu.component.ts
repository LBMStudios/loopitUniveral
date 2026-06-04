import { Component, ElementRef, HostListener, Input, OnDestroy, OnInit, ViewChild } from '@angular/core';
import { RouterLink } from '@angular/router';

export interface RowAction {
  label: string;
  routerLink?: string | unknown[];
  click?: () => void;
  danger?: boolean;
}

@Component({
    selector: 'app-row-menu',
    imports: [RouterLink],
    templateUrl: './row-menu.component.html',
    styleUrl: './row-menu.component.scss'
})
export class RowMenuComponent implements OnInit, OnDestroy {
  @Input() actions: (RowAction | null | undefined)[] = [];
  @ViewChild('trigger') triggerRef!: ElementRef<HTMLButtonElement>;

  isOpen = false;
  dropdownStyle: Record<string, string> = {};

  // Listener en capture phase: captura scroll de CUALQUIER elemento (incluyendo
  // el scroll horizontal del table-wrapper, que no burbujea al document).
  private readonly closeOnScroll = (): void => {
    this.isOpen = false;
  };

  ngOnInit(): void {
    document.addEventListener('scroll', this.closeOnScroll, true);
  }

  ngOnDestroy(): void {
    document.removeEventListener('scroll', this.closeOnScroll, true);
  }

  get validActions(): RowAction[] {
    return this.actions.filter((a): a is RowAction => a != null);
  }

  // Detiene la propagación para que document:click no cierre el menú
  // inmediatamente al abrirlo.
  @HostListener('click', ['$event'])
  onHostClick(event: MouseEvent): void {
    event.stopPropagation();
  }

  @HostListener('document:click')
  onDocumentClick(): void {
    this.isOpen = false;
  }

  @HostListener('document:keydown.escape')
  onEscape(): void {
    if (this.isOpen) {
      this.isOpen = false;
      this.triggerRef?.nativeElement?.focus();
    }
  }

  @HostListener('window:resize')
  onResize(): void {
    this.isOpen = false;
  }

  toggle(): void {
    this.isOpen = !this.isOpen;
    if (this.isOpen) {
      this.positionDropdown();
    }
  }

  close(): void {
    this.isOpen = false;
  }

  runAction(action: RowAction): void {
    action.click?.();
    this.isOpen = false;
  }

  // Calcula la posición del dropdown relativa al viewport usando el botón trigger.
  // Se usa right (en lugar de left) para que el menú crezca hacia la izquierda
  // y no se salga del viewport en la columna derecha de la tabla.
  private positionDropdown(): void {
    const rect = this.triggerRef.nativeElement.getBoundingClientRect();
    this.dropdownStyle = {
      top: `${rect.bottom + 4}px`,
      right: `${window.innerWidth - rect.right}px`,
    };
  }
}
