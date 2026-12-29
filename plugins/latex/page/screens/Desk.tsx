import { Page, Surface, Toast, useCall, useEffect, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, put, remove, type Desk as Props } from '../generated.ts'
import { Bar, UNTOLD, type Told } from './Bar.tsx'
import { Settings } from './Settings.tsx'
import { Sharing } from './Sharing.tsx'

type Message = { type: string; data: unknown }
type Wish = { kind?: 'add' | 'files' | 'rename' | 'remove'; id?: string; path?: string; folder?: boolean; text?: string; uploads?: string[] }

const FEW = { only: ['entries', 'main', 'title', 'program'] }

function useEntries(id: string, tell: (wrong: string) => void) {
  const t = useT()
  const visit = useVisit()
  const send = ({ kind, id: entry = '', path = '', folder = false, text = '', uploads = [] }: Wish) => {
    const at = `/projects/${id}/entries` as const
    if (kind === 'add') return visit('post', post(at), { path, folder, text }, FEW)
    if (kind === 'files') return visit('post', post(`/projects/${id}/files`), { folder: path }, { ...FEW, files: uploads })
    if (kind === 'rename') return visit('put', put(`${at}/${entry}`), { path }, FEW)
    return visit('delete', remove(`${at}/${entry}`), {}, FEW)
  }
  return async (wish: Wish) => {
    const wrong = Object.values(await send(wish))[0]
    if (wrong !== undefined) tell(wrong.startsWith('failed') ? t('refused') : wrong)
    return wrong === undefined
  }
}

export function Desk({ id: given = 0, title = '', main = '', program = 'pdftex', language = '', role = 'view', me = '', entries = [], sharing, left_out: left = 0 }: Partial<Props>) {
  const id = String(given)
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [told, setTold] = useState<Told>(UNTOLD)
  const [open, setOpen] = useState<'share' | 'settings' | null>(null)
  const [turn, setTurn] = useState(0)
  const [news, setNews] = useState<string | null>(left > 0 ? t(left === 1 ? 'left.one' : 'left.many').replace('{count}', String(left)) : null)
  const change = useEntries(id, setNews)
  const mayWrite = role === 'edit' || role === 'owner'
  useEffect(() => void (open === 'share' && visit('get', get(`/projects/${id}`), {}, { only: ['sharing'], background: true })), [open])
  const save = async () => {
    const { errors } = await call('post', post(`/projects/${id}/save`))
    surface.send('saved', Object.keys(errors).length === 0)
  }
  const set = async (wanted: { title?: string; main?: string; program?: string }) => {
    const wrong = Object.values(await visit('put', put(`/projects/${id}`), wanted, FEW))[0]
    if (wrong !== undefined) setNews(wrong)
  }
  const read = async (entry: string) => {
    const { data } = await call('get', get(`/projects/${id}/entries/${entry}`))
    if (typeof data === 'string') surface.send('text', { id: entry, body: data })
  }
  const hear = ({ type, data }: Message) => {
    if (type === 'bar') setTold({ ...UNTOLD, ...(data as Partial<Told>) })
    if (type === 'save') void save()
    if (type === 'entry') void change(data as Wish).then((isDone) => surface.send('changed', isDone))
    if (type === 'main') void set({ main: String(data) })
    if (type === 'program') void set({ program: String(data) })
    if (type === 'text') void read(String(data))
    if (type === 'again') void visit('get', get(`/projects/${id}`)).then(() => setTurn((before) => before + 1))
    if (type === 'home') void visit('get', get('/'))
    if (type === 'news') setNews(String(data))
  }
  const run = (action: string) => (action === 'share' || action === 'settings' ? setOpen(action) : surface.send('run', action))
  const close = () => (setOpen(null), surface.focus())
  const files = Object.fromEntries(entries.flatMap(({ blob }) => (blob ? [[blob, blob]] : [])))
  return (
    <Page title={title} fill nav="none" unsaved={told.losing}>
      <Bar title={title} told={told} mayWrite={mayWrite} mayShare={role === 'owner'} onAction={run} onRename={(next) => void set({ title: next })} onSearch={(words) => surface.send('find', words)} onBack={() => void visit('get', get('/'))} />
      <Surface key={`${id}.${turn}`} name="desk" height="fill" autoFocus label={`${title}, ${t('editor')}`} surface={surface} data={{ id, title, main, program, language, role, me, entries: entries.map((entry) => ({ ...entry, id: String(entry.id) })) }} files={files} onMessage={hear} />
      <Sharing project={id} sharing={sharing} isOpen={open === 'share'} onClose={close} />
      {open === 'settings' ? <Settings main={main} program={program} texts={entries.flatMap(({ kind, path }) => (kind === 'text' ? [path] : []))} onClose={close} onSave={(wanted) => (close(), void set(wanted))} /> : null}
      {news ? <Toast key={news} message={news} /> : null}
    </Page>
  )
}
