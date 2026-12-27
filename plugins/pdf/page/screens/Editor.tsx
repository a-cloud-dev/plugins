import { FilePicker, Page, Surface, Toast, useCall, useEffect, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { Bar, type BarState } from './Bar.tsx'
import { get, post, type Editor as Props, type OwnStamp } from '../generated.ts'

type Message = { type: string; data: unknown }
type Kept = { uploads: string[]; names: string[] }

const keptOf = (data: unknown): Kept => ({ uploads: [], names: [], ...(data as Partial<Kept> | null) })

type Outcome = { outcome: string; version: string | null }

function useSaving(file: string, tell: (answer: Outcome) => void) {
  const call = useCall()
  return async (uploads: string[], version: string, kept: number | null) => {
    const { data, errors } = await call('post', post(`/edit/${file}/save`), { version, kept }, { files: uploads })
    const saved = data as Outcome | undefined
    tell(Object.keys(errors).length > 0 || !saved ? { outcome: 'failed', version: null } : saved)
  }
}

function useFresh(file: string, version: string, tell: (version: string) => void) {
  const visit = useVisit()
  const [asked, setAsked] = useState(0)
  useEffect(() => void (asked > 0 && tell(version)), [asked])
  return () => void visit('get', get(`/edit/${file}`)).then(() => setAsked((held) => held + 1))
}

const ADDED = 'added'
const KINDS = { pdf: ['application/pdf'], any: ['application/pdf', 'image/png', 'image/jpeg'] }

type Added = Exclude<Props['added'], null | undefined>

function useAdding(file: string, added: Added | null, surface: ReturnType<typeof useSurface>) {
  const visit = useVisit()
  const [accept, setAccept] = useState<string[] | null>(null)
  const [wanted, setWanted] = useState<string | null>(null)
  useEffect(() => {
    if (!wanted || added?.file !== wanted) return
    setWanted(null)
    surface.send('picked', { key: `${ADDED} ${added.file}`, name: added.name })
  }, [wanted, added])
  const none = () => (surface.send('picked', null), surface.focus())
  return {
    accept,
    ask: (kind: unknown) => setAccept(kind === 'pdf' ? KINDS.pdf : KINDS.any),
    leave: () => (setAccept(null), none()),
    choose: async (id: string) => {
      setAccept(null)
      const errors = await visit('get', get(`/edit/${file}/with/${id}`))
      if (Object.keys(errors).length > 0) return none()
      setWanted(id)
    },
  }
}

export function Editor({ file = '', name = '', version = '', size = 0, page = 0, writable = false, person = '', signature = null, stamps = [], habits = {}, added = null, tool = null }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [keeping, setKeeping] = useState<Kept | null>(null)
  const [bar, setBar] = useState<BarState | null>(null)
  const [turn, setTurn] = useState(0)
  const [asked, setAsked] = useState(0)
  const [told, setTold] = useState<string | null>(null)
  const save = useSaving(file, (answer) => surface.send('saved', answer))
  const renew = useFresh(file, version, (newest) => surface.send('fresh', newest))
  const adding = useAdding(file, added, surface)
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
  const again = (kept: Kept, folder: string | null) => {
    if (folder !== null) setTold(t('folder.refused'))
    setAsked((held) => held + 1)
    setKeeping(kept)
  }
  const copy = async (kept: Kept, folder: string | null) => {
    const { data } = await call('post', post('/bring'), { folder }, { files: kept.uploads })
    if (typeof data !== 'string') return again(kept, folder)
    setTold(t('copy.kept'))
    void visit('get', get(`/edit/${data}`))
  }
  const send = async (kept: Kept, folder: string | null) => {
    const { data } = await call('post', post(`/edit/${file}/export`), { folder, names: kept.names }, { files: kept.uploads })
    if (!Array.isArray(data)) return again(kept, folder)
    setTold(data.length === 1 ? t('export.kept').replace('{name}', String(data[0])) : t('export.several').replace('{count}', String(data.length)))
  }
  const keep = (kept: Kept, folder: string | null) => void (kept.names.length > 0 ? send(kept, folder) : copy(kept, folder))
  const keepStamp = (data: unknown) => {
    const { name = '', picture = null, width = 0, height = 0 } = data as { [K in keyof OwnStamp]?: OwnStamp[K] | null }
    return picture === null ? call('post', post('/stamps/forget'), { name }) : call('post', post('/stamps'), { name, picture, width, height })
  }
  const reopen = async () => {
    const errors = await visit('get', get(`/edit/${file}`))
    if (Object.keys(errors).length > 0) return
    setBar(null)
    setTurn((held) => held + 1)
  }
  const hear = ({ type, data }: Message) => {
    if (type === 'state') setBar(data as BarState)
    if (type === 'place') void call('post', post(`/edit/${file}/place`), { page: Number(data) })
    if (type === 'home') void visit('get', get('/'))
    if (type === 'again') void reopen()
    if (type === 'save') {
      const { version, kept } = data as { version: string; kept: number | null }
      void save(keptOf(data).uploads, version, kept)
    }
    if (type === 'fresh') renew()
    if (type === 'pick') adding.ask(data)
    if (type === 'signature') void call('post', post('/signature'), { drawing: typeof data === 'string' ? data : null })
    if (type === 'stamp') void keepStamp(data)
    if (type === 'habit') void call('post', post('/habits'), { kind: '', settings: '', ...(data as { kind?: string; settings?: string } | null) })
    if (type === 'copy' || type === 'export') keep(keptOf(data), null)
  }
  return (
    <Page title={name} fill nav="none" unsaved={bar?.losing ?? false}>
      <Bar file={file} name={name} told={bar} surface={surface} />
      <Surface key={`${file}.${turn}`} name="pdf" height="fill" autoFocus label={`${name}, ${t('editor')}`} surface={surface} data={{ file, name, version, size, page, writable, person, signature, stamps, habits, tool }} files={{ content: 'content', ...(added ? { [`${ADDED} ${added.file}`]: ADDED } : {}) }} onMessage={hear} />
      <FilePicker
        key={asked}
        label={t('folder')}
        kind="folder"
        write="needed"
        open={keeping !== null}
        onClose={() => (setKeeping(null), surface.focus())}
        onChoose={({ id }) => {
          setKeeping(null)
          setTold(null)
          if (keeping) keep(keeping, String(id))
        }}
      />
      <FilePicker label={t('add')} kind="file" accept={adding.accept ?? KINDS.any} open={adding.accept !== null} onClose={adding.leave} onChoose={({ id }) => void adding.choose(String(id))} />
      {told ? <Toast key={told} message={told} /> : null}
    </Page>
  )
}
