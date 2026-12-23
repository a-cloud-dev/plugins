import { FilePicker, Page, Surface, Toast, useCall, useEffect, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Editor as Props } from '../generated.ts'
import { Nav } from '../shared/Nav.tsx'

type Message = { type: string; data: unknown }
type Kept = { uploads: string[]; names: string[] }

const keptOf = (data: unknown): Kept => ({ uploads: [], names: [], ...(data as Partial<Kept> | null) })

function useSaving(file: string, start: string, tell: (outcome: string) => void) {
  const call = useCall()
  const version = useRef(start)
  return async (uploads: string[]) => {
    const { data, errors } = await call('post', post(`/edit/${file}/save`), { version: version.current }, { files: uploads })
    const saved = data as { version: string | null; conflict: boolean } | undefined
    if (Object.keys(errors).length > 0 || !saved) return tell('failed')
    if (saved.version) version.current = saved.version
    tell(saved.conflict ? 'conflict' : 'saved')
  }
}

export function Editor({ file = '', name = '', version = '', size = 0, writable = false, person = '' }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [keeping, setKeeping] = useState<Kept | null>(null)
  const [turn, setTurn] = useState(0)
  const [told, setTold] = useState<string | null>(null)
  const save = useSaving(file, version, (outcome) => surface.send('saved', outcome))
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
  const copy = async (kept: Kept, folder: string | null) => {
    const { data } = await call('post', post(`/edit/${file}/copy`), { folder }, { files: kept.uploads })
    if (typeof data !== 'string') return setKeeping(kept)
    setTold(t('copy.kept'))
    void visit('get', get(`/edit/${data}`))
  }
  const send = async (kept: Kept, folder: string | null) => {
    const { data } = await call('post', post(`/edit/${file}/export`), { folder, names: kept.names }, { files: kept.uploads })
    if (!Array.isArray(data)) return setKeeping(kept)
    setTold(data.length === 1 ? t('export.kept').replace('{name}', String(data[0])) : t('export.several').replace('{count}', String(data.length)))
  }
  const keep = (kept: Kept, folder: string | null) => void (kept.names.length > 0 ? send(kept, folder) : copy(kept, folder))
  const hear = ({ type, data }: Message) => {
    if (type === 'home') void visit('get', get('/'))
    if (type === 'again') void visit('get', get(`/edit/${file}`)).then(() => setTurn((held) => held + 1))
    if (type === 'save') void save(keptOf(data).uploads)
    if (type === 'copy' || type === 'export') keep(keptOf(data), null)
  }
  return (
    <Page title={name} width="full">
      <Nav active={false} />
      <Surface key={`${file}.${turn}`} name="pdf" label={`${name}, ${t('editor')}`} surface={surface} data={{ file, name, size, writable, person }} files={{ content: 'content' }} onMessage={hear} />
      <FilePicker
        label={t('folder')}
        kind="folder"
        write
        open={keeping !== null}
        onClose={() => setKeeping(null)}
        onChoose={({ id }) => {
          setKeeping(null)
          if (keeping) keep(keeping, String(id))
        }}
      />
      {told ? <Toast key={told} message={told} /> : null}
    </Page>
  )
}
