import { Check, MessageSquarePlus, Trash2, Undo2 } from 'lucide-react'
import { use, useEffect, useState } from 'react'
import { LocaleContext, useWords } from '../../core/words.ts'
import { moveHere, useBegun } from '../../ui/begun.ts'
import { Draft } from '../../ui/Draft.tsx'
import { Pane } from '../../ui/Pane.tsx'
import { Reply } from '../../ui/Reply.tsx'
import { shownTime } from '../../ui/time.ts'
import { send } from '../dialogs/send.ts'
import type { Model } from '../model.ts'

type Said = { author: string; text: string; date: string }
type Remark = Said & { resolved: boolean; replies: readonly Said[]; slide: number; index: number }

function useRemarks({ session, state }: Model): readonly Remark[] | null {
  const [remarks, setRemarks] = useState<readonly Remark[] | null>(null)
  const { revision, slides } = state.view
  const count = slides.reduce((sum, { comments }) => sum + comments, 0)
  useEffect(() => {
    let left = false
    const read = async () => {
      const lists = await Promise.all(slides.map(({ comments }, slide) => (comments ? session.ask<Omit<Remark, 'slide' | 'index'>[]>('comment.list', { slide }).then((list) => (list ?? []).map((remark, index) => ({ ...remark, slide, index }))) : [])))
      if (!left) setRemarks(lists.flat())
    }
    void read()
    return () => void (left = true)
  }, [session, revision, count])
  return remarks
}

function Thread({ model, remark }: { model: Model; remark: Remark }) {
  const say = useWords()
  const locale = use(LocaleContext)
  const { session, state, readOnly } = model
  const go = () => (state.view.slide === remark.slide ? Promise.resolve() : session.run('slide.go', { index: remark.slide }))
  const act = async (id: string, params: object = {}) => {
    await go()
    await session.run(id, { index: remark.index, ...params })
  }
  const again = remark.resolved ? say(['Open again', 'Wieder öffnen']) : say(['Resolve', 'Erledigt'])
  return (
    <li className={remark.resolved ? 'thread done' : 'thread'}>
      {[remark, ...remark.replies].map(({ author, text, date }, at) => (
        <article key={at}>
          <button type="button" className="jump" onClick={() => void go()}>
            <b>{author}</b>
            {at ? null : <span>{say([`Slide ${state.view.first + remark.slide}`, `Folie ${state.view.first + remark.slide}`])}</span>}
            {date ? <time dateTime={date}>{shownTime(date, locale)}</time> : null}
          </button>
          <p>{text}</p>
        </article>
      ))}
      {readOnly ? null : (
        <footer>
          <Reply onSend={(text) => void act('comment.reply', { text })} />
          <button type="button" className="ac-icon-button" aria-label={again} title={again} onClick={() => void act('comment.resolve', { resolved: !remark.resolved })}>
            {remark.resolved ? <Undo2 size={15} aria-hidden /> : <Check size={15} aria-hidden />}
          </button>
          <button type="button" className="ac-icon-button" aria-label={say(['Delete', 'Löschen'])} title={say(['Delete', 'Löschen'])} onClick={() => void act('comment.delete')}>
            <Trash2 size={15} aria-hidden />
          </button>
        </footer>
      )}
    </li>
  )
}

export function Comments({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const remarks = useRemarks(model)
  const { remark } = model.frame
  const held = useBegun(model.session, remark, model.state.view.revision)
  return (
    <Pane words={['Comments', 'Kommentare']} onClose={onClose}>
      {model.readOnly ? null : remark !== null ? (
        <Draft text={remark.text} isGone={held?.gone ?? false} onChange={(text) => model.change({ remark: text === null ? null : { ...remark, text } })} onHere={() => model.change({ remark: moveHere(model.session, remark) })} onSend={(text) => send(model, 'surface.remark', { text })} />
      ) : (
        <button type="button" className="ac-button" onClick={() => model.run({ id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'] })}>
          <MessageSquarePlus size={15} aria-hidden /> {say(['New comment', 'Neuer Kommentar'])}
        </button>
      )}
      {remarks?.length === 0 && remark === null ? <p className="soft">{say(['Select an object and comment on it.', 'Wähle ein Objekt und kommentiere es.'])}</p> : null}
      <ul>
        {remarks?.map((remark) => (
          <Thread key={`${remark.slide}:${remark.index}`} model={model} remark={remark} />
        ))}
      </ul>
    </Pane>
  )
}
