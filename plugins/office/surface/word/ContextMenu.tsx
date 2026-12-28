import { Bold, ClipboardPaste, Copy, FileSpreadsheet, Highlighter, Italic, Link2, MessageSquarePlus, Pilcrow, Scissors, Subtitles, Table, Trash2, Type, Underline } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { ControlView, MenuList } from '../ui/Control.tsx'
import { Popup } from '../ui/Popup.tsx'
import { button, type Entry } from '../ui/ribbon.ts'
import { looks, type Model } from './model.ts'

type Issue = { text?: string; suggestions?: string[] } | null

function entriesOf(model: Model, issue: Issue): Entry[] {
  const { disabled, view, status } = model.state
  const entries: Entry[] = []
  if (issue?.text) {
    const words = (issue.suggestions ?? []).slice(0, 5)
    entries.push(...words.map((text) => ({ id: 'review.applySuggestion', params: { text }, words: [text, text] as const })))
    entries.push({ id: 'review.ignoreAll', words: ['Ignore all', 'Alle ignorieren'] }, { id: 'ui.learn', params: { word: issue.text }, words: ['Add to dictionary', 'Zum Wörterbuch hinzufügen'] }, { line: true })
  }
  entries.push({ id: 'ui.cut', words: ['Cut', 'Ausschneiden'], icon: Scissors }, { id: 'ui.copy', words: ['Copy', 'Kopieren'], icon: Copy }, { id: 'ui.paste', words: ['Paste', 'Einfügen'], icon: ClipboardPaste }, { line: true })
  if (!disabled.has('table.deleteTable')) {
    entries.push(
      { id: 'table.insertRowAbove', words: ['Insert row above', 'Zeile darüber einfügen'], icon: Table },
      { id: 'table.insertRowBelow', words: ['Insert row below', 'Zeile darunter einfügen'] },
      { id: 'table.insertColumnLeft', words: ['Insert column left', 'Spalte links einfügen'] },
      { id: 'table.insertColumnRight', words: ['Insert column right', 'Spalte rechts einfügen'] },
      { id: 'table.deleteRow', words: ['Delete row', 'Zeile löschen'], icon: Trash2 },
      { id: 'table.deleteColumn', words: ['Delete column', 'Spalte löschen'] },
      { id: 'table.merge', words: ['Merge cells', 'Zellen verbinden'] },
      { id: 'ui.tableProperties', words: ['Table properties…', 'Tabelleneigenschaften …'] },
      { line: true },
    )
  }
  if (view.object) return [...entries, ...(view.held?.chart ? [{ id: 'ui.chartData', words: ['Edit data…', 'Daten bearbeiten …'], icon: FileSpreadsheet } as const] : []), { id: 'ui.altText', words: ['Alt text', 'Alternativtext'], icon: Subtitles }, { id: 'ui.caption', words: ['Insert caption…', 'Beschriftung einfügen …'] }]
  return [
    ...entries,
    { id: 'ui.font', words: ['Font…', 'Schriftart …'], icon: Type },
    { id: 'ui.paragraph', words: ['Paragraph…', 'Absatz …'], icon: Pilcrow },
    ...(status.link ? [{ id: 'surface.follow', words: ['Open link', 'Link öffnen'] } as const] : []),
    { id: 'ui.link', words: ['Link…', 'Link …'], icon: Link2 },
    { id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'], icon: MessageSquarePlus },
  ]
}

export function MiniBar({ model }: { model: Model }) {
  const controls = [
    button('format.bold', ['Bold', 'Fett'], Bold, { on: looks(model, 'bold') }),
    button('format.italic', ['Italic', 'Kursiv'], Italic, { on: looks(model, 'italic') }),
    button('format.underline', ['Underline', 'Unterstrichen'], Underline, { on: looks(model, 'underline') }),
    button('format.highlight', ['Highlight', 'Hervorheben'], Highlighter, { params: { color: 'yellow' } }),
    button('ui.link', ['Link', 'Link'], Link2),
    button('ui.newComment', ['Comment', 'Kommentar'], MessageSquarePlus),
  ]
  return (
    <div className="mini">
      {controls.map((control, index) => (
        <ControlView key={index} control={control} size="small" />
      ))}
    </div>
  )
}

export function ContextMenu({ model, at, onClose }: { model: Model; at: { x: number; y: number }; onClose: () => void }) {
  const say = useWords()
  const anchor = useRef<HTMLElement>(null)
  const [issue, setIssue] = useState<Issue | undefined>(undefined)
  useEffect(() => void model.session.ask<Issue>('review.suggestions').then(setIssue), [model.session])
  return (
    <>
      <i ref={anchor} style={{ position: 'fixed', left: at.x, top: at.y, width: 0, height: 0 }} />
      {issue === undefined ? null : (
        <Popup anchor={anchor} label={say(['Menu', 'Menü'])} role="dialog" onClose={onClose}>
          <MiniBar model={model} />
          <hr />
          <MenuList items={entriesOf(model, issue)} close={onClose} label={say(['Commands', 'Befehle'])} />
        </Popup>
      )}
    </>
  )
}
