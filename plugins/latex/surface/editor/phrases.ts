import { EditorState, type Extension } from '@codemirror/state'

const GERMAN = {
  Find: 'Suchen',
  Replace: 'Ersetzen',
  next: 'Weiter',
  previous: 'Zurück',
  all: 'Alle',
  'match case': 'Groß/klein',
  'by word': 'Ganze Wörter',
  regexp: 'Muster',
  replace: 'Ersetzen',
  'replace all': 'Alle ersetzen',
  close: 'Schließen',
  'current match': 'aktueller Treffer',
  'replaced $ matches': '$ Treffer ersetzt',
  'replaced match on line $': 'Treffer in Zeile $ ersetzt',
  'on line': 'in Zeile',
  'Go to line': 'Gehe zu Zeile',
  go: 'Los',
  Completions: 'Vorschläge',
  Diagnostics: 'Probleme',
  'No diagnostics': 'Keine Probleme',
  'Fold line': 'Zuklappen',
  'Unfold line': 'Aufklappen',
  'folded code': 'zugeklappter Text',
  unfold: 'aufklappen',
  '$ unchanged lines': '$ gleiche Zeilen',
}

export const phrases = (locale: string): Extension => (locale.startsWith('de') ? EditorState.phrases.of(GERMAN) : [])
