import { Check, MessageSquarePlus, Trash2, Undo2 } from 'lucide-react'
import { use, useEffect, useState } from 'react'
import { LocaleContext, useWords } from '../../core/words.ts'
import { shownTime } from '../../ui/time.ts'
import { Pane } from '../../ui/Pane.tsx'
import type { Model } from '../model.ts'
import { moveHere, useBegun } from '../../ui/begun.ts'
import { Draft } from '../../ui/Draft.tsx'
import { Form } from '../../ui/Form.tsx'
import { send } from '../../ui/sending.ts'

type Comment = { id: number; parent: number | null; author: string; date: string; text: string; resolved: boolean; anchor: object | null }

function Reply({ model, comment }: { model: Model; comment: Comment }) {
  const say = useWords()
  const [text, setText] = useState('')
  return (
    <Form
      className="reply"
      onSend={() => {
        if (!text.trim()) return
        void model.session.run('review.reply', { id: comment.id, text })
        setText('')
      }}
    >
      <input className="ac-field" value={text} placeholder={say(['Reply', 'Antworten'])} aria-label={say(['Reply', 'Antworten'])} onChange={(event) => setText(event.currentTarget.value)} />
    </Form>
  )
}

function Thread({ model, comment, replies, readOnly }: { model: Model; comment: Comment; replies: readonly Comment[]; readOnly: boolean }) {
  const say = useWords()
  const locale = use(LocaleContext)
  const act = (id: string, params: object) => void model.session.run(id, { ...params })
  return (
    <li className={comment.resolved ? 'thread done' : 'thread'}>
      {[comment, ...replies].map((item) => (
        <article key={item.id}>
          <button type="button" className="jump" onClick={() => comment.anchor && act('caret.set', { pos: comment.anchor })}>
            <b>{item.author}</b>
            <time dateTime={item.date}>{shownTime(item.date, locale)}</time>
          </button>
          <p>{item.text}</p>
        </article>
      ))}
      {readOnly ? null : (
        <footer>
          <Reply model={model} comment={comment} />
          <button type="button" className="ac-icon-button" aria-label={comment.resolved ? say(['Open again', 'Wieder öffnen']) : say(['Resolve', 'Erledigt'])} title={comment.resolved ? say(['Open again', 'Wieder öffnen']) : say(['Resolve', 'Erledigt'])} onClick={() => act('review.resolveComment', { id: comment.id })}>
            {comment.resolved ? <Undo2 size={15} aria-hidden /> : <Check size={15} aria-hidden />}
          </button>
          <button type="button" className="ac-icon-button" aria-label={say(['Delete', 'Löschen'])} title={say(['Delete', 'Löschen'])} onClick={() => act('review.deleteComment', { id: comment.id })}>
            <Trash2 size={15} aria-hidden />
          </button>
        </footer>
      )}
    </li>
  )
}

export function Comments({ model, readOnly, onClose }: { model: Model; readOnly: boolean; onClose: () => void }) {
  const say = useWords()
  const [comments, setComments] = useState<readonly Comment[] | null>(null)
  const { revision } = model.state.view
  const { remark } = model.frame
  const held = useBegun(model.session, remark, revision)
  useEffect(() => void model.session.ask<Comment[]>('review.comments').then((list) => setComments(list ?? [])), [model.session, revision])
  return (
    <Pane words={['Comments', 'Kommentare']} onClose={onClose}>
      {readOnly ? null : remark !== null ? (
        <Draft text={remark.text} isGone={held?.gone ?? false} onChange={(text) => model.setFrame({ remark: text === null ? null : { ...remark, text } })} onHere={() => model.setFrame({ remark: moveHere(model.session, remark) })} onSend={(text) => send(model, 'surface.remark', { text })} />
      ) : (
        <button type="button" className="ac-button" onClick={() => model.run({ id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'] })}>
          <MessageSquarePlus size={15} aria-hidden /> {say(['New comment', 'Neuer Kommentar'])}
        </button>
      )}
      {comments?.length === 0 && remark === null ? <p className="soft">{say(['Select a passage and comment on it.', 'Markiere eine Stelle und kommentiere sie.'])}</p> : null}
      <ul>
        {comments
          ?.filter(({ parent }) => parent === null)
          .map((comment) => (
            <Thread key={comment.id} model={model} comment={comment} replies={comments.filter(({ parent }) => parent === comment.id)} readOnly={readOnly} />
          ))}
      </ul>
    </Pane>
  )
}
