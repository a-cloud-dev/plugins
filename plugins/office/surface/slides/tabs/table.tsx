import { AlignCenter, AlignJustify, AlignLeft, AlignRight, AlignVerticalJustifyCenter, AlignVerticalJustifyEnd, AlignVerticalJustifyStart, ArrowDownToLine, ArrowLeftToLine, ArrowRightToLine, ArrowUpToLine, Combine, Grid2x2, Layers, MoveHorizontal, PaintBucket, Rows3, SplitSquareHorizontal, SquareDashed, Table, Trash2, Type } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { Amount } from '../../ui/Amount.tsx'
import { Tick } from '../../ui/Tick.tsx'
import { button, menu, type Control, type Tab } from '../../ui/ribbon.ts'
import { deckColour } from '../colours.tsx'
import { LookStrip, type Choice } from '../Gallery.tsx'
import type { Model } from '../model.ts'
import type { ShapeKind } from '../types.ts'
import { arrange } from './common.ts'
import { effectsMenu, sizeGroup } from './shape.tsx'

const OPTIONS: readonly (readonly [string, keyof ShapeKind, Words])[] = [
  ['headerRow', 'firstRow', ['Header row', 'Überschrift']],
  ['totalRow', 'lastRow', ['Total row', 'Ergebniszeile']],
  ['bandedRows', 'bandRow', ['Banded rows', 'Gebänderte Zeilen']],
  ['firstColumn', 'firstCol', ['First column', 'Erste Spalte']],
  ['lastColumn', 'lastCol', ['Last column', 'Letzte Spalte']],
  ['bandedColumns', 'bandCol', ['Banded columns', 'Gebänderte Spalten']],
]
const KINDS: readonly (readonly [string, Words])[] = [
  ['light1', ['Light 1', 'Hell 1']],
  ['light2', ['Light 2', 'Hell 2']],
  ['medium2', ['Medium 2', 'Mittel 2']],
  ['medium4', ['Medium 4', 'Mittel 4']],
  ['dark1', ['Dark 1', 'Dunkel 1']],
]
const EDGES: readonly (readonly [string, Words])[] = [
  ['none', ['No border', 'Kein Rahmen']],
  ['all', ['All borders', 'Alle Rahmenlinien']],
  ['outside', ['Outside borders', 'Rahmenlinien außen']],
  ['inside', ['Inside borders', 'Rahmenlinien innen']],
  ['top', ['Top border', 'Rahmenlinie oben']],
  ['bottom', ['Bottom border', 'Rahmenlinie unten']],
  ['left', ['Left border', 'Rahmenlinie links']],
  ['right', ['Right border', 'Rahmenlinie rechts']],
  ['insideH', ['Inside horizontal borders', 'Horizontale Rahmenlinien innen']],
  ['insideV', ['Inside vertical borders', 'Vertikale Rahmenlinien innen']],
  ['diagDown', ['Diagonal down', 'Diagonal nach unten']],
  ['diagUp', ['Diagonal up', 'Diagonal nach oben']],
]
const MARGINS: readonly (readonly [string, Words])[] = [
  ['normal', ['Normal', 'Normal']],
  ['none', ['None', 'Keine']],
  ['narrow', ['Narrow', 'Schmal']],
  ['wide', ['Wide', 'Breit']],
]

function styles(model: Model): readonly Choice[] {
  const { shape } = model.state.status
  const place = shape?.place
  const kind = shape?.data.kind
  const now = (kind as { style?: string } | undefined)?.style
  const area = place ? ([place.x, place.y, place.w, Math.min(place.h, place.w * 0.62)] as const) : undefined
  const one = (style: string, words: Words): Choice => ({ key: style, id: 'table.style', params: { style }, words, on: style === now, area })
  return [
    one('none', ['No style, no grid', 'Keine Formatvorlage, kein Raster']),
    one('grid', ['No style, table grid', 'Keine Formatvorlage, Tabellenraster']),
    ...KINDS.flatMap(([name, words]) => [one(`${name}-tx1`, words), ...[1, 2, 3, 4, 5, 6].map((at) => one(`${name}-accent${at}`, [`${words[0]}, accent ${at}`, `${words[1]}, Akzent ${at}`]))]),
  ]
}

