import { useEffect, useMemo, useState } from 'react'
import { mayWrite } from '../core/given.ts'
import { Past, type Change, type Changes, type Moment } from '../core/past.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { useAround } from './around.ts'
import { Key } from './Key.tsx'
import { zip } from './zipping.ts'

export type Looked = { path: string; title: string; before: string; after: string | null }
type Props = { looked: Looked | null; onLook: (looked: Looked | null) => void; onOpen: () => void; onClose: () => void }

const PAGE = 200
const STORED_MS = 3500
const WHAT: Record<Change['what'], Words> = { added: ['new', 'neu'], changed: ['changed', 'geändert'], removed: ['deleted', 'gelöscht'] }

function Changed({ moment, past, looked, onLook, onOpen, onBack }: { moment: Moment; past: Past; onBack: (path: string | null) => void } & Omit<Props, 'onClose'>) {
  const around = useAround()
  const { work } = around
  const say = useWords()
  const { role, turn, entries } = useStore(work.seen)
  const [isOwn, setOwn] = useState(false)
  const [found, setFound] = useState<Changes | null>(null)
  const [isPacking, setPacking] = useState(false)
  const [stored, setStored] = useState(0)
  useEffect(() => {
    const waiting = setTimeout(() => setStored(turn), STORED_MS)
    return () => clearTimeout(waiting)
  }, [turn])
  useEffect(() => setFound(null), [moment.id, isOwn])
  useEffect(() => {
    let isLatest = true
    void past.changes(moment.id, isOwn).then((next) => isLatest && setFound(next), () => undefined)
    return () => {
      isLatest = false
    }
  }, [past, moment.id, isOwn, stored])
  const pack = async () => {
    setPacking(true)
    await zip(around, moment)
    setPacking(false)
  }
  const look = async ({ path, what }: Change) => {
    const from = isOwn ? found?.before : moment.id
    const before = what === 'added' || !from ? '' : await past.text(from, path)
    const entry = work.at(path)
    const now = entry ? work.text(entry.id)?.toString() ?? '' : ''
    const after = what === 'removed' ? '' : isOwn ? await past.text(moment.id, path) : now
    onLook({ path, title: moment.label || `${moment.number}`, before, after })
    onOpen()
  }
  return (
    <div className="changed">
      <div className="options">
        <button type="button" className="ac-chip" aria-pressed={!isOwn} onClick={() => setOwn(false)}>{say(['Since then', 'Seitdem'])}</button>
        <button type="button" className="ac-chip" aria-pressed={isOwn} onClick={() => setOwn(true)}>{say(['In this version', 'In dieser Fassung'])}</button>
      </div>
      {entries.some(({ kind }) => kind === 'linked') ? <p className="quiet">{say(['Files linked from Files always show their state of today, in every version.', 'Aus Dateien verknüpfte Dateien zeigen immer ihren Stand von heute, in jeder Fassung.'])}</p> : null}
      {found?.changes.length === 0 ? <p className="quiet">{say(['Nothing changed.', 'Nichts wurde geändert.'])}</p> : null}
      <ul>
        {found?.changes.map((change) => (
          <li key={change.path} aria-current={looked?.path === change.path}>
            <button type="button" className="name" disabled={change.kind !== 'text'} onClick={() => void look(change)}>
              <span>{change.path}</span>
              <small>{say(WHAT[change.what])}</small>
            </button>
            {mayWrite({ role }) && !isOwn && change.what !== 'added' ? <Key icon="restore" words={[`Bring back ${change.path}`, `${change.path} zurückholen`]} onPress={() => onBack(change.path)} /> : null}
          </li>
        ))}
      </ul>
      <button type="button" className="ac-button" disabled={isPacking} onClick={() => void pack()}>{say(['Download as zip', 'Als Zip herunterladen'])}</button>
      {mayWrite({ role }) ? <button type="button" className="ac-button" disabled={isOwn} onClick={() => onBack(null)}>{say(['Bring back everything', 'Alles zurückholen'])}</button> : null}
    </div>
  )
}

