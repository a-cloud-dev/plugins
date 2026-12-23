import type { Words } from '../../core/words.ts'

const KINDS: Readonly<Record<string, Words>> = {
  TextBox: ['Text box', 'Textfeld'],
  'Text Box': ['Text box', 'Textfeld'],
  Picture: ['Picture', 'Bild'],
  Table: ['Table', 'Tabelle'],
  Chart: ['Chart', 'Diagramm'],
  Group: ['Group', 'Gruppe'],
  Connector: ['Connector', 'Verbinder'],
  Diagram: ['Diagram', 'Diagrammgrafik'],
  Icon: ['Icon', 'Piktogramm'],
  WordArt: ['Text art', 'Schmucktext'],
  Audio: ['Audio', 'Audio'],
  Video: ['Video', 'Video'],
  Freeform: ['Freeform', 'Freihandform'],
  Ink: ['Ink', 'Freihand'],
}

const PLACES: Readonly<Record<string, Words>> = {
  title: ['Title', 'Titel'],
  ctrTitle: ['Title', 'Titel'],
  subTitle: ['Subtitle', 'Untertitel'],
  body: ['Text', 'Text'],
  obj: ['Content', 'Inhalt'],
  sldNum: ['Slide number', 'Foliennummer'],
  dt: ['Date', 'Datum'],
  ftr: ['Footer', 'Fußzeile'],
  pic: ['Picture', 'Bild'],
}

export function thingWords({ name, placeholder }: { name: string; placeholder?: string }): Words {
  const raw = /^([A-Za-z]+) (\d+)$/.exec(name)
  if (placeholder && PLACES[placeholder] && (!raw || raw[1] === placeholder)) return PLACES[placeholder]
  const known = /^([A-Za-z ]+?) (\d+)$/.exec(name)
  const kind = known?.[1] ? KINDS[known[1]] : undefined
  if (!kind) return [name, name]
  return [`${kind[0]} ${known?.[2]}`, `${kind[1]} ${known?.[2]}`]
}
