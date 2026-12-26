import { CheckCheck, CornerDownRight, Ellipsis, FileDown } from 'lucide-react'
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { Popup } from '../../ui/Popup.tsx'
import { ownKeys, useDraft } from '../draft.ts'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import { kindOf, removeComment } from '../layers/Annotations.tsx'
import { sameComment, type Comment } from '../model.ts'
import { inOrder, ORDERS, timeOf, type Order } from '../sorting.ts'
import { stemOf } from '../panels/ExportPanel.tsx'
import { summaryOf, withWords, type Told } from '../summary.ts'
import { Form } from '../../ui/Form.tsx'

const LISTED = 300
const LEFT_OUT = new Set(['Popup', 'Link', 'Widget', 'Redact'])

export function dateOf(pdf: string | null, locale: string): string {
  const at = timeOf(pdf)
  return at === null ? '' : new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(at)
}

function Writing({ start, words, onKeep, onLeave }: { start: string; words: readonly [string, string]; onKeep: (text: string) => void; onLeave: () => void }) {
  const say = useWords()
  const { text, write, finish, drop } = useDraft(start, (words) => onKeep(words.trim()))
  const leave = () => (drop(), onLeave())
  const keep = () => (finish(), onLeave())
  return (
    <Form
      aria-label={say(words)}
      onSubmit={keep}
      onKeyDown={(event) => {
        ownKeys(event)
        if (event.key === 'Escape') leave()
        if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) keep()
      }}
    >
      <textarea autoFocus rows={3} aria-label={say(words)} placeholder={say(words)} value={text} onChange={(event) => write(event.currentTarget.value)} />
      <footer>
        <button type="button" onClick={leave}>
          {say(['Cancel', 'Abbrechen'])}
        </button>
        <button type="submit" className="filled">
          {say(['Keep', 'Übernehmen'])}
        </button>
      </footer>
    </Form>
  )
}

function More({ comment, onWrite }: { comment: Comment; onWrite: () => void }) {
  const host = useHost()
  const say = useWords()
  const button = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  const { page, index } = comment
  const run = (act: () => void) => () => {
    setOpen(false)
    act()
  }
  const done = comment.state === 'Completed'
  return (
    <>
      <IconButton ref={button} icon={Ellipsis} words={['More', 'Mehr']} popup expanded={open} onPress={() => setOpen(!open)} />
      {open ? (
        <Popup anchor={button} label={say(['More', 'Mehr'])} onClose={() => setOpen(false)}>
          <button type="button" role="menuitem" className="entry" onClick={run(onWrite)}>
            {say(['Edit', 'Bearbeiten'])}
          </button>
          <button type="button" role="menuitem" className="entry" onClick={run(() => void host.session.act({ on: 'comment', do: 'state', page, index, state: done ? 'none' : 'completed' }))}>
            {done ? say(['Open again', 'Wieder öffnen']) : say(['Mark as done', 'Als erledigt markieren'])}
          </button>
          <button type="button" role="menuitem" className="entry" onClick={run(() => removeComment(host, comment))}>
            {say(['Delete', 'Löschen'])}
          </button>
        </Popup>
      ) : null}
    </>
  )
}

function Thread({ comment, answers }: { comment: Comment; answers: readonly Comment[] }) {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const box = useRef<HTMLLIElement>(null)
  const chosen = useFrame((frame) => sameComment(comment, frame.comment))
  const wanted = useFrame((frame) => frame.writing && sameComment(comment, frame.comment))
  const [writing, setWriting] = useState<'text' | 'answer' | null>(null)
  const { page, index } = comment
  useEffect(() => void (chosen && box.current?.scrollIntoView({ block: 'nearest' })), [chosen])
  const open = wanted ? 'text' : writing
  const leave = () => {
    setWriting(null)
    host.frame.set({ writing: false })
  }
  const keep = (text: string) => {
    leave()
    const there = host.session.store.get().view.comments.find((entry) => sameComment(entry, comment))
    if (text && there?.kind === comment.kind && there.text === comment.text) void host.session.act({ on: 'comment', do: open === 'answer' ? 'answer' : 'write', page, index, text })
  }
  const jump = () => {
    host.frame.set({ comment: { page, index }, tool: 'select' })
    host.go({ page, box: comment.box })
  }
  return (
    <li ref={box} className={`thread ${chosen ? 'chosen' : ''} ${comment.state === 'Completed' ? 'finished' : ''}`}>
      <button type="button" className="jump" onClick={jump}>
        <i style={{ background: comment.color ?? 'var(--border)' }} aria-hidden />
        <b>{comment.author || say(['Unknown', 'Unbekannt'])}</b>
        <small>
          {say(kindOf(comment))} · {dateOf(comment.changed, say(['en', 'de']))}
        </small>
      </button>
      {open === 'text' ? <Writing start={comment.text ?? ''} words={['Write a comment', 'Kommentar schreiben']} onKeep={keep} onLeave={leave} /> : comment.text ? <p>{comment.text}</p> : null}
      {answers.map((answer) => (
        <div key={answer.index} className="answer">
          <CornerDownRight size={14} aria-hidden />
          <p>
            <b>{answer.author}</b> {answer.text}
          </p>
        </div>
      ))}
      {open === 'answer' ? <Writing start="" words={['Write an answer', 'Antwort schreiben']} onKeep={keep} onLeave={leave} /> : null}
      {may && !open ? (
        <footer>
          <button type="button" onClick={() => setWriting('answer')}>
            {say(['Answer', 'Antworten'])}
          </button>
          {comment.state === 'Completed' ? <CheckCheck size={16} aria-label={say(['Done', 'Erledigt'])} /> : null}
          <More comment={comment} onWrite={() => setWriting('text')} />
        </footer>
      ) : null}
    </li>
  )
}

