import { Bold, ClipboardPaste, Copy, Eraser, Filter, Italic, Link2, MessageSquarePlus, StickyNote, Subtitles, PaintBucket, Percent, RefreshCw, Scissors, Trash2, Type } from 'lucide-react'
import { useRef } from 'react'
import { useWords } from '../core/words.ts'
import { ControlView, MenuList } from '../ui/Control.tsx'
import { Popup } from '../ui/Popup.tsx'
import { button, type Entry } from '../ui/ribbon.ts'
import type { Model } from './model.ts'
import { openLink } from './names.ts'
import { LAST_COL, LAST_ROW } from './names.ts'

const LINE: Entry = { line: true }

const CLIPBOARD: readonly Entry[] = [
  { id: 'ui.cut', words: ['Cut', 'Ausschneiden'], icon: Scissors },
  { id: 'ui.copy', words: ['Copy', 'Kopieren'], icon: Copy },
  { id: 'ui.paste', words: ['Paste', 'Einfügen'], icon: ClipboardPaste },
]

const OBJECT: Readonly<Record<string, readonly Entry[]>> = {
  chart: [
    { id: 'ui.chartType', words: ['Change chart type…', 'Diagrammtyp ändern …'] },
    { id: 'ui.chartData', words: ['Select data…', 'Daten auswählen …'] },
    { id: 'ui.chartTitles', words: ['Titles and legend', 'Titel und Legende'] },
    LINE,
  ],
  equation: [{ id: 'ui.equation', words: ['Edit equation…', 'Formel bearbeiten …'] }, LINE],
  shape: [{ id: 'ui.shapeText', words: ['Edit text…', 'Text bearbeiten …'] }, LINE],
}

function objectEntries({ state }: Model): readonly Entry[] {
  const { kind, id } = state.chosen ?? { kind: 'shape', id: 0 }
  const equation = kind === 'shape' && state.window?.objects.some((thing) => thing.kind === kind && thing.id === id && thing.shape === 'Equation')
  return [
    ...(OBJECT[equation ? 'equation' : kind] ?? []),
    { id: 'arrange.bringForward', params: { kind, id, toFront: true }, words: ['Bring to front', 'In den Vordergrund'] },
    { id: 'arrange.sendBackward', params: { kind, id, toBack: true }, words: ['Send to back', 'In den Hintergrund'] },
    { id: 'ui.objectSize', words: ['Size and properties', 'Größe und Eigenschaften'] },
    ...(equation ? [] : [{ id: 'ui.altText', params: { open: true }, words: ['Alt text…', 'Alternativtext …'] as const, icon: Subtitles }]),
    LINE,
    { id: 'object.delete', params: { kind, id }, words: ['Delete', 'Löschen'], icon: Trash2 },
  ]
}

const ROWS: readonly Entry[] = [
  { id: 'home.insertRows', words: ['Insert', 'Zellen einfügen'] },
  { id: 'home.deleteRows', words: ['Delete', 'Zellen löschen'], icon: Trash2 },
  { id: 'edit.clearContents', words: ['Clear contents', 'Inhalte löschen'], icon: Eraser },
  LINE,
  { id: 'ui.formatCells', words: ['Format cells…', 'Zellen formatieren …'], icon: Type },
  { id: 'ui.rowHeight', words: ['Row height…', 'Zeilenhöhe …'] },
  { id: 'home.hideRows', words: ['Hide', 'Ausblenden'] },
  { id: 'home.unhideRows', words: ['Unhide', 'Einblenden'] },
]

const COLS: readonly Entry[] = [
  { id: 'home.insertColumns', words: ['Insert', 'Zellen einfügen'] },
  { id: 'home.deleteColumns', words: ['Delete', 'Zellen löschen'], icon: Trash2 },
  { id: 'edit.clearContents', words: ['Clear contents', 'Inhalte löschen'], icon: Eraser },
  LINE,
  { id: 'ui.formatCells', words: ['Format cells…', 'Zellen formatieren …'], icon: Type },
  { id: 'ui.columnWidth', words: ['Column width…', 'Spaltenbreite …'] },
  { id: 'home.hideColumns', words: ['Hide', 'Ausblenden'] },
  { id: 'home.unhideColumns', words: ['Unhide', 'Einblenden'] },
]

