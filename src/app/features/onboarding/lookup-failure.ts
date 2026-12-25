import type { TranslationKey } from '../../core/i18n/translation-key';
import type { ErrorCode } from '../../core/ipc/bindings/ErrorCode';

export interface LookupFailure {
  /** Whether what was typed is at fault, rather than the network or Nexus Mods. */
  readonly inField: boolean;
  /** Sentences to display one after the other. */
  readonly messages: readonly TranslationKey[];
}

export function describeLookupFailure(code: ErrorCode): LookupFailure {
  if (code === 'invalidInput') {
    return { inField: true, messages: ['onboarding.accountInvalid'] };
  }
  return {
    inField: code === 'accountNotFound',
    messages: [`errors.${code}.title`, `errors.${code}.message`],
  };
}
