import { Component, ElementRef, input, output, viewChild } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { mdiCheck, mdiPuzzle, mdiTrayArrowDown } from '@mdi/js';

import type { Account } from '../../core/ipc/bindings/Account';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';
import { Avatar } from '../../shared/avatar/avatar';
import { Button } from '../../shared/button/button';
import { Icon } from '../../shared/icon/icon';
import { StatTile } from '../../shared/stat-tile/stat-tile';
import { FailureNotice } from './failure-notice';

/** The account found, to be confirmed before its first synchronisation. */
@Component({
  selector: 'app-account-preview',
  imports: [Avatar, Button, FailureNotice, Icon, StatTile, TranslocoPipe],
  templateUrl: './account-preview.html',
  styleUrl: './account-preview.scss',
})
export class AccountPreview {
  private readonly name = viewChild.required<ElementRef<HTMLElement>>('name');
  protected readonly icons = {
    mods: mdiPuzzle,
    uniqueDownloads: mdiTrayArrowDown,
    follow: mdiCheck,
  };

  readonly account = input.required<Account>();
  readonly tracking = input(false);
  readonly alreadyFollowed = input(false);
  readonly failureCode = input<ErrorCode | null>(null);
  readonly confirmed = output();
  readonly rejected = output();

  focus(): void {
    this.name().nativeElement.focus();
  }
}
