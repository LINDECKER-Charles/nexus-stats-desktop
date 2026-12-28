import { InjectionToken } from '@angular/core';

/**
 * Posts are hidden: no access allowed to the app gives their number, and typing it by hand was
 * given up. What was typed stays stored, to be shown again if Nexus Mods ever gives it.
 */
export const POSTS_SHOWN = new InjectionToken<boolean>('POSTS_SHOWN', {
  providedIn: 'root',
  factory: () => false,
});
