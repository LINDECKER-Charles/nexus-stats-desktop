import type { Translator } from '../../core/i18n/translator';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';

/**
 * Says in plain words what a rule waits for.
 *
 * @param modName `null` when the rule watches every mod.
 */
export function ruleSentence(
  translator: Pick<Translator, 'plural' | 'translate'>,
  trigger: AlertTrigger,
  modName: string | null,
): string {
  const mod = modName ?? translator.translate('alerts.aMod');
  switch (trigger.type) {
    case 'newEndorsement':
      return translator.translate('alerts.rules.newEndorsement', { mod });
    case 'milestone':
      return translator.translate(`alerts.rules.milestone.${trigger.metric}`, { mod });
    case 'dailyGain':
      return translator.plural(`alerts.rules.dailyGain.${trigger.metric}`, trigger.threshold, {
        mod,
      });
    case 'totalReached':
      return translator.plural(`alerts.rules.totalReached.${trigger.metric}`, trigger.value, {
        mod,
      });
  }
}
