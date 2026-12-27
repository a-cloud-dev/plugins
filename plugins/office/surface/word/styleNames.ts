import type { Words } from '../core/words.ts'

const GERMAN: Record<string, string> = {
  Normal: 'Standard',
  'No Spacing': 'Kein Leerraum',
  Title: 'Titel',
  Subtitle: 'Untertitel',
  Quote: 'Zitat',
  'Intense Quote': 'Intensives Zitat',
  Emphasis: 'Hervorhebung',
  Strong: 'Fett',
  'List Paragraph': 'Listenabsatz',
  Caption: 'Beschriftung',
  'Subtle Emphasis': 'Schwache Hervorhebung',
  'Intense Emphasis': 'Intensive Hervorhebung',
  'Subtle Reference': 'Schwacher Verweis',
  'Intense Reference': 'Intensiver Verweis',
  'Book Title': 'Buchtitel',
  'TOC Heading': 'Inhaltsverzeichnisüberschrift',
  'Body Text': 'Textkörper',
  List: 'Liste',
  'List Bullet': 'Aufzählungszeichen',
  'List Continue': 'Listenfortsetzung',
  'List Number': 'Listennummer',
  header: 'Kopfzeile',
  Header: 'Kopfzeile',
  footer: 'Fußzeile',
  Footer: 'Fußzeile',
  macro: 'Makrotext',
  Hyperlink: 'Link',
  FollowedHyperlink: 'Besuchter Link',
  'footnote text': 'Fußnotentext',
  'footnote reference': 'Fußnotenzeichen',
  'endnote text': 'Endnotentext',
  'endnote reference': 'Endnotenzeichen',
  'table of figures': 'Abbildungsverzeichnis',
  'page number': 'Seitenzahl',
}

const NUMBERED = /^(.+?) (\d)$/
const LEVELS: Record<string, string> = { heading: 'Überschrift', toc: 'Verzeichnis' }

function german(name: string): string {
  const [, stem = '', number = ''] = NUMBERED.exec(name) ?? []
  const known = LEVELS[stem.toLowerCase()] ?? GERMAN[stem]
  return GERMAN[name] ?? (known ? `${known} ${number}` : name)
}

export const styleWords = (name: string): Words => [name, german(name)]
