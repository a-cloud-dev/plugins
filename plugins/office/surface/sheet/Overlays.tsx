import { ChevronDown, ExternalLink, MessageSquare } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { Popup } from '../ui/Popup.tsx'
import type { Editing } from './editing.ts'
import type { Model } from './model.ts'
import { openLink } from './names.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'

export function ListButton({ model, stage, open, onOpen }: { model: Model; stage: Stage; open: boolean; onOpen: (open: boolean) => void }) {
  const say = useWords()
  const anchor = useRef<HTMLButtonElement>(null)
  const [items, setItems] = useState<readonly string[]>([])
  const { cell } = model.state.view
  const { session } = model
  useStageMoves(stage)
  useEffect(() => {
    if (open) void session.ask<{ items: string[] }>('data.validationList').then((found) => setItems(found?.items ?? []))
  }, [open, session, cell.name])
  const at = stage.framed(cell.frame)
  if (!at) return null
  const choose = (text: string) => {
    onOpen(false)
    void session.run('surface.enter', { text, then: 'stay' })
  }
  return (
    <>
      <button ref={anchor} type="button" className="list-button" style={{ left: at.left + at.width + 1, top: at.top + at.height - 20 }} aria-haspopup="listbox" aria-expanded={open} aria-label={say(['Choose from the list', 'Aus der Liste wählen'])} onClick={() => onOpen(!open)}>
        <ChevronDown size={13} aria-hidden />
      </button>
      {open && items.length ? (
        <Popup anchor={anchor} label={say(['List', 'Liste'])} role="listbox" onClose={() => onOpen(false)}>
          {items.map((text) => (
            <button key={text} type="button" role="option" className="entry" aria-selected={text === cell.text} onClick={() => choose(text)}>
              <span>{text}</span>
            </button>
          ))}
        </Popup>
      ) : null}
    </>
  )
}

export function CellCard({ model, stage }: { model: Model; stage: Stage }) {
  const say = useWords()
  useStageMoves(stage)
  const { cell } = model.state.view
  const at = stage.framed(cell.frame)
  if (!at || (!cell.link && !cell.comment)) return null
  return (
    <div className="cell-card" style={cell.link && !cell.comment ? { left: at.left, top: at.top + at.height + 4 } : { left: at.left + at.width + 8, top: at.top }}>
      {cell.link ? (
        <button type="button" className="link" onClick={() => cell.link && model.run(openLink(cell.link))}>
          <ExternalLink size={13} aria-hidden /> {cell.link.replace(/^mailto:/, '')}
        </button>
      ) : null}
      {cell.comment ? (
        <button type="button" className="remark" onClick={() => model.change({ pane: 'comments' })}>
          <MessageSquare size={13} aria-hidden /> <b>{cell.comment.author || say(['Note', 'Notiz'])}</b>
          <p>{cell.comment.text}</p>
        </button>
      ) : null}
    </div>
  )
}

export function Asking({ editing }: { editing: Editing }) {
  const say = useWords()
  const { question } = useStore(editing.store, (held) => held)
  if (!question) return null
  const own = question.message.startsWith("This value doesn't match") ? '' : question.message
  const message = own || say(['This value does not fit the rule of the cell.', 'Dieser Wert passt nicht zur Regel der Zelle.'])
  return (
    <Dialog words={question.title ? [question.title, question.title] : ['Check the value', 'Wert prüfen']} submit={question.hard ? ['Change', 'Ändern'] : ['Keep it', 'Übernehmen']} onClose={() => editing.answer()} onSubmit={() => (question.hard ? editing.answer() : void editing.commit(question.then, true))} error={null}>
      <p>{message}</p>
    </Dialog>
  )
}
