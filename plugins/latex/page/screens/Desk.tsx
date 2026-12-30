import { Page, Surface, Tabs, Toast, useCall, useEffect, useNarrow, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove, type Desk as Props } from '../generated.ts'
import { Apart } from './Apart.tsx'
import { Bar, UNTOLD, type Told } from './Bar.tsx'
import { useDrive } from './Drive.tsx'
import { useBring } from './bring.ts'
import { Code } from './Code.tsx'
import { useCode } from './coding.ts'
import { Linked } from './Linked.tsx'
import { whole } from './whole.ts'
import { hasWritten, hereIn, isTooLong, newsIn, NOWHERE, toldIn, wishIn, type Wish } from './heard.ts'
import { Settings } from './Settings.tsx'
import { Sharing } from './Sharing.tsx'
import { useTalk } from './talk.ts'
import { Tools } from './Tools.tsx'
import { Zotero } from './Zotero.tsx'

type News = ReturnType<typeof newsIn>
type Message = { type: string; data: unknown }

const PANES = ['files', 'text', 'page', 'remarks'] as const
const FEW = { only: ['entries', 'main', 'title', 'program'] }

function useEntries(id: string, surface: ReturnType<typeof useSurface>, tell: (wrong: string) => void) {
  const t = useT()
  const visit = useVisit()
  const bring = useBring(id, surface)
  const send = ({ kind, id: entry, path, folder, text, uploads }: Wish): Promise<Record<string, string>> => {
    const at = `/projects/${id}/entries` as const
    if (kind === 'add') return visit('post', post(at), { path, folder, text }, FEW)
    if (kind === 'files') return bring('files', { folder: path }, uploads)
    if (kind === 'rename') return visit('put', put(`${at}/${entry}`), { path }, FEW)
    if (kind === 'remove') return visit('delete', remove(`${at}/${entry}`), {}, FEW)
    return Promise.resolve({})
  }
  return async (wish: Wish) => {
    const wrong = Object.values(await send(wish))[0]
    if (wrong !== undefined) tell(wrong.startsWith('failed') ? t('refused') : wrong)
    return wrong === undefined
  }
}

