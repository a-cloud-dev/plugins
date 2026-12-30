import { useEffect, useRef, useState } from 'react'
import { mayRemark, mayWrite } from '../core/given.ts'
import { threadsOf, withinOf, type Remark, type Thread } from '../core/remarks.ts'
import { useStore } from '../core/store.ts'
import { DRAFT } from '../core/talk.ts'
import { useWords } from '../core/words.ts'
import { useAround } from './around.ts'
import { Composer } from './Composer.tsx'
import { Key } from './Key.tsx'
import { Said } from './Said.tsx'

type CardProps = { thread: Thread; isChosen: boolean; onOpen: () => void }

function Deciding({ remark }: { remark: Remark }) {
  const { work, tell } = useAround()
  const say = useWords()
  const { role, me } = useStore(work.seen)
  const [isBusy, setBusy] = useState(false)
  const run = async (what: () => Promise<unknown>) => {
    setBusy(true)
    await what()
    setBusy(false)
  }
  const accept = async () => {
    const how = await work.talk.accept(remark)
    if (how === 'long') tell(say(['This change is too long to be put in at once. Make it by hand.', 'Diese Änderung ist zu lang, um sie auf einmal zu übernehmen. Mach sie von Hand.']))
    if (how === 'gone') tell(say(['The text has changed since. Make the change by hand.', 'Der Text hat sich seitdem geändert. Mach die Änderung von Hand.']))
    if (how === 'done') tell(say(['Accepted', 'Angenommen']), () => void back())
  }
  const back = async () => {
    if ((await work.talk.undo(remark)) === 'gone') tell(say(['The text has changed since, so this cannot be undone.', 'Der Text hat sich seitdem geändert, das lässt sich nicht mehr rückgängig machen.']))
  }
  const refuse = async () => {
    if (await work.talk.close(remark, 'refused')) tell(say(['Refused', 'Abgelehnt']), () => void back())
  }
  if (mayWrite({ role })) {
    return (
      <div className="deciding">
        <button type="button" className="ac-button" disabled={isBusy || work.talk.current(remark) === null} onClick={() => void run(accept)}>{say(['Accept', 'Annehmen'])}</button>
        <button type="button" className="ac-button" disabled={isBusy} onClick={() => void run(refuse)}>{say(['Refuse', 'Ablehnen'])}</button>
      </div>
    )
  }
  if (remark.author !== me) return null
  return (
    <div className="deciding">
      <button type="button" className="ac-button" disabled={isBusy} onClick={() => void run(refuse)}>{say(['Take back', 'Zurückziehen'])}</button>
    </div>
  )
}

function Together({ remarks: every }: { remarks: Remark[] }) {
  const { work, tell } = useAround()
  const { active } = useStore(work.seen)
  const span = useStore(work.talk.span)
  const chosen = span ? withinOf(every.filter(({ entry }) => entry === active), (one) => work.talk.current(one), span) : []
  const isPart = chosen.length > 0
  const remarks = isPart ? chosen : every
  const say = useWords()
  const [isBusy, setBusy] = useState(false)
  const back = async (done: Remark[]) => {
    const left = await work.talk.back(done)
    if (left > 0) tell(say([`${left} could not be undone, their text has changed since.`, `${left} ließen sich nicht rückgängig machen, ihr Text hat sich seitdem geändert.`]))
  }
  const run = async (how: 'accepted' | 'refused') => {
    setBusy(true)
    const { done, left } = await work.talk.all(remarks, how)
    setBusy(false)
    const [en, de] = how === 'accepted' ? ['accepted', 'angenommen'] : ['refused', 'abgelehnt']
    const rest = left > 0 ? say([`. ${left} stay, look at them one by one.`, `. ${left} bleiben, sieh sie einzeln an.`]) : ''
    tell(`${say([`${done.length} ${en}`, `${done.length} ${de}`])}${rest}`, done.length > 0 ? () => void back(done) : undefined)
  }
  return (
    <div className="deciding together">
      <span>{isPart ? say([`${remarks.length} of ${every.length} in the selected text`, `${remarks.length} von ${every.length} im markierten Text`]) : say([`${remarks.length} suggestions`, `${remarks.length} Vorschläge`])}</span>
      <button type="button" className="ac-button" disabled={isBusy} onClick={() => void run('accepted')}>{isPart ? say([`Accept ${remarks.length}`, `${remarks.length} annehmen`]) : say(['Accept all', 'Alle annehmen'])}</button>
      <button type="button" className="ac-button" disabled={isBusy} onClick={() => void run('refused')}>{isPart ? say([`Refuse ${remarks.length}`, `${remarks.length} ablehnen`]) : say(['Refuse all', 'Alle ablehnen'])}</button>
    </div>
  )
}

