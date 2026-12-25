import { Component, computed, input } from '@angular/core';

/** Small counter beside a label. The surrounding control gives it its meaning. */
@Component({
  selector: 'app-count-badge',
  template: `{{ text() }}`,
  styles: `
    :host {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      min-width: 24px;
      padding: 2px 8px;
      border-radius: var(--nsd-radius-full);
      background: var(--nsd-surface-mid);
      color: inherit;
      font-size: 12px;
      font-variant-numeric: tabular-nums;
      line-height: 16px;
    }

    :host(.is-accent) {
      background: var(--nsd-primary);
      color: var(--nsd-text-inverted);
      font-weight: 600;
    }
  `,
  host: { '[class.is-accent]': "tone() === 'accent'" },
})
export class CountBadge {
  readonly value = input.required<number>();
  readonly tone = input<'neutral' | 'accent'>('neutral');
  readonly max = input(999);

  protected readonly text = computed(() =>
    this.value() > this.max() ? `${this.max()}+` : String(this.value()),
  );
}
