import { Component, input, type OnDestroy, output } from '@angular/core';

/** The browser reports a change for each digit typed: wait for the last one. */
const SETTLE_MS = 800;

@Component({
  selector: 'app-time-field',
  template: `
    <input
      #field
      type="time"
      class="nsd-field"
      required
      [value]="value()"
      [disabled]="disabled()"
      [attr.aria-label]="label()"
      (change)="schedule(field.value)"
      (blur)="commit(); field.value = value()"
      (keydown.enter)="commit()"
    />
  `,
  styles: `
    .nsd-field {
      width: 128px;
      font-variant-numeric: tabular-nums;
    }
  `,
})
export class TimeField implements OnDestroy {
  private timer: ReturnType<typeof setTimeout> | undefined;
  private waiting: string | null = null;

  /** `HH:MM`, on 24 hours. */
  readonly value = input.required<string>();
  readonly label = input.required<string>();
  readonly disabled = input(false);
  readonly changed = output<string>();

  // Not through `DestroyRef`: the output would already be closed.
  ngOnDestroy(): void {
    this.commit();
  }

  protected schedule(time: string): void {
    clearTimeout(this.timer);
    this.waiting = time;
    this.timer = setTimeout(() => {
      this.commit();
    }, SETTLE_MS);
  }

  /** An incomplete time reads as an empty text: the stored one stays. */
  protected commit(): void {
    clearTimeout(this.timer);
    const time = this.waiting;
    this.waiting = null;
    if (time && time !== this.value()) {
      this.changed.emit(time);
    }
  }
}
