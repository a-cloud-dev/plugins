import { Button, Dialog, FileLink, FilePicker, Row, Text, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { post, type InFiles } from '../generated.ts'
import { useBring } from './bring.ts'

type Surface = ReturnType<typeof useSurface>
type Open = 'none' | 'file' | 'folder' | 'kept'
type Props = { id: string; kept: InFiles | null; surface: Surface; tell: (words: string) => void }

export function useDrive({ id, kept, surface, tell }: Props) {
  const t = useT()
  const visit = useVisit()
  const bring = useBring(id, surface)
  const [open, setOpen] = useState<Open>('none')
  const [into, setInto] = useState('')
  const wrongIn = (errors: Record<string, string>) => {
    const wrong = Object.values(errors)[0]
    if (wrong !== undefined) tell(wrong.startsWith('failed') ? t('refused') : wrong)
    return wrong !== undefined
  }
  const pick = (folder: string) => (setInto(folder), setOpen('file'))
  const take = async (file: number) => {
    setOpen('none')
    wrongIn(await bring('from-files', { file: String(file), folder: into }, [], (data) => Array.isArray(data) || tell(t('linked.now'))))
  }
  const keep = () => (kept ? surface.send('run', 'keep') : (setInto(''), setOpen('folder')))
  const choose = (folder: number) => (setInto(String(folder)), setOpen('none'), surface.send('run', 'keep'))
  const store = async (upload: string) => {
    const errors = await visit('post', post(`/projects/${id}/pdf`), into ? { folder: into } : {}, { files: [upload], only: ['kept_pdf'] })
    setInto('')
    if (errors.folder === 'where') setOpen('folder')
    else if (!wrongIn(errors)) setOpen('kept')
  }
  const close = () => (setOpen('none'), surface.focus())
  const view = (
    <>
      <FilePicker label={t('drive.take')} kind="file" open={open === 'file'} onClose={close} onChoose={({ id: file }) => void take(file)} />
      <FilePicker label={t('drive.where')} kind="folder" write="needed" open={open === 'folder'} onClose={close} onChoose={({ id: folder, write }) => (write ? choose(folder) : (setOpen('none'), tell(t('drive.needs'))))} />
      <Dialog title={t('drive.kept')} open={open === 'kept'} onClose={close}>
        <Text>{t('drive.about').replace('{name}', kept?.name ?? '')}</Text>
        <Row>
          {kept ? <FileLink label={t('drive.open')} node={Number(kept.file)} name={kept.name} variant="filled" /> : null}
          <Button onPress={() => setOpen('folder')}>{t('drive.elsewhere')}</Button>
        </Row>
      </Dialog>
    </>
  )
  return { pick, keep, store, view }
}