export const tableDesign = (model: Model): Tab => {
  const kind = model.state.status.shape?.data.kind
  const tick = ([key, fact, words]: (typeof OPTIONS)[number]): Control => ({ kind: 'own', key, words, draw: () => <Tick words={words} on={kind?.[fact] === true} onChange={(on) => model.run({ id: 'table.options', params: { [key]: on }, words })} /> })
  const choices = styles(model)
  return {
    key: 'tableDesign',
    words: ['Table design', 'Tabellenentwurf'],
    context: true,
    groups: [
      { key: 'options', words: ['Style options', 'Optionen für Vorlagen'], icon: Table, blocks: [{ stack: OPTIONS.slice(0, 3).map(tick) }, { stack: OPTIONS.slice(3).map(tick) }] },
      {
        key: 'styles',
        words: ['Table styles', 'Tabellenformatvorlagen'],
        icon: Table,
        blocks: [
          { wide: { kind: 'own', key: 'styles', words: ['Table styles', 'Tabellenformatvorlagen'], draw: () => <LookStrip model={model} words={['Table styles', 'Tabellenformatvorlagen']} choices={choices} quick={choices.slice(16, 23)} width={86} columns={7} /> } },
          {
            stack: [
              menu('', ['Shading', 'Schattierung'], PaintBucket, [deckColour(model, 'table.cellFill', ['Shading', 'Schattierung'], { words: ['No fill', 'Keine Füllung'], params: { none: true } })]),
              menu('', ['Borders', 'Rahmen'], Grid2x2, EDGES.map(([which, words]) => ({ id: 'table.borders', params: { which }, words }))),
              effectsMenu(model),
            ],
          },
        ],
      },
      {
        key: 'pen',
        words: ['Border colour', 'Rahmenfarbe'],
        icon: Grid2x2,
        blocks: [
          {
            stack: [
              menu('', ['Border colour', 'Rahmenfarbe'], PaintBucket, [deckColour(model, 'table.borders', ['Border colour', 'Rahmenfarbe'], undefined, { which: 'all' })]),
              menu('', ['Border weight', 'Rahmenstärke'], Grid2x2, [0.5, 1, 1.5, 2.25, 3, 4.5].map((width) => ({ id: 'table.borders', params: { which: 'all', width }, words: [`${width} pt`, `${String(width).replace('.', ',')} pt`] as const }))),
            ],
          },
        ],
      },
    ],
  }
}

const ACROSS: readonly (readonly [string, Words, typeof AlignLeft])[] = [
  ['left', ['Align left', 'Linksbündig'], AlignLeft],
  ['center', ['Centre', 'Zentriert'], AlignCenter],
  ['right', ['Align right', 'Rechtsbündig'], AlignRight],
  ['justify', ['Justify', 'Blocksatz'], AlignJustify],
]
const DOWN: readonly (readonly [string, Words, typeof AlignLeft])[] = [
  ['top', ['Align top', 'Oben ausrichten'], AlignVerticalJustifyStart],
  ['middle', ['Centre vertically', 'Vertikal zentrieren'], AlignVerticalJustifyCenter],
  ['bottom', ['Align bottom', 'Unten ausrichten'], AlignVerticalJustifyEnd],
]