export function Comments() {
  const say = useWords()
  const comments = useSession((state) => state.view.comments)
  const [words, setWords] = useState('')
  const [open, setOpen] = useState(false)
  const [shown, setShown] = useState(LISTED)
  const [order, setOrder] = useState<Order>('page')
  const threads = useMemo(() => {
    const answers = comments.filter((comment) => comment.answers && !comment.state)
    const wanted = words.trim().toLowerCase()
    return comments
      .filter((comment) => !comment.answers && !LEFT_OUT.has(comment.kind) && !(open && comment.state === 'Completed'))
      .map((comment) => ({ comment, answers: answers.filter((answer) => sameComment(comment, answer.answers)) }))
      .filter(({ comment, answers: all }) => [comment, ...all].some(({ author, text }) => `${author} ${text}`.toLowerCase().includes(wanted)))
      .sort((a, b) => inOrder(order)(a.comment, b.comment))
  }, [comments, words, open, order])
  const locale = say(['en', 'de'])
  const headingOf = (comment: Comment): string => {
    const { page, author, changed } = comment
    if (order === 'page') return say([`Page ${page + 1}`, `Seite ${page + 1}`])
    if (order === 'kind') return say(kindOf(comment))
    if (order === 'author') return author ?? say(['No name', 'Ohne Namen'])
    const at = timeOf(changed)
    return at === null ? say(['No date', 'Ohne Datum']) : new Intl.DateTimeFormat(locale, { dateStyle: 'long' }).format(at)
  }
  const told = () => threads.map((thread) => ({ ...thread, heading: headingOf(thread.comment) }))
  const headings = threads.slice(0, shown).map(({ comment }) => headingOf(comment))
  if (threads.length === 0 && !words && !open) return <p className="empty">{say(['No comments yet. Choose a text and press “Highlight”, or press S and click on the page.', 'Noch keine Kommentare. Wähle einen Text und drücke „Hervorheben“, oder drücke S und klicke auf die Seite.'])}</p>
  return (
    <>
      <div className="filters">
        <input type="search" aria-label={say(['Search comments', 'Kommentare durchsuchen'])} placeholder={say(['Search comments', 'Kommentare durchsuchen'])} value={words} onChange={(event) => setWords(event.currentTarget.value)} onKeyDown={(event) => event.stopPropagation()} />
        <select aria-label={say(['Order of the comments', 'Reihenfolge der Kommentare'])} value={order} onChange={(event) => setOrder(event.currentTarget.value as Order)}>
          {ORDERS.map((entry) => (
            <option key={entry.order} value={entry.order}>
              {say(entry.words)}
            </option>
          ))}
        </select>
        <div className="kept-row">
          <label className="check">
            <input type="checkbox" checked={open} onChange={(event) => setOpen(event.currentTarget.checked)} />
            {say(['Hide what is done', 'Erledigtes ausblenden'])}
          </label>
          <Summary told={told} off={threads.length === 0} />
        </div>
      </div>
      <ol className="threads">
        {threads.slice(0, shown).map(({ comment, answers }, at) => (
          <Entry key={`${comment.page}.${comment.index}`} heading={headings[at] === headings[at - 1] ? null : (headings[at] ?? null)}>
            <Thread comment={comment} answers={answers} />
          </Entry>
        ))}
      </ol>
      {threads.length > shown ? (
        <button type="button" onClick={() => setShown(shown + LISTED)}>
          {say([`Show more, ${threads.length - shown} left`, `Mehr zeigen, noch ${threads.length - shown}`])}
        </button>
      ) : null}
    </>
  )
}

function Summary({ told, off }: { told: () => Told[]; off: boolean }) {
  const { session, saving, file } = useHost()
  const say = useWords()
  const [busy, setBusy] = useState(false)
  const save = async () => {
    setBusy(true)
    const page = summaryOf(await withWords(session, told()), { name: file.name, at: new Date() }, say)
    const name = `${stemOf(file.name)} ${say(['comments', 'Kommentare'])}.html`
    await saving.export([{ name, bytes: new TextEncoder().encode(page) }], session.refuse)
    setBusy(false)
  }
  return <IconButton icon={FileDown} words={['Save these comments as a list', 'Diese Kommentare als Liste sichern']} off={off || busy} onPress={() => void save()} />
}

function Entry({ heading, children }: { heading: string | null; children: ReactNode }) {
  return (
    <>
      {heading ? <li className="heading">{heading}</li> : null}
      {children}
    </>
  )
}