function useMoments(past: Past, isNamed: boolean) {
  const [moments, setMoments] = useState<Moment[] | null>(null)
  const [hasMore, setMore] = useState(false)
  const load = async (before: number | null) => {
    const next = await past.list(before, isNamed).catch(() => [])
    setMore(next.length === PAGE)
    setMoments((held) => (before === null ? next : [...(held ?? []), ...next]))
  }
  useEffect(() => void load(null), [past, isNamed])
  return { moments, hasMore, load }
}

export function History({ looked, onLook, onOpen, onClose }: Props) {
  const { work, tell } = useAround()
  const say = useWords()
  const { role } = useStore(work.seen)
  const past = useMemo(() => new Past(work.asking), [work])
  const [isNamed, setNamed] = useState(false)
  const { moments, hasMore, load } = useMoments(past, isNamed)
  const [chosen, setChosen] = useState<string | null>(null)
  const [label, setLabel] = useState('')
  const locale = work.surface.theme.locale
  const name = async (version: string | null) => {
    if (label.trim() === '' || !(await past.label(version, label))) return
    setLabel('')
    await load(null)
  }
  const back = async (path: string | null) => {
    if (!chosen || !(await past.restore(chosen, path, () => work.room.still()))) return
    onLook(null)
    tell(path ? say([`${path} is back as it was.`, `${path} ist wieder wie damals.`]) : say(['Everything is back as it was. The state before is in the history.', 'Alles ist wieder wie damals. Der Stand davor liegt im Verlauf.']))
  }
  const choose = (id: string) => (onLook(null), setChosen(chosen === id ? null : id))
  const day = (at: string) => new Date(at).toLocaleDateString(locale, { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric' })
  return (
    <section className="past" aria-label={say(['History', 'Verlauf'])}>
      <header className="strip">
        <h2>{say(['History', 'Verlauf'])}</h2>
        <span className="room" />
        <button type="button" className="ac-chip" aria-pressed={isNamed} onClick={() => setNamed(!isNamed)}>{say(['Named', 'Benannt'])}</button>
        <Key icon="close" words={['Close', 'Schließen']} onPress={onClose} />
      </header>
      {mayWrite({ role }) ? (
        <form className="fields" onSubmit={(event) => (event.preventDefault(), void name(chosen))}>
          <input className="ac-field" value={label} maxLength={120} placeholder={chosen ? say(['Name this version', 'Diese Fassung benennen']) : say(['Name the state of now', 'Den jetzigen Stand benennen'])} aria-label={say(['Name of the version', 'Name der Fassung'])} onChange={({ target }) => setLabel(target.value)} />
          <button type="submit" className="ac-button" disabled={label.trim() === ''}>{say(['Keep under this name', 'Unter diesem Namen behalten'])}</button>
        </form>
      ) : null}
      <ul className="ac-scroll moments">
        {moments?.map((moment, at) => (
          <li key={moment.id}>
            {at > 0 && day(moments[at - 1]?.at ?? '') === day(moment.at) ? null : <h3>{day(moment.at)}</h3>}
            <button type="button" className="moment" aria-expanded={chosen === moment.id} onClick={() => choose(moment.id)}>
              <strong>{moment.label || new Date(moment.at).toLocaleTimeString(locale, { hour: 'numeric', minute: '2-digit' })}</strong>
              <small>{[moment.isLeft ? say(['Written while somebody changed the files', 'Geschrieben, während jemand die Dateien geändert hat']) : '', moment.label ? new Date(moment.at).toLocaleTimeString(locale, { hour: 'numeric', minute: '2-digit' }) : '', moment.people.join(', ')].filter(Boolean).join(' · ')}</small>
            </button>
            {chosen === moment.id ? <Changed moment={moment} past={past} looked={looked} onLook={onLook} onOpen={onOpen} onBack={(path) => void back(path)} /> : null}
          </li>
        ))}
        {moments?.length === 0 ? <li className="quiet">{isNamed ? say(['No version has a name yet.', 'Noch hat keine Fassung einen Namen.']) : say(['Versions stand here as soon as somebody writes.', 'Hier stehen Fassungen, sobald jemand schreibt.'])}</li> : null}
        {hasMore ? <li><button type="button" className="ac-button" onClick={() => void load(moments?.at(-1)?.number ?? null)}>{say(['Older versions', 'Ältere Fassungen'])}</button></li> : null}
      </ul>
    </section>
  )
}
