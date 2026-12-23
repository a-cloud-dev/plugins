import { Check, MessageSquarePlus, Trash2, Undo2 } from 'lucide-react'
import { use, useEffect, useState } from 'react'
import { LocaleContext, useWords } from '../../core/words.ts'
import { Pane } from '../../ui/Pane.tsx'
import { shownTime } from '../../ui/time.ts'
import type { Model } from '../model.ts'
import { sheetPrefix } from '../names.ts'

type Remark = { sheet: number; cell: string; author: string; text: string; replies: readonly (readonly [author: string, text: string])[]; dates: readonly string[]; threaded: boolean; resolved: boolean }

function Reply({ onSend }: { onSend: (text: string) => void }) {
  const say = useWords()
  const [text, setText] = useState('')
  return (
    <form
      className="reply"
      onSubmit={(event) => {
        event.preventDefault()
        if (!text.trim()) return
        onSend(text)
        setText('')
      }}
    >
      <input value={text} placeholder={say(['Reply', 'Antworten'])} aria-label={say(['Reply', 'Antworten'])} onChange={(event) => setText(event.currentTarget.value)} />
    </form>
  )
}

function Thread({ model, remark }: { model: Model; remark: Remark }) {
  const say = useWords()
  const locale = use(LocaleContext)
  const { session, state, readOnly } = model
  const name = state.view.sheets[remark.sheet]?.name ?? ''
  const go = () => session.run('edit.goTo', { reference: `${sheetPrefix(name)}${remark.cell}` })
  const act = async (id: string, params: object = {}) => {
    await go()
    await session.run(id, { cell: remark.cell, ...params })
  }
  const again = remark.resolved ? say(['Open again', 'Wieder öffnen']) : say(['Resolve', 'Erledigt'])
  const said = [[remark.author, remark.text] as const, ...remark.replies]
  return (
    <li className={remark.resolved ? 'thread done' : 'thread'}>
      {said.map(([author, text], at) => (
        <article key={at}>
          <button type="button" className="jump" onClick={() => void go()}>
            <b>{author}</b>
            {at ? null : <span>{remark.sheet === state.view.sheet ? remark.cell : `${name} ${remark.cell}`}</span>}
            {remark.dates[at] ? <time dateTime={remark.dates[at]}>{shownTime(remark.dates[at], locale)}</time> : null}
          </button>
          <p>{text}</p>
        </article>
      ))}
      {readOnly ? null : (
        <footer>
          {remark.threaded ? <Reply onSend={(text) => void act('review.replyComment', { text, author: session.author })} /> : <span className="soft">{say(['Note', 'Notiz'])}</span>}
          {remark.threaded ? (
            <button type="button" className="control small" aria-label={again} title={again} onClick={() => void act('review.resolveComment', { resolved: !remark.resolved })}>
              {remark.resolved ? <Undo2 size={15} aria-hidden /> : <Check size={15} aria-hidden />}
            </button>
          ) : null}
          <button type="button" className="control small" aria-label={say(['Delete', 'Löschen'])} title={say(['Delete', 'Löschen'])} onClick={() => void act('review.deleteComment')}>
            <Trash2 size={15} aria-hidden />
          </button>
        </footer>
      )}
    </li>
  )
}

export function Comments({ model, onClose }: { model: Model; onClose: () => void }) {
  const say = useWords()
  const [remarks, setRemarks] = useState<readonly Remark[] | null>(null)
  const { revision } = model.state.view
  useEffect(() => void model.session.engine.call<Remark[]>('remarks').then(setRemarks), [model.session, revision])
  return (
    <Pane words={['Comments', 'Kommentare']} onClose={onClose}>
      {model.readOnly ? null : (
        <button type="button" onClick={() => model.run({ id: 'ui.newComment', words: ['New comment', 'Neuer Kommentar'] })}>
          <MessageSquarePlus size={15} aria-hidden /> {say(['New comment', 'Neuer Kommentar'])}
        </button>
      )}
      {remarks?.length === 0 ? <p className="soft">{say(['Select a cell and comment on it.', 'Wähle eine Zelle und kommentiere sie.'])}</p> : null}
      <ul>
        {remarks?.map((remark) => (
          <Thread key={`${remark.sheet}!${remark.cell}`} model={model} remark={remark} />
        ))}
      </ul>
    </Pane>
  )
}