export function Desk({ id: given = 0, title = '', main = '', program = 'pdftex', language = '', role = 'view', me = '', entries = [], remarks = [], sharing, left_out: left = 0, is_rich: isRich = false, file, remark, kept_pdf: kept, past = [], only_pages: isPages = false, is_template: isTemplate = false, has_doi: hasDoi = false, has_code: hasCode = false, has_zotero: hasZotero = false, unpack, fetches = false, shares = false }: Partial<Props>) {
  const id = String(given)
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [told, setTold] = useState<Told>(UNTOLD)
  const [open, setOpen] = useState<'share' | 'settings' | 'pages' | 'code' | 'zotero' | null>(shares ? 'share' : null)
  const [turn, setTurn] = useState(0)
  const [linked, setLinked] = useState('')
  const askAgain = () => void visit('get', get(`/projects/${id}`), {}, { only: ['entries'], background: true })
  const [here, setHere] = useState(NOWHERE)
  const [news, setNews] = useState<(News & { turn: number }) | null>(left > 0 ? { words: t(left === 1 ? 'left.one' : 'left.many').replace('{count}', String(left)), undo: false, turn: 0 } : null)
  const show = (next: News) => setNews((before) => ({ ...next, turn: (before?.turn ?? 0) + 1 }))
  const say = (words: string) => show({ words, undo: false })
  const change = useEntries(id, surface, say)
  const isNarrow = useNarrow()
  const [pane, setPane] = useState('text')
  const mayWrite = role === 'edit' || role === 'owner'
  useEffect(() => void (open === 'share' && visit('get', get(`/projects/${id}`), {}, { only: ['sharing'], background: true })), [open])
  const save = async (wrote: boolean) => {
    const { errors, data } = await call('post', post(`/projects/${id}/save`), { wrote })
    surface.send('saved', Object.keys(errors).length > 0 ? 'failed' : isTooLong(data) ? 'long' : 'done')
  }
  const set = async (wanted: { title?: string; main?: string; program?: string }) => {
    const wrong = Object.values(await visit('put', put(`/projects/${id}`), wanted, FEW))[0]
    if (wrong !== undefined) say(wrong)
  }
  const offer = async (on: boolean) => {
    const wrong = Object.values(await visit('put', put(`/projects/${id}/template`), { on }, { only: ['is_template'] }))[0]
    if (wrong !== undefined) say(wrong)
  }
  const read = async (entry: string) => {
    const { errors, text } = await whole(call, () => `/projects/${id}/entries/${entry}`)
    if (Object.keys(errors).length === 0) surface.send('text', { id: entry, body: text })
  }
  const talk = useTalk(id, say, surface)
  const drive = useDrive({ id, kept: kept ?? null, surface, tell: say })
  const code = useCode(id, surface)
  const bring = useBring(id, surface)
  const waits = useRef(fetches && hasCode)
  const fetchRest = () => {
    if (!waits.current) return
    waits.current = false
    setOpen('code')
    void code.fetch()
  }
  const goal = remark != null ? `remark:${remark}` : file != null ? `file:${file}` : ''
  const hear = ({ type, data }: Message) => {
    if (type === 'bar') setTold(toldIn(data))
    if (type === 'bar') fetchRest()
    if (type === 'save') void save(hasWritten(data))
    if (type === 'entry') void change(wishIn(data)).then((isDone) => surface.send('changed', isDone))
    if (type === 'remark') void talk.remark(data)
    if (type === 'picture') void talk.picture(data)
    if (type === 'unpack') void talk.unpack(data)
    if (type === 'unpacked') void talk.unpacked(data)
    if (type === 'source') void talk.source(data)
    if (type === 'sources') void talk.sources(data)
    if (type === 'readers') void talk.readers(data)
    if (type === 'linked') {
      setLinked(typeof data === 'string' ? data : '')
      askAgain()
    }
    if (type === 'pick') drive.pick(String(data))
    if (type === 'pdf') void drive.store(String(data))
    if (type === 'past') void talk.past(data)
    if (type === 'main') void set({ main: String(data) })
    if (type === 'program') void set({ program: String(data) })
    if (type === 'text') void read(String(data))
    if (type === 'again') void visit('get', get(`/projects/${id}`), isPages ? { pages: 'true' } : {}).then(() => setTurn((before) => before + 1))
    if (type === 'pane') setPane(String(data))
    if (type === 'home') void visit('get', get('/'))
    if (type === 'here') setHere(hereIn(data))
    if (type === 'rich') void call('put', put('/rich'), { on: data === true })
    if (type === 'keep') drive.keep()
    if (type === 'apart') setOpen('pages')
    if (type === 'still') code.heardStill()
    if (type === 'left') say(t('left.late'))
    if (type === 'news') show(newsIn(data))
  }
  const wish = async () => {
    const wrong = Object.values((await call('post', post(`/projects/${id}/wish`))).errors)[0]
    say(wrong === undefined ? t('wish.sent') : wrong.startsWith('failed') ? t('refused') : wrong)
  }
  const run = (action: string) => {
    if (action === 'share' || action === 'settings' || action === 'code' || action === 'zotero') setOpen(action)
    else if (action === 'wish') void wish()
    else if (action === 'write') void visit('get', get(`/projects/${id}`))
    else surface.send('run', action)
  }
  const close = () => (setOpen(null), surface.focus())
  const files = Object.fromEntries(entries.flatMap(({ blob }) => (blob ? [[blob, blob]] : [])).concat(past.map((blob) => [blob, blob])))
  return (
    <Page title={title} fill nav="none" unsaved={told.losing || (told.suggesting && told.state === 'saving')}>
      <Bar title={title} told={told} open={remarks.filter(({ parent, state }) => parent == null && state === 'open').length} mayWrite={mayWrite} mayShare={role === 'owner'} onAction={run} onRename={(next) => void set({ title: next })} onSearch={(words) => surface.send('find', words)} onBack={() => void visit('get', get('/'))} isPages={isPages} hasCode={hasCode} hasZotero={hasZotero} />
      {told.rich && !isPages && (!isNarrow || pane === 'text') ? <Tools label={t('tool.all')} here={here} mayWrite={mayWrite || told.suggesting} onCommand={({ id: command, value }) => (value === 'symbols' ? surface.send('run', 'symbols') : (surface.send('do', { id: command, value: value ?? '' }), surface.focus()))} /> : null}
      {isNarrow && !isPages ? <Tabs label={title} active={pane} items={PANES.map((name) => ({ id: name, label: t(`pane.${name}`) }))} onChange={(name) => surface.send('pane', name)} /> : null}
      <Surface key={`${id}.${turn}.${String(isPages)}`} name="desk" height="fill" autoFocus label={`${title}, ${t('editor')}`} surface={surface} data={{ id, goal, unpack: unpack == null ? '' : String(unpack), isRich, isPages, hasDoi, title, main, program, language, role, me, entries: entries.map((entry) => ({ ...entry, id: String(entry.id) })), remarks: remarks.map((one) => ({ ...one, id: String(one.id), entry: String(one.entry), parent: one.parent == null ? null : String(one.parent) })) }} files={files} onMessage={hear} />
      {drive.view}
      <Linked project={id} entry={entries.find((entry) => String(entry.id) === linked)} mayWrite={mayWrite} onClose={() => (setLinked(''), surface.focus())} tell={say} />
      <Sharing project={id} sharing={sharing} isOpen={open === 'share'} onClose={close} />
      {open === 'settings' ? <Settings main={main} program={program} texts={entries.flatMap(({ kind, path }) => (kind === 'text' ? [path] : []))} told={told} mayWrite={mayWrite} {...(role === 'owner' ? { isTemplate, onOffer: (on: boolean) => void offer(on) } : {})} onClose={close} onSet={(wanted) => void set(wanted)} onRun={(way) => surface.send('run', way)} onLetters={(size) => surface.send('do', { id: 'letters', value: size })} /> : null}
      {open === 'code' ? <Code code={code} isOwner={role === 'owner'} onClose={close} /> : null}
      {open === 'zotero' ? <Zotero id={id} bring={bring} onClose={close} /> : null}
      {open === 'pages' ? <Apart id={id} onClose={close} /> : null}
      {news ? <Toast key={news.turn} message={news.words} {...(news.undo ? { action: t('undo'), onAction: () => (surface.send('undo'), setNews(null)) } : {})} /> : null}
    </Page>
  )
}
