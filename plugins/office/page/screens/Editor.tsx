import { Dialog, FileActions, Page, Stack, Surface, Text, Toast, useCall, useEffect, useRef, useState, useSurface, useT, useVisit, FilePicker } from '@a-cloud/ui'
import { get, post, type Editor as Props } from '../generated.ts'

type Message = { type: string; data: unknown }

type Kept = { upload: string; extension: string; name: string | null; open: boolean }

const textOf = (data: unknown, key: string): string => String((data as Record<string, unknown> | null)?.[key] ?? '')

function useSaving(file: string, start: string, tell: (outcome: string) => void) {
  const call = useCall()
  const version = useRef(start)
  return async (upload: string) => {
    const { data, errors } = await call('post', post(`/edit/${file}/save`), { version: version.current }, { files: [upload] })
    const saved = data as { version: string | null; conflict: boolean } | undefined
    if (Object.keys(errors).length > 0 || !saved) return tell('failed')
    if (saved.version) version.current = saved.version
    tell(saved.conflict ? 'conflict' : 'saved')
  }
}

export function Editor({ file = '', name = '', kind = 'document', version = '', size = 0, writable = false, person = '', options = '' }: Partial<Props>) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const surface = useSurface()
  const [keeping, setKeeping] = useState<Kept | null>(null)
  const [kept, setKept] = useState<string | null>(null)
  const [asked, setAsked] = useState(false)
  const save = useSaving(file, version, (outcome) => surface.send('saved', outcome))
  useEffect(() => void call('post', post(`/edit/${file}/seen`)), [file])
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
    if (type === 'file') setAsked(true)
    if (type === 'home') void visit('get', get('/'))
    if (type === 'options') void call('post', post('/options'), { kind, content: String(data) })
    if (type === 'save') void save(textOf(data, 'upload'))
    if (type === 'copy' || type === 'export') void keep({ upload: textOf(data, 'upload'), extension: textOf(data, 'extension'), name: textOf(data, 'name') || null, open: type === 'copy' }, null)
  }
  return (
    <Page title={name} fill>
      <Surface key={file} name="editor" height="fill" autoFocus label={`${name}, ${t('editor')}`} surface={surface} data={{ file, name, kind, size, writable, person, options }} files={{ content: 'content' }} onMessage={hear} />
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
      <Dialog
        title={name}
        open={asked}
        onClose={() => {
          setAsked(false)
          void visit('get', get(`/edit/${file}`)).then(() => surface.focus())
        }}
      >
        <Stack gap={3}>
          <Text>{t('file.actions')}</Text>
          <FileActions node={file} actions={['share', 'rename', 'versions', 'download']} />
        </Stack>
      </Dialog>
      {kept ? <Toast key={kept} message={kept} /> : null}
    </Page>
  )
}
