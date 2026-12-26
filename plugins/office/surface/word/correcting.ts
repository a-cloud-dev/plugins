import type { Correcting, Entry } from '../suite/options.ts'

export const correcting: Correcting = {
  id: 'tools.autocorrect',
  groups: [
    [
      ['AutoCorrect', 'AutoKorrektur'],
      [
        ['enabled', ['Correct while typing', 'Während der Eingabe korrigieren']],
        ['twoInitialCaps', ['Correct two capitals at the start of a word', 'Zwei Großbuchstaben am Wortanfang korrigieren']],
        ['capSentences', ['Capitalise the first letter of a sentence', 'Jeden Satz mit einem Großbuchstaben beginnen']],
        ['capCells', ['Capitalise the first letter of a table cell', 'Jede Tabellenzelle mit einem Großbuchstaben beginnen']],
        ['capsLock', ['Correct typing with Caps Lock on', 'Versehentliches Feststellen der Umschalttaste korrigieren']],
        ['replaceText', ['Replace text from the list below', 'Text nach der Liste unten ersetzen']],
      ],
    ],
    [
      ['Format while typing', 'Während der Eingabe formatieren'],
      [
        ['smartQuotes', ['Typographic quotation marks', 'Typografische Anführungszeichen']],
        ['fractions', ['Fractions (1/2 becomes ½)', 'Brüche (1/2 wird zu ½)']],
        ['dashes', ['Hyphens (--) become a dash', 'Bindestriche (--) werden zum Gedankenstrich']],
        ['boldItalic', ['*Bold* and _italic_', '*Fett* und _kursiv_']],
        ['links', ['Internet addresses become links', 'Internetadressen werden zu Links']],
        ['bullets', ['Bulleted lists', 'Aufzählungen']],
        ['numbering', ['Numbered lists', 'Nummerierte Listen']],
        ['borderLines', ['Lines from three characters (---)', 'Linien aus drei Zeichen (---)']],
      ],
    ],
  ],
  add: (add) => ({ add }),
  remove: (from) => ({ delete: from }),
  entries: ({ entries }) => (entries ?? []) as readonly Entry[],
}
