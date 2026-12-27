import {
  afterNextRender,
  Component,
  computed,
  DestroyRef,
  ElementRef,
  inject,
  Injector,
  input,
  linkedSignal,
  signal,
  viewChild,
} from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiBell } from '@mdi/js';

import { Formatter } from '../../core/format/formatter';
import { Translator } from '../../core/i18n/translator';
import type { AlertRule } from '../../core/ipc/bindings/AlertRule';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import type { Metric } from '../../core/ipc/bindings/Metric';
import type { VideoCounter } from '../../core/ipc/bindings/VideoCounter';
import { toIpcError } from '../../core/ipc/ipc-error';
import { AlertsStore } from '../../core/state/alerts.store';
import { ModsStore } from '../../core/state/mods.store';
import { Button } from '../../shared/button/button';
import { DialogRef } from '../../shared/dialog/dialog-ref';
import { ModalFrame } from '../../shared/dialog/modal-frame';
import { Icon } from '../../shared/icon/icon';
import { Toasts } from '../../shared/toast/toasts';
import {
  ALERT_TYPES,
  type AlertForm,
  alertFormOf,
  type AlertFormErrors,
  type AlertScope,
  type AlertSubject,
  type AlertType,
  hasMetric,
  hasTarget,
  METRICS,
  newAlertForm,
  readAlertForm,
  subjectOf,
  totalPastGoal,
  triggerOf,
} from './alert-form';
import { VIDEO_COUNTERS } from '../videos/video-counters';
import { ModPicker } from './mod-picker';
import { RadioGroup, type RadioOption } from './radio-group';
import { ruleSentence } from './rule-sentence';

let nextId = 0;

const SUBJECTS: readonly AlertSubject[] = ['mods', 'videos'];
const SCOPES = {
  mods: { all: 'alerts.allMods', one: 'alerts.oneMod' },
  videos: { all: 'alerts.allVideos', one: 'alerts.videosOfMod' },
} as const;

/** Creates or edits a rule. */
@Component({
  selector: 'app-alert-dialog',
  imports: [Button, Icon, ModalFrame, ModPicker, RadioGroup, TranslocoPipe],
  templateUrl: './alert-dialog.html',
  styleUrl: './alert-dialog.scss',
})
export class AlertDialog {
  private readonly dialog = inject(DialogRef);
  private readonly toasts = inject(Toasts);
  private readonly formatter = inject(Formatter);
  private readonly destroyRef = inject(DestroyRef);
  private readonly alerts = inject(AlertsStore);
  private readonly mods = inject(ModsStore);
  private readonly translator = inject(Translator);
  private readonly injector = inject(Injector);
  private readonly picker = viewChild(ModPicker);
  private readonly target = viewChild<ElementRef<HTMLInputElement>>('target');
  protected readonly bell = mdiBell;
  protected readonly formId = `nsd-alert-form-${nextId++}`;

  /** Profile that the rule belongs to: another one may be on screen when it is saved. */
  readonly memberId = input.required<number>();
  /** `null` to create a rule. */
  readonly rule = input<AlertRule | null>(null);
  /** Mod chosen beforehand for a new rule. */
  readonly modUid = input<string | null>(null);

  protected readonly form = linkedSignal<AlertForm>(() => {
    const rule = this.rule();
    return rule ? alertFormOf(rule) : newAlertForm(this.modUid());
  });
  protected readonly saving = signal(false);
  protected readonly failureCode = signal<ErrorCode | null>(null);
  protected readonly targetLeft = signal(false);
  private readonly submitted = signal(false);

