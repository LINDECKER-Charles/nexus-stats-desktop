import type { Translator } from '../../core/i18n/translator';
import type { AlertTrigger } from '../../core/ipc/bindings/AlertTrigger';

type Texts = Pick<Translator, 'plural' | 'translate'>;
type VideoTrigger = Extract<AlertTrigger, { counter: unknown }>;

function videoSentence(translator: Texts, trigger: VideoTrigger, modName: string | null): string {
  const video =
    modName === null
      ? translator.translate('alerts.aVideo')
      : translator.translate('alerts.aVideoAbout', { mod: modName });
  return trigger.type === 'videoTotalReached'
    ? translator.plural(`alerts.rules.${trigger.type}.${trigger.counter}`, trigger.value, { video })
    : translator.translate(`alerts.rules.${trigger.type}.${trigger.counter}`, { video });
}

/**
 * Says in plain words what a rule waits for.
 *
 * @param modName `null` when the rule watches every mod, or every followed video.
 */
export function ruleSentence(
  translator: Texts,
  trigger: AlertTrigger,
  modName: string | null,
): string {
  if ('counter' in trigger) {
    return videoSentence(translator, trigger, modName);
  }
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
