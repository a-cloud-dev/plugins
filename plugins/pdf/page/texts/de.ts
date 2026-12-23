import type { en } from './en.ts'

export const de: Record<keyof typeof en, string> = {
  language: 'de',
  all: 'PDF-Dateien',
  open: 'PDF öffnen',
  recent: 'Zuletzt geöffnet',
  'recent.empty': 'PDF-Dateien, die du hier öffnest, stehen hier, damit du sie wiederfindest.',
  pin: 'Anheften',
  unpin: 'Lösen',
  forget: 'Aus der Liste entfernen',
  search: 'In dieser Liste suchen',
  'search.empty': 'Hier wurde keine Datei mit diesem Namen geöffnet.',
  add: 'Welche Datei?',
  folder: 'Wohin damit?',
  editor: 'Editor',
  'folder.refused': 'In diesem Ordner ließ sich nichts speichern. Wähle einen anderen oder erlaube Änderungen darin.',
  'copy.kept': 'Deine Fassung ist als Kopie gesichert.',
  'export.kept': '„{name}“ liegt im Ordner.',
  'export.several': '{count} Dateien liegen im Ordner.',
}
