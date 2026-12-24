import { FilePicker, Page, Surface, Toast, useCall, useEffect, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { get, post, type Editor as Props } from '../generated.ts'
import { Bar, NO_COMMANDS, UNTOLD, type Commands, type Told } from '../shared/Bar.tsx'
import { kindOf } from '../shared/kinds.ts'
import { useKept } from '../shared/news.ts'

type Message = { type: string; data: unknown }

type Kept = { upload: string; extension: string; name: string | null; open: boolean }

const textOf = (data: unknown, key: string): string => String((data as Record<string, unknown> | null)?.[key] ?? '')

export function Editor({ file = '', name = '', kind = 'document', version = '', size = 0, writable = false, person = '', options = '' }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [keeping, setKeeping] = useState<Kept | null>(null)
  const [kept, setKept] = useState<string | null>(null)
  const [told, setTold] = useState<Told>(UNTOLD)
  const [commands, setCommands] = useState<Commands>(NO_COMMANDS)
  const [turn, setTurn] = useState(0)
  const { title, save, leave, come } = useKept(file, name, version, { onSaved: (outcome) => surface.send('saved', outcome), onChanged: () => surface.send('changed') })
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
  const home = () => void visit('get', get('/'))
  const reload = async () => {
    await visit('get', get(`/edit/${file}`))
    setTold(UNTOLD)
    setTurn((held) => held + 1)
    setKept(t('changed.elsewhere'))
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
    if (type === 'save') void save(textOf(data, 'upload'))
    if (type === 'copy' || type === 'export') void keep({ upload: textOf(data, 'upload'), extension: textOf(data, 'extension'), name: textOf(data, 'name') || null, open: type === 'copy' }, null)
  }
  return (
    <Page title={title} fill>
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
      <Surface key={`${file}:${turn}`} name="editor" height="fill" autoFocus label={`${title}, ${t('editor')}`} surface={surface} data={{ file, name: title, kind, size, writable, person, options }} files={{ content: 'content' }} onMessage={hear} />
      <FilePicker
        label={t('folder')}
        kind="folder"
        write
        open={keeping !== null}
        onClose={() => setKeeping(null)}
        onChoose={({ id }) => {
          setKeeping(null)
          if (keeping) void keep(keeping, String(id))
        }}
      />
      {kept ? <Toast key={kept} message={kept} /> : null}
    </Page>
  )
}