export const tableLayout = (model: Model): Tab => {
  const { state } = model
  const kind = state.status.shape?.data.kind
  const [row, col] = state.view.text?.cell ?? [0, 0]
  const rows = kind?.rows ?? 1
  const cell = (key: 'height' | 'width', words: Words, value: number): Control => ({ kind: 'own', key, words, draw: () => <Amount words={words} value={value} unit="length" step={0.25} least={5} onChoose={(next) => model.run(key === 'height' ? { id: 'table.rowHeight', params: { row, height: next }, words } : { id: 'table.columnWidth', params: { col, width: next }, words })} /> })
  return {
    key: 'tableLayout',
    words: ['Table layout', 'Tabellenlayout'],
    context: true,
    groups: [
      { key: 'table', words: ['Table', 'Tabelle'], icon: Table, blocks: [{ big: menu('', ['Select', 'Auswählen'], SquareDashed, [{ id: 'ui.selectCells', params: { what: 'table' }, words: ['Select table', 'Tabelle auswählen'] }, { id: 'ui.selectCells', params: { what: 'column' }, words: ['Select column', 'Spalte auswählen'] }, { id: 'ui.selectCells', params: { what: 'row' }, words: ['Select row', 'Zeile auswählen'] }]) }] },
      {
        key: 'rows',
        words: ['Rows & columns', 'Zeilen und Spalten'],
        icon: Rows3,
        blocks: [
          { big: menu('', ['Delete', 'Löschen'], Trash2, [{ id: 'table.deleteColumn', words: ['Delete columns', 'Spalten löschen'] }, { id: 'table.deleteRow', words: ['Delete rows', 'Zeilen löschen'] }, { id: 'edit.delete', words: ['Delete table', 'Tabelle löschen'] }]) },
          { stack: [button('table.insertRowAbove', ['Insert above', 'Darüber einfügen'], ArrowUpToLine), button('table.insertRowBelow', ['Insert below', 'Darunter einfügen'], ArrowDownToLine)] },
          { stack: [button('table.insertColumnLeft', ['Insert left', 'Links einfügen'], ArrowLeftToLine), button('table.insertColumnRight', ['Insert right', 'Rechts einfügen'], ArrowRightToLine)] },
        ],
      },
      { key: 'merge', words: ['Merge', 'Zusammenführen'], icon: Combine, blocks: [{ stack: [button('ui.mergeCells', ['Merge cells', 'Zellen verbinden'], Combine), button('table.split', ['Split cells', 'Zellen teilen'], SplitSquareHorizontal)] }] },
      {
        key: 'size',
        words: ['Cell size', 'Zellengröße'],
        icon: MoveHorizontal,
        blocks: [
          { stack: [cell('height', ['Height', 'Höhe'], (state.status.shape?.place.h ?? 0) / rows), cell('width', ['Width', 'Breite'], kind?.cols?.[col] ?? 0)] },
          { stack: [button('table.distributeRows', ['Distribute rows', 'Zeilen verteilen'], Rows3), button('table.distributeColumns', ['Distribute columns', 'Spalten verteilen'], Grid2x2)] },
        ],
      },
      {
        key: 'alignment',
        words: ['Alignment', 'Ausrichtung'],
        icon: AlignCenter,
        blocks: [
          { rows: [ACROSS.map(([align, words, icon]) => button('table.cellAlign', words, icon, { params: { align } })), DOWN.map(([anchor, words, icon]) => button('table.cellAlign', words, icon, { params: { anchor } }))] },
          { stack: [menu('', ['Text direction', 'Textrichtung'], Type, [{ id: 'format.direction', params: { dir: 'horizontal' }, words: ['Horizontal', 'Horizontal'] }, { id: 'format.direction', params: { dir: 'rotate90' }, words: ['Rotate 90°', 'Um 90° drehen'] }, { id: 'format.direction', params: { dir: 'rotate270' }, words: ['Rotate 270°', 'Um 270° drehen'] }]), menu('', ['Cell margins', 'Zellbegrenzungen'], SquareDashed, MARGINS.map(([preset, words]) => ({ id: 'table.cellMargins', params: { preset }, words })))] },
        ],
      },
      { ...sizeGroup(model), key: 'tableSize', words: ['Table size', 'Tabellengröße'], icon: Table },
      { ...arrange, icon: Layers },
    ],
  }
}
