import { Page, Surface, Toast, useCall, useEffect, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Editor as Props } from '../generated.ts'
import { Bar, NO_COMMANDS, UNTOLD, type Commands, type Told } from '../shared/Bar.tsx'
import { FolderPicker } from '../shared/FolderPicker.tsx'
import { kindOf } from '../shared/kinds.ts'
import { useKept } from '../shared/news.ts'

const READ_MS = 8000

type Message = { type: string; data: unknown }

type Kept = { upload: string; extension: string; name: string | null; open: boolean }

const textOf = (data: unknown, key: string): string => String((data as Record<string, unknown> | null)?.[key] ?? '')

export function Editor({ file = '', name = '', kind = 'document', version = '', size = 0, writable = false, person = '', options = '', words = '', at = '' }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [keeping, setKeeping] = useState<Kept | null>(null)
  const [kept, setKept] = useState<string | null>(null)
  const [told, setTold] = useState<Told>(UNTOLD)
  const [commands, setCommands] = useState<Commands>(NO_COMMANDS)
  const [turn, setTurn] = useState(0)
  const { title, save, now, keep: known, leave, come } = useKept(file, name, version, { onSaved: (saved) => surface.send('saved', saved), onChanged: (changed) => surface.send('changed', changed) })
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
  const [fresh, setFresh] = useState(0)
  useEffect(() => void (fresh > 0 && surface.send('fresh', version)), [fresh])
  const again = (place: unknown) => visit('get', get(`/edit/${file}?at=${encodeURIComponent(String(place ?? ''))}`))
  const renew = async (place: unknown) => {
    await again(place)
    setFresh((held) => held + 1)
  }
  const right = useRef({ writable, since: 0 })
  useEffect(() => {
    if (right.current.writable !== writable) {
      right.current = { writable, since: Date.now() }
      setKept(t(writable ? 'rights.write' : 'rights.read'))
    } else if (turn > 0 && Date.now() - right.current.since > READ_MS) setKept(t('changed.elsewhere'))
  }, [turn])
  const home = () => void visit('get', get('/'))
  const reload = async () => {
    await visit('get', get(`/edit/${file}`))
    setTold(UNTOLD)
    setTurn((held) => held + 1)
  }
  const keep = async (wanted: Kept, folder: string | null) => {
    const { upload, extension, name, open } = wanted
    const { data } = !open
      ? await call('post', post(`/edit/${file}/export`), { folder, extension, name }, { files: [upload] })
      : await call('post', post(`/edit/${file}/copy`), { folder, extension: extension || null, name }, { files: [upload] })
    if (typeof data !== 'string') return setKeeping(wanted)
    setKept(open ? t('copy.kept') : t('export.kept').replace('{name}', data))
    if (open) void visit('get', get(`/edit/${data}`))
  }
  const hear = ({ type, data }: Message) => {
    if (type === 'bar') setTold(data as Told)
    if (type === 'commands') setCommands(data as Commands)
    if (type === 'home') home()
    if (type === 'away') leave()
    if (type === 'back') come()
    if (type === 'reload') void reload()
    if (type === 'options') void call('post', post('/options'), { kind, content: String(data) })
    if (type === 'words') void call('post', post('/words'), data as { word: string; known: boolean })
    if (type === 'save') void save(textOf(data, 'upload'), textOf(data, 'version') || null)
    if (type === 'version') known(String(data))
    if (type === 'now') void now().then((held) => surface.send('now', held))
    if (type === 'renew') void again(data).then(() => surface.send('renewed'))
    if (type === 'fresh') void renew(data)
    if (type === 'copy' || type === 'export') void keep({ upload: textOf(data, 'upload'), extension: textOf(data, 'extension'), name: textOf(data, 'name') || null, open: type === 'copy' }, null)
  }
  return (
    <Page title={title} fill unsaved={told.unsaved}>
      <Bar
        file={file}
        name={title}
        kind={kindOf(kind) ?? 'document'}
        told={told}
        commands={commands}
        onAction={(id) => surface.send('run', id)}
        onFind={(text) => surface.send('find', text)}
        onBack={() => (told.state ? surface.send('home') : home())}
      />
      <Surface key={`${file}:${turn}`} name={kindOf(kind) ?? 'document'} height="fill" autoFocus label={`${title}, ${t('editor')}`} surface={surface} data={{ file, name: title, kind, version, size, writable, person, options, words, at }} files={{ content: 'content' }} onMessage={hear} />
      <FolderPicker
        open={keeping !== null}
        onClose={() => setKeeping(null)}
        onChoose={(folder) => {
          setKeeping(null)
          if (keeping) void keep(keeping, folder)
        }}
      />
      {kept ? <Toast key={kept} message={kept} /> : null}
    </Page>
  )
}
