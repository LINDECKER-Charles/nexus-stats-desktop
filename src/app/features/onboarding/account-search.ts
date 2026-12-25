import { Component, computed, ElementRef, inject, output, signal, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiMagnify } from '@mdi/js';

import { Translator } from '../../core/i18n/translator';
import type { Account } from '../../core/ipc/bindings/Account';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import { toIpcError } from '../../core/ipc/ipc-error';
import { SessionStore } from '../../core/state/session.store';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { FailureNotice } from './failure-notice';
import { describeLookupFailure } from './lookup-failure';

/** Finds an account from a username or the address of a profile. */
@Component({
  selector: 'app-account-search',
  imports: [Button, FailureNotice, Icon, TranslocoPipe],
  template: `
    <form novalidate (submit)="search($event)">
      <label class="nsd-label" for="account-query">
        {{ 'onboarding.accountLabel' | transloco }}
      </label>
      <div class="line">
        <div class="line__field">
          <input
            #field
            id="account-query"
            class="nsd-field"
            type="text"
            maxlength="500"
            autocomplete="off"
            autocapitalize="none"
            enterkeyhint="search"
            spellcheck="false"
            [placeholder]="'onboarding.accountPlaceholder' | transloco"
            [value]="query()"
            [readOnly]="searching()"
            [attr.aria-invalid]="inField() || null"
            [attr.aria-describedby]="inField() ? 'account-error' : null"
            (input)="edit(field.value)"
          />
          @if (inField()) {
            <p id="account-error" class="nsd-field-error" role="alert">{{ failureText() }}</p>
          }
        </div>
        <button type="submit" appButton="primary" [busy]="searching()">
          <app-icon [path]="searchIcon" />
          {{ 'onboarding.search' | transloco }}
        </button>
      </div>
    </form>
    @if (!inField() && failureCode(); as code) {
      <app-failure-notice class="notice" [code]="code" />
    }
  `,
  styles: `
    :host {
      display: block;
      text-align: left;
    }

    .line {
      display: flex;
      flex-wrap: wrap;
      gap: 8px;
    }

    .line__field {
      flex: 1 1 220px;
      min-width: 0;
    }

    .nsd-button {
      flex: 0 1 auto;

      @media (width < 450px) {
        flex: 1 1 100%;
      }
    }

    .notice {
      margin-top: 16px;
    }
  `,
})
export class AccountSearch {
  private readonly session = inject(SessionStore);
  private readonly translator = inject(Translator);
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');
  protected readonly searchIcon = mdiMagnify;

  protected readonly query = signal('');
  protected readonly searching = signal(false);
  protected readonly failureCode = signal<ErrorCode | null>(null);
  protected readonly failure = computed(() => {
    const code = this.failureCode();
    return code && describeLookupFailure(code);
  });
  protected readonly failureText = computed(() =>
    this.failure()
      ?.messages.map((key) => this.translator.translate(key).replace(/\.?$/, '.'))
      .join(' '),
  );
  protected readonly inField = computed(() => this.failure()?.inField ?? false);

  readonly found = output<Account>();

  focus(): void {
    this.field().nativeElement.focus();
  }

  protected edit(query: string): void {
    this.query.set(query);
    this.failureCode.set(null);
  }

  protected async search(event: Event): Promise<void> {
    event.preventDefault();
    if (this.searching()) {
      return;
    }
    // Cleared first, so that the same failure twice in a row is announced twice.
    this.failureCode.set(null);
    this.searching.set(true);
    try {
      this.found.emit(await this.session.findAccount(this.query().trim()));
    } catch (error) {
      this.failureCode.set(toIpcError(error).code);
      this.focus();
    } finally {
      this.searching.set(false);
    }
  }
}
