import type { Words } from '../core/words.ts'

export const LANGUAGES: readonly (readonly [string, Words])[] = [
  ['de-DE', ['German', 'Deutsch']],
  ['de-CH', ['German (Switzerland)', 'Deutsch (Schweiz)']],
  ['en-GB', ['English (UK)', 'Englisch (Vereinigtes Königreich)']],
  ['en-US', ['English (US)', 'Englisch (USA)']],
  ['da-DK', ['Danish', 'Dänisch']],
  ['fr-FR', ['French', 'Französisch']],
  ['it-IT', ['Italian', 'Italienisch']],
  ['nl-NL', ['Dutch', 'Niederländisch']],
  ['pl-PL', ['Polish', 'Polnisch']],
  ['pt-BR', ['Portuguese (Brazil)', 'Portugiesisch (Brasilien)']],
  ['pt-PT', ['Portuguese (Portugal)', 'Portugiesisch (Portugal)']],
  ['es-ES', ['Spanish', 'Spanisch']],
]