function Card({ thread: { first, answers }, isChosen, onOpen }: CardProps) {
  const { work } = useAround()
  const say = useWords()
  const seen = useStore(work.seen)
  const card = useRef<HTMLLIElement>(null)
  useEffect(() => void (isChosen && card.current?.scrollIntoView({ block: 'nearest' })), [isChosen])
  const isOpen = first.state === 'open'
  const isGone = isOpen && work.talk.current(first) === null
  return (
    <li ref={card} className="card" aria-current={isChosen}>
      <button type="button" className="passage" onClick={() => (work.talk.look(first), onOpen())}>
        <small>{work.entry(first.entry)?.path}</small>
        {first.kind === 'change' ? <del>{first.quote}</del> : <q>{first.quote}</q>}
        {first.kind === 'change' && first.put !== '' ? <ins>{first.put}</ins> : null}
        {isGone ? <small>{say(['This text has changed since.', 'Dieser Text hat sich seitdem geändert.'])}</small> : null}
      </button>
      <Said remark={first} isFirst />
      {answers.map((one) => <Said key={one.id} remark={one} />)}
      {isOpen && first.kind === 'change' ? <Deciding remark={first} /> : null}
      {isOpen && isChosen && mayRemark(seen) ? <Composer key={answers.length} label={['Answer', 'Antworten']} onSend={(body) => work.talk.answer(first, body)} /> : null}
    </li>
  )
}

function Draft({ draft }: { draft: Remark }) {
  const { work } = useAround()
  const isChange = draft.kind === 'change'
  return (
    <li className="card" aria-current>
      <div className="passage">{isChange ? <del>{draft.quote}</del> : <q>{draft.quote}</q>}</div>
      <Composer label={isChange ? ['Suggest', 'Vorschlagen'] : ['Comment', 'Kommentieren']} {...(isChange ? { put: draft.put } : {})} isFirst onSend={(body, put) => work.talk.finish(body, put)} onDrop={work.talk.drop} />
    </li>
  )
}

export function Remarks({ onClose, onOpen }: { onClose: () => void; onOpen: () => void }) {
  const { work } = useAround()
  const say = useWords()
  const { remarks, entries, role } = useStore(work.seen)
  const { chosen, draft } = useStore(work.talk.state)
  const [isPast, setPast] = useState(false)
  const order = new Map(entries.map(({ id }, at) => [id, at]))
  const threads = threadsOf(remarks)
    .filter(({ first }) => (isPast ? first.state === 'resolved' : work.talk.isOpen(first)))
    .toSorted(({ first: one }, { first: other }) => (order.get(one.entry) ?? 0) - (order.get(other.entry) ?? 0) || one.from - other.from)
  const changes = threads.flatMap(({ first }) => (first.kind === 'change' ? [first] : []))
  const empty = isPast
    ? say(['Nothing is resolved yet.', 'Noch ist nichts erledigt.'])
    : mayRemark({ role })
      ? say(['Choose some text to comment on it or to suggest a change.', 'Wähle Text aus, um ihn zu kommentieren oder eine Änderung vorzuschlagen.'])
      : say(['There are no comments.', 'Es gibt keine Kommentare.'])
  return (
    <section className="remarks" aria-label={say(['Comments', 'Kommentare'])}>
      <header className="strip">
        <h2>{say(['Comments', 'Kommentare'])}</h2>
        <span className="room" />
        <button type="button" className="ac-chip" aria-pressed={isPast} onClick={() => setPast(!isPast)}>{say(['Resolved', 'Erledigt'])}</button>
        <Key icon="close" words={['Close', 'Schließen']} onPress={onClose} />
      </header>
      {!isPast && changes.length > 1 && mayWrite({ role }) ? <Together remarks={changes} /> : null}
      <ul className="ac-scroll">
        {draft ? <Draft key={`${draft.kind}${draft.from}`} draft={draft} /> : null}
        {threads.map((thread) => <Card key={thread.first.id} thread={thread} isChosen={chosen === thread.first.id && chosen !== DRAFT} onOpen={onOpen} />)}
        {threads.length === 0 && !draft ? <li className="quiet">{empty}</li> : null}
      </ul>
    </section>
  )
}
