import type { Correcting } from '../suite/options.ts'

export const correcting: Correcting = {
  id: 'text.autocorrect',
  groups: [
    [
      ['AutoCorrect', 'AutoKorrektur'],
      [
        ['on', ['Correct while typing', 'Während der Eingabe korrigieren']],
        ['twoInitials', ['Correct two capitals at the start of a word', 'Zwei Großbuchstaben am Wortanfang korrigieren']],
        ['sentenceCaps', ['Capitalise the first letter of a sentence', 'Jeden Satz mit einem Großbuchstaben beginnen']],
        ['capsLock', ['Correct typing with Caps Lock on', 'Versehentliches Feststellen der Umschalttaste korrigieren']],
        ['fractions', ['Fractions (1/2 becomes ½)', 'Brüche (1/2 wird zu ½)']],
        ['lists', ['Bulleted and numbered lists', 'Aufzählungen und nummerierte Listen']],
      ],
    ],
  ],
  add: ({ from, to }) => ({ add: [from, to] }),
  remove: (remove) => ({ remove }),
  entries: ({ entries }) => ((entries ?? []) as readonly (readonly [string, string])[]).map(([from, to]) => ({ from, to })),
}
