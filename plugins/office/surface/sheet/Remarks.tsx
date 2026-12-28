import { useEffect, useLayoutEffect, useRef, type FocusEvent, type KeyboardEvent } from 'react'
import { useWords } from '../core/words.ts'
import { useBegun } from '../ui/begun.ts'
import { Draft, toEnd } from '../ui/Draft.tsx'
import { send } from '../ui/sending.ts'
import { Card } from './Card.tsx'
import type { FrameState, Model } from './model.ts'
import { CellCard } from './Overlays.tsx'
import { hold, rewrite, type Held } from './remark.ts'
import type { Stage } from './stage.ts'

type Writing = NonNullable<FrameState['remark']>
type Props = { model: Model; writing: Writing; held: Held | null; onText: (text: string) => void; onSend: (text: string) => Promise<string | null> }

function Note({ model, writing, held, onText, onSend }: Props) {
  const say = useWords()
  const field = useRef<HTMLTextAreaElement>(null)
  useEffect(() => toEnd(field.current), [writing.round])
  const isLeft = useRef(false)
  const keep = async () => {
    isLeft.current = !writing.isRead
    if (!writing.isRead || held?.gone || held?.changed) return
    const isSame = writing.text.trim() === (held?.text ?? '').trim()
    const refused = isSame ? null : await onSend(writing.text)
    if (refused) return model.tell([refused, refused])
    model.change({ remark: null })
  }
  useEffect(() => {
    if (writing.isRead && isLeft.current) void keep()
  }, [writing.isRead])
  return (
    <>
      <b>{held?.author || model.session.author || say(['Note', 'Notiz'])}</b>
      <textarea className="ac-field" ref={field} rows={3} value={writing.text} aria-label={say(['Note', 'Notiz'])} onChange={(event) => onText(event.currentTarget.value)} onBlur={() => void keep()} />
    </>
  )
}

function Changed({ held, onMine }: { held: Held; onMine: () => void }) {
  const say = useWords()
  return (
    <div role="status">
      {held.text === null ? <p>{say(['Someone deleted this note meanwhile.', 'Jemand hat diese Notiz inzwischen gelöscht.'])}</p> : <p>{say(['Someone wrote here meanwhile:', 'Hier hat inzwischen jemand geschrieben:'])}</p>}
      {held.text === null ? null : <blockquote>{held.text}</blockquote>}
      <button type="button" className="ac-button" onClick={onMine}>
        {say(['Use my text', 'Meinen Text nehmen'])}
      </button>
    </div>
  )
}

export function Remarks({ model, stage, isFree }: { model: Model; stage: Stage; isFree: boolean }) {
  const say = useWords()
  const { frame, session, state, change } = model
  const { view } = state
  const { remark: writing } = frame
  const held = useBegun<Held>(session, writing, `${view.revision}:${view.sheet}`)
  const known = writing?.isRead ? held : null
  const [round, isRead] = [writing?.round, writing?.isRead]
  useLayoutEffect(() => {
    if (!held || isRead !== false) return
    const before = held.kind === 'note' ? (held.text ?? '') : ''
    change(rewrite(({ text }) => ({ text: before + text, isRead: true })))
  }, [held, isRead, change])
  useEffect(() => {
    if (round !== undefined) stage.reveal(session.store.get().view.cell.frame)
  }, [round, session, stage])
  const isHere = writing !== null && (!held || held.gone || (held.sheet === view.sheet && held.cell === view.cell.name))
  const card = isFree && !isHere ? <CellCard model={model} stage={stage} /> : null
  if (!writing || model.readOnly) return card
  const at = held && !held.gone ? held.frame : view.cell.frame
  if (!at) return card
  const isNote = held?.gone || !held ? writing.isNote : held.kind === 'note'
  const said = (text: string) => send(model, 'surface.remark', { text, author: session.author })
  const type = (text: string | null) => change(text === null ? { remark: null } : rewrite(() => ({ text })))
  const mine = async () => {
    await session.run('surface.hold', { again: true, shown: held?.text })
    const refused = await said(writing.text)
    if (refused) return model.tell([refused, refused])
    change({ remark: null })
    model.focus()
  }
  const isOver = (event: KeyboardEvent) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    if (!isNote && !writing.text.trim()) change({ remark: null })
    model.focus()
  }
  const left = (event: FocusEvent) => {
    if (!isNote && !writing.text.trim() && !event.currentTarget.contains(event.relatedTarget)) change({ remark: null })
  }
  const again = () => hold(model, isNote, writing)
  return (
    <>
      {card}
      <Card stage={stage} frame={at} under={false} name="cell-card writing">
        <div onKeyDown={isOver} onBlur={left}>
          {isNote ? (
            <>
              <Note model={model} writing={writing} held={known} onText={type} onSend={said} />
              {held?.gone ? (
                <p role="status">
                  {say(['This cell was deleted. Choose another one, your text stays.', 'Diese Zelle wurde gelöscht. Wähle eine andere, dein Text bleibt.'])}{' '}
                  <button type="button" className="ac-button" onClick={again}>
                    {say(['Use this cell', 'Diese Zelle nehmen'])}
                  </button>
                </p>
              ) : null}
            </>
          ) : (
            <>
              {held?.kind === 'reply' ? (
                <p className="said">
                  <b>{held.author}</b> {held.text}
                </p>
              ) : null}
              <Draft key={writing.round} isReply={held?.kind === 'reply'} text={writing.text} isGone={held?.gone ?? false} onChange={type} onHere={again} onSend={said} />
            </>
          )}
          {held?.changed ? <Changed held={held} onMine={() => void mine()} /> : null}
        </div>
      </Card>
    </>
  )
}
