export type SentenceRole = 'text' | 'member' | 'subject';

export interface SentencePart {
  readonly role: SentenceRole;
  readonly text: string;
}

/** Private use characters: they cannot occur in a translation or in a name. */
export const MEMBER_SLOT = '\uE000';
/** The mod or the video. */
export const SUBJECT_SLOT = '\uE001';

const SLOT_PATTERN = new RegExp(`([${MEMBER_SLOT}${SUBJECT_SLOT}])`);

/**
 * Cuts a translated sentence around its slots, so that names can be emphasised and linked
 * wherever the language puts them, without interpreting them as HTML.
 */
export function splitSentence(
  sentence: string,
  names: Readonly<Record<'member' | 'subject', string>>,
): SentencePart[] {
  return sentence
    .split(SLOT_PATTERN)
    .filter((piece) => piece !== '')
    .map((piece) => {
      switch (piece) {
        case MEMBER_SLOT:
          return { role: 'member', text: names.member };
        case SUBJECT_SLOT:
          return { role: 'subject', text: names.subject };
        default:
          return { role: 'text', text: piece };
      }
    });
}

const graphemes = new Intl.Segmenter();

/** Cuts by whole characters, so that an emoji is never split in two. */
export function shorten(text: string, maxLength: number): string {
  const characters = Array.from(graphemes.segment(text), ({ segment }) => segment);
  if (characters.length <= maxLength) {
    return text;
  }
  const start = characters.slice(0, maxLength - 1).join('');
  return `${start.trimEnd()}…`;
}
