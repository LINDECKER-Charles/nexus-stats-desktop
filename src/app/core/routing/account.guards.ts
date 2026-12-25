import { inject } from '@angular/core';
import { type CanActivateFn, Router } from '@angular/router';

import { SessionStore } from '../state/session.store';

/**
 * When the session could not be loaded, whether an account exists is unknown: the shell is let
 * through so that a single place shows the error and offers to retry.
 */
export const requireAccount: CanActivateFn = () => {
  const session = inject(SessionStore);
  return (
    session.status() === 'error' ||
    session.account() !== null ||
    inject(Router).parseUrl('/welcome')
  );
};

export const requireNoAccount: CanActivateFn = () => {
  const session = inject(SessionStore);
  return (
    (session.status() !== 'error' && session.account() === null) ||
    inject(Router).parseUrl('/dashboard')
  );
};