const PIVOT: readonly Entry[] = [
  LINE,
  { id: 'pivot.refresh', words: ['Refresh', 'Aktualisieren'], icon: RefreshCw },
  { id: 'pivot.showDetails', words: ['Show details', 'Details anzeigen'] },
  { id: 'ui.pivot', params: { open: true }, words: ['Field list', 'Feldliste'] },
  { id: 'ui.pivotSource', words: ['Change source…', 'Datenquelle ändern …'] },
  LINE,
  { id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'], icon: MessageSquarePlus },
  { id: 'ui.formatCells', words: ['Format cells…', 'Zellen formatieren …'], icon: Type },
]

function remarks(held: Model['state']['view']['cell']['comment']): readonly Entry[] {
  const comment: Entry = { id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'], icon: MessageSquarePlus }
  if (!held) return [comment, { id: 'ui.newNote', words: ['New note', 'Neue Notiz'], icon: StickyNote }]
  if (held.threaded) return [{ ...comment, words: ['Reply to comment', 'Auf Kommentar antworten'] }, { id: 'review.deleteComment', words: ['Delete comment', 'Kommentar löschen'] }]
  return [{ id: 'ui.newNote', words: ['Edit note', 'Notiz bearbeiten'], icon: StickyNote }, { id: 'review.deleteComment', words: ['Delete note', 'Notiz löschen'] }]
}

function cellEntries({ state }: Model): readonly Entry[] {
  const { cell } = state.view
  const { table, pivot } = state.status
  if (pivot) return PIVOT
  return [
    { id: 'ui.pasteSpecial', words: ['Paste special…', 'Inhalte einfügen …'] },
    LINE,
    ...(table
      ? ([
          { id: 'home.insertRows', words: ['Insert table row', 'Tabellenzeile einfügen'] },
          { id: 'home.deleteRows', words: ['Delete table row', 'Tabellenzeile löschen'] },
        ] as const)
      : ([
          { id: 'ui.insertCells', words: ['Insert…', 'Zellen einfügen …'] },
          { id: 'ui.deleteCells', words: ['Delete…', 'Zellen löschen …'] },
        ] as const)),
    { id: 'edit.clearContents', words: ['Clear contents', 'Inhalte löschen'], icon: Eraser },
    LINE,
    { id: 'data.sortAscending', words: ['Sort ascending', 'Aufsteigend sortieren'] },
    { id: 'data.sortDescending', words: ['Sort descending', 'Absteigend sortieren'] },
    { id: 'data.filter', words: ['Filter', 'Filter'], icon: Filter, on: () => state.status.filter },
    LINE,
    ...remarks(cell.comment),
    LINE,
    { id: 'ui.formatCells', words: ['Format cells…', 'Zellen formatieren …'], icon: Type },
    { id: 'ui.link', words: cell.link ? ['Edit link…', 'Link bearbeiten …'] : ['Link…', 'Link …'], icon: Link2 },
    ...(cell.link ? [openLink(cell.link)] : []),
    ...(cell.link ? [{ id: 'edit.clearHyperlinks', words: ['Remove link', 'Link entfernen'] } as const] : []),
    { id: 'ui.defineName', words: ['Define name…', 'Namen definieren …'] },
  ]
}

function MiniBar({ model }: { model: Model }) {
  const { look } = model.state.status
  const controls = [
    button('home.bold', ['Bold', 'Fett'], Bold, { on: () => look.bold }),
    button('home.italic', ['Italic', 'Kursiv'], Italic, { on: () => look.italic }),
    button('home.fillColor', ['Yellow fill', 'Gelbe Füllung'], PaintBucket, { params: { color: '#FFFF00' } }),
    button('home.percent', ['Percent', 'Prozentformat'], Percent),
    button('edit.clearFormats', ['Clear formats', 'Formate löschen'], Eraser),
  ]
  return (
    <div className="mini">
      {controls.map((control, index) => (
        <ControlView key={index} control={control} size="small" />
      ))}
    </div>
  )
}

export function Menu({ model, at, onClose }: { model: Model; at: { x: number; y: number }; onClose: () => void }) {
  const say = useWords()
  const anchor = useRef<HTMLElement>(null)
  const { chosen, view } = model.state
  const [top, left, bottom, right] = view.ranges[0] ?? [0, 0, 0, 0]
  const rows = left === 0 && right === LAST_COL
  const cols = top === 0 && bottom === LAST_ROW
  const own = chosen ? objectEntries(model) : [...CLIPBOARD, ...(rows && !cols ? ROWS : cols && !rows ? COLS : cellEntries(model))]
  return (
    <>
      <i ref={anchor} style={{ position: 'fixed', left: at.x, top: at.y, width: 0, height: 0 }} />
      <Popup anchor={anchor} label={say(['Menu', 'Menü'])} role="dialog" onClose={onClose}>
        {chosen || model.readOnly ? null : (
          <>
            <MiniBar model={model} />
            <hr />
          </>
        )}
        <MenuList items={own} close={onClose} label={say(['Commands', 'Befehle'])} />
      </Popup>
    </>
  )
}