  protected readonly subject = computed(() => subjectOf(this.form().type));
  protected readonly subjects = computed<RadioOption<AlertSubject>[]>(() =>
    SUBJECTS.map((value) => ({
      value,
      label: this.translator.translate(`alerts.subjects.${value}`),
    })),
  );
  protected readonly scopes = computed<RadioOption<AlertScope>[]>(() => [
    { value: 'all', label: this.translator.translate(SCOPES[this.subject()].all) },
    { value: 'one', label: this.translator.translate(SCOPES[this.subject()].one) },
  ]);
  protected readonly types = computed<RadioOption<AlertType>[]>(() =>
    ALERT_TYPES[this.subject()].map((value) => ({
      value,
      label: this.translator.translate(`alerts.types.${value}`),
      hint: this.translator.translate(`alerts.typeHints.${value}`),
    })),
  );
  protected readonly metrics = computed<RadioOption<Metric>[]>(() =>
    METRICS.map((value) => ({ value, label: this.translator.translate(`metrics.${value}`) })),
  );
  protected readonly counters = computed<RadioOption<VideoCounter>[]>(() =>
    VIDEO_COUNTERS.map((value) => ({
      value,
      label: this.translator.translate(`counters.${value}`),
    })),
  );
  protected readonly withMetric = computed(() => hasMetric(this.form().type));
  protected readonly withTarget = computed(() => hasTarget(this.form().type));

  private readonly pastGoal = computed(() =>
    totalPastGoal(this.form(), this.mods.data() ?? [], this.rule()),
  );
  protected readonly currentTotal = computed(() => this.formatter.number(this.pastGoal() ?? 0));
  private readonly result = computed(() =>
    readAlertForm(this.form(), this.rule()?.enabled ?? true, this.pastGoal() !== null),
  );
  /** A mistake is only shown once the user is done with the field, or tried to save. */
  protected readonly errors = computed<AlertFormErrors>(() => {
    const result = this.result();
    if (result.valid) {
      return {};
    }
    const { mod, target } = result.errors;
    return {
      ...(mod && this.submitted() && { mod }),
      ...(target && (this.submitted() || this.targetLeft()) && { target }),
    };
  });
  protected readonly sentence = computed(() => {
    const form = this.form();
    const trigger = triggerOf(form);
    const modName = form.scope === 'one' ? this.nameOf(form.modUid) : null;
    return trigger && (form.scope === 'all' || modName !== null)
      ? ruleSentence(this.translator, trigger, modName)
      : null;
  });

  /** The type chosen for the other subject means nothing for this one. */
  protected watch(subject: AlertSubject): void {
    const [type] = ALERT_TYPES[subject];
    if (type !== undefined && subject !== this.subject()) {
      this.edit({ type });
    }
  }

  protected edit(changes: Partial<AlertForm>): void {
    this.form.update((form) => ({ ...form, ...changes }));
    this.failureCode.set(null);
  }

  protected close(): void {
    this.dialog.close();
  }

  protected async submit(event: Event): Promise<void> {
    event.preventDefault();
    this.submitted.set(true);
    const result = this.result();
    if (!result.valid) {
      this.focusFirstError(result.errors);
      return;
    }
    if (this.saving()) {
      return;
    }
    const toasts = this.toasts.ofProfile();
    this.saving.set(true);
    this.failureCode.set(null);
    try {
      await this.alerts.save(this.memberId(), this.rule()?.id ?? null, result.draft);
      toasts.success(this.translator.translate(this.rule() ? 'alerts.saved' : 'alerts.created'));
      this.dialog.close();
    } catch (error) {
      // The dialog may have been left with Escape while the rule was being saved.
      if (this.destroyRef.destroyed) {
        toasts.showError(error);
      } else {
        this.failureCode.set(toIpcError(error).code);
      }
    } finally {
      this.saving.set(false);
    }
  }

  private nameOf(uid: string | null): string | null {
    const known = this.rule()?.mod;
    const listed = this.mods.data()?.find((mod) => mod.uid === uid);
    return listed?.name ?? (known?.uid === uid ? known.name : null);
  }

  private focusFirstError(errors: AlertFormErrors): void {
    afterNextRender(
      {
        read: () => {
          if (errors.mod) {
            this.picker()?.focus();
          } else {
            this.target()?.nativeElement.focus();
          }
        },
      },
      { injector: this.injector },
    );
  }
}
