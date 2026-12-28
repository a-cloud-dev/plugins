import { ChevronLeft, ChevronRight, Lock, Plus } from 'lucide-react'
import { useEffect, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { useWords } from '../core/words.ts'
import { EntryMenu } from '../ui/Control.tsx'
import type { Entry } from '../ui/ribbon.ts'
import { colourEntry } from '../ui/look.tsx'
import type { Model } from './model.ts'

const entries = (model: Model, sheet: number): readonly Entry[] => [
  { id: 'home.insertSheet', params: { before: sheet }, words: ['Insert', 'Einfügen'] },
  { id: 'home.deleteSheet', params: { sheet }, words: ['Delete', 'Löschen'] },
  { id: 'ui.renameSheet', params: { sheet }, words: ['Rename', 'Umbenennen'] },
  { id: 'ui.moveSheet', params: { sheet }, words: ['Move or copy…', 'Verschieben oder kopieren …'] },
  { id: 'ui.protectSheet', words: ['Protect sheet…', 'Blatt schützen …'], icon: Lock },
  { line: true },
  { id: 'sheet.hide', params: { sheet }, words: ['Hide', 'Ausblenden'] },
  { id: 'ui.unhideSheet', words: ['Unhide…', 'Einblenden …'] },
  { line: true },
  { heading: ['Tab colour', 'Registerfarbe'] },
  colourEntry(
    { run: (action) => model.run({ ...action, params: { ...action.params, sheet } }) },
    'sheet.tabColor',
    ['Tab colour', 'Registerfarbe'],
    ['No colour', 'Keine Farbe'],
    model.state.view.sheets[sheet]?.color?.slice(1).toUpperCase() ?? null,
    'none',
  ),
]

function useDragging(model: Model) {
  const [over, setOver] = useState<number | null>(null)
  const from = useRef<{ sheet: number; x: number } | null>(null)
  const at = (event: PointerEvent): number | null => {
    const tab = document.elementFromPoint(event.clientX, event.clientY)?.closest<HTMLElement>('[data-sheet]')
    return tab ? Number(tab.dataset.sheet) : null
  }
  return {
    over,
    down: (event: PointerEvent, sheet: number) => (from.current = event.button === 0 && !model.readOnly ? { sheet, x: event.clientX } : null),
    move: (event: PointerEvent) => from.current && Math.abs(event.clientX - from.current.x) > 8 && setOver(at(event)),
    up: (event: PointerEvent) => {
      const held = from.current
      from.current = null
      const to = over
      setOver(null)
      if (held && to !== null && to !== held.sheet) void model.session.run('sheet.move', { sheet: held.sheet, to, copy: event.ctrlKey || event.metaKey })
    },
  }
}

export function SheetTabs({ model, renaming, onRename }: { model: Model; renaming: number | null; onRename: (sheet: number | null) => void }) {
  const say = useWords()
  const { session, state, readOnly, editing } = model
  const { sheets, sheet } = state.view
  const [menu, setMenu] = useState<number | null>(null)
  const anchor = useRef<HTMLElement | null>(null)
  const strip = useRef<HTMLDivElement>(null)
  const dragging = useDragging(model)
  useEffect(() => void strip.current?.querySelector('[aria-selected=true]')?.scrollIntoView({ block: 'nearest', inline: 'nearest' }), [sheet])
  const go = async (to: number, byKey = false) => {
    if (editing.now && !editing.pointing) if (!(await editing.commit('stay'))) return
    await session.run('sheet.activate', { sheet: to })
    if (!byKey && !strip.current?.querySelector('input')) model.focus()
  }
  const rename = (at: number, name: string) => {
    onRename(null)
    model.focus()
    if (name && name !== sheets[at]?.name) void session.run('sheet.rename', { sheet: at, name })
  }
  const press = (event: KeyboardEvent, at: number) => {
    const to = { ArrowRight: at + 1, ArrowLeft: at - 1 }[event.key]
    if (to !== undefined && sheets[to]) void go(to, true)
  }
  return (
    <div className="sheet-tabs">
      <button type="button" className="control small" aria-label={say(['Back', 'Zurück'])} onClick={() => strip.current?.scrollBy({ left: -160, behavior: 'smooth' })}>
        <ChevronLeft size={14} aria-hidden />
      </button>
      <button type="button" className="control small" aria-label={say(['On', 'Weiter'])} onClick={() => strip.current?.scrollBy({ left: 160, behavior: 'smooth' })}>
        <ChevronRight size={14} aria-hidden />
      </button>
      {readOnly ? null : (
        <button type="button" className="control small" title={say(['New sheet (Shift+F11)', 'Neues Blatt (Umschalt+F11)'])} aria-label={say(['New sheet', 'Neues Blatt'])} onClick={() => void session.run('home.insertSheet', { before: sheet + 1 }).then(model.focus)}>
          <Plus size={15} aria-hidden />
        </button>
      )}
      <div ref={strip} role="tablist" aria-label={say(['Sheets', 'Blätter'])}>
        {sheets.map(({ name, color, hidden }, at) =>
          hidden ? null : renaming === at ? (
            <input key={at} autoFocus defaultValue={name} aria-label={say(['Name of the sheet', 'Name des Blatts'])} size={Math.max(4, name.length)} onFocus={(event) => event.currentTarget.select()} onBlur={(event) => rename(at, event.currentTarget.value.trim())} onKeyDown={(event) => (event.stopPropagation(), event.key === 'Enter' ? event.currentTarget.blur() : event.key === 'Escape' ? onRename(null) : undefined)} />
          ) : (
            <button
              key={at}
              type="button"
              role="tab"
              data-sheet={at}
              className={dragging.over === at ? 'over' : undefined}
              aria-selected={at === sheet}
              tabIndex={at === sheet ? 0 : -1}
              style={color ? { boxShadow: `inset 0 -3px ${color}` } : undefined}
              onClick={() => void go(at)}
              onDoubleClick={() => !readOnly && onRename(at)}
              onKeyDown={(event) => press(event, at)}
              onPointerDown={(event) => dragging.down(event, at)}
              onPointerMove={dragging.move}
              onPointerUp={dragging.up}
              onContextMenu={(event) => {
                event.preventDefault()
                if (readOnly) return
                anchor.current = event.currentTarget
                void go(at).then(() => setMenu(at))
              }}
            >
              {name}
            </button>
          ),
        )}
      </div>
      {menu === null ? null : <EntryMenu anchor={anchor} words={['Sheet', 'Blatt']} items={entries(model, menu)} onClose={() => setMenu(null)} />}
    </div>
  )
}
