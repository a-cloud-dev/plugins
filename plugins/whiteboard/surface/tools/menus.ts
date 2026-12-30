import type { Choice } from '../core/menu.ts'
import { aligned, columns, grid, spread, type Side } from '../model/arrange.ts'
import type { Words } from '../core/words.ts'
import { isCut } from '../file/aside.ts'
import { linesOf, split } from './lines.ts'
import { SHADES } from './style.ts'
import type { Editor } from './editor.ts'

export type Doing = { readonly comment: (() => void) | null; readonly link: () => void; readonly picture: () => void }

const SIDES: readonly { side: Side; words: Words; icon: Choice['icon'] }[] = [
  { side: 'left', words: ['Align left', 'Links ausrichten'], icon: 'align-left' },
  { side: 'middle', words: ['Align in the middle', 'Mittig ausrichten'], icon: 'align-center' },
  { side: 'right', words: ['Align right', 'Rechts ausrichten'], icon: 'align-right' },
  { side: 'top', words: ['Align at the top', 'Oben ausrichten'], icon: 'align-top' },
  { side: 'centre', words: ['Align at mid-height', 'Auf halber Höhe ausrichten'], icon: 'align-middle' },
  { side: 'bottom', words: ['Align at the bottom', 'Unten ausrichten'], icon: 'align-bottom' },
]

export function arranging(editor: Editor): readonly (readonly Choice[])[] {
  const things = editor.chosen.filter(({ locked }) => !locked)
  const notes = things.filter(({ kind }) => kind === 'note')
  const { find } = editor.stage
  const shade = (fill: string): string => String(SHADES.findIndex(({ note }) => note === fill) + 1).padStart(2, '0') + fill
  return [
    SIDES.map(({ side, words, icon }) => ({ words, icon, run: () => editor.patch(aligned(things, side, find)) })),
    [
      { words: ['Same space across', 'Gleicher Abstand waagerecht'], disabled: things.length < 3, run: () => editor.patch(spread(things, true, find)) },
      { words: ['Same space down', 'Gleicher Abstand senkrecht'], disabled: things.length < 3, run: () => editor.patch(spread(things, false, find)) },
      { words: ['Tidy up in rows', 'In Reihen ordnen'], run: () => editor.patch(grid(things, find)) },
    ],
    notes.length < 2
      ? []
      : [
          { words: ['Sort notes by colour', 'Notizzettel nach Farbe ordnen'], run: () => editor.patch(columns(notes, ({ fill }) => shade(fill))) },
          { words: ['Sort notes by person', 'Notizzettel nach Person ordnen'], run: () => editor.patch(columns(notes, ({ by }) => by)) },
        ],
  ]
}

export function more(editor: Editor, { comment, link, picture }: Doing): readonly (readonly Choice[])[] {
  const things = editor.chosen
  const isLocked = things.every(({ locked }) => locked)
  if (isLocked) return [[{ words: ['Unlock', 'Entsperren'], icon: 'lock', keys: 'mod+shift+l', run: () => editor.lock(false) }]]
  const isGroup = things.some(({ groups }) => groups.length > 0)
  const grouping: Choice[] = [
    { words: ['Group', 'Gruppieren'], keys: 'mod+g', disabled: things.length < 2, run: () => editor.group() },
    ...(isGroup ? [{ words: ['Ungroup', 'Gruppe auflösen'], keys: 'mod+shift+g', run: () => editor.ungroup() } satisfies Choice] : []),
    { words: ['Lock', 'Sperren'], icon: 'lock', keys: 'mod+shift+l', run: () => editor.lock(true) },
  ]
  const [only] = things
  const hasLines = things.length === 1 && only !== undefined && !isCut(only) && linesOf(only.text).length > 1
  return [
    hasLines ? [{ words: ['Make a note of each line', 'Aus jeder Zeile einen Notizzettel'], icon: 'list-bulleted', run: () => split(editor) }] : [],
    [
      { words: ['To the front', 'Ganz nach vorn'], run: () => editor.order('front') },
      { words: ['One forward', 'Eins nach vorn'], keys: 'mod+]', run: () => editor.order('up') },
      { words: ['One back', 'Eins nach hinten'], keys: 'mod+[', run: () => editor.order('down') },
      { words: ['To the back', 'Ganz nach hinten'], run: () => editor.order('back') },
    ],
    grouping,
    [...(comment ? [{ words: ['Comment', 'Kommentieren'], icon: 'comment', run: comment } satisfies Choice] : []), { words: ['Link', 'Link'], icon: 'link', disabled: things.length !== 1, run: link }],
    [{ words: ['Duplicate', 'Duplizieren'], icon: 'copy', keys: 'mod+d', run: () => void editor.duplicate() }, { words: ['Save as a picture', 'Als Bild sichern'], icon: 'picture', run: picture }, { words: ['Delete', 'Löschen'], icon: 'trash', danger: true, keys: 'delete', run: () => editor.remove() }],
  ]
}
