import type { PluralKey, TranslationKey } from '../../../../core/i18n/translation-key';

/** A line of text, formatted on screen: numbers and dates follow the language. */
export type BandNote =
  | { readonly kind: 'text'; readonly key: TranslationKey }
  | { readonly kind: 'count'; readonly key: PluralKey; readonly count: number }
  | { readonly kind: 'total'; readonly value: number }
  /** A value read earlier, given as it is: `eve` when it is that of the day before. */
  | {
      readonly kind: 'previous';
      readonly value: number;
      readonly day: string;
      readonly eve: boolean;
    }
  /** What the platform says was gained that day. */
  | { readonly kind: 'gained'; readonly value: number }
  /** A sentence about the figures, with the date it speaks of. */
  | { readonly kind: 'since'; readonly key: TranslationKey; readonly day: string };

export interface BandLink {
  readonly label: TranslationKey;
  readonly route: string;
}

export interface BandCell {
  readonly id: string;
  readonly label: TranslationKey;
  readonly icon: string;
  /** `null` when unknown, which is not zero. */
  readonly value: number | null;
  /** Why it is unknown, when it is not that nobody looked. */
  readonly unknown: TranslationKey | null;
  /** Change against the day before; `undefined` hides it, as where no difference may be made. */
  readonly delta?: number | null | undefined;
  readonly notes: readonly BandNote[];
  readonly link?: BandLink;
}

/** One source of figures: Nexus Mods, then each platform of videos. */
export interface SummaryBand {
  readonly id: string;
  /** The same in every language. */
  readonly name: string;
  readonly icon: string;
  readonly detail: BandNote | null;
  readonly cells: readonly BandCell[];
  readonly captions: readonly BandNote[];
  readonly link?: BandLink;
}
