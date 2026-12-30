import { Button, Dialog, FileField, FilePicker, Row, Text, useCall, useEffect, useRef, useState, type Json } from '@a-cloud/ui'
import { useEnv } from '@/state/env'
import { useRows } from './suite/useRows.ts'

type Upload = { id: string }
type Props = { open: boolean; onFiles: (files: Json) => void; onClose: () => void }

export function Attach({ open, onFiles, onClose }: Props) {
  const call = useCall()
  const [state, setState] = useState<'ready' | 'sending' | 'failed'>('ready')
  const [picking, setPicking] = useState<'file' | 'folder' | null>(null)
  const { prefs, t } = useEnv()
  const folder = prefs.fileFolder ?? ''
  const named = useRows(open && folder ? [folder] : []).get(folder)?.name
  const round = useRef(0)
  useEffect(() => {
    round.current += 1
    if (!open) return
    setState('ready')
    setPicking(null)
  }, [open])
  const add = async (path: string, body: object, files: string[]) => {
    const own = round.current
    setState('sending')
    const { data, errors } = await call('post', path, body, { files })
    if (own !== round.current) return
    if (Object.keys(errors).length > 0 || !Array.isArray(data)) {
      setState('failed')
      return
    }
    onFiles(data)
    onClose()
  }
  const send = (uploads: readonly Upload[]) => (uploads.length === 0 ? undefined : add('/files', {}, uploads.map(({ id }) => id)))
  const choose = async (id: string) => {
    const isFolder = picking === 'folder'
    setPicking(null)
    if (!isFolder) return add('/files/chosen', { id }, [])
    try {
      await prefs.update({ fileFolder: id })
      setState('ready')
    } catch {
      setState('failed')
    }
  }
  return (
    <>
      <Dialog title={t('cal.attach')} open={open && picking === null} onClose={onClose}>
        <Text>{t(state === 'sending' ? 'cal.attach.sending' : 'cal.attach.hint')}</Text>
        <Row>
          <Button variant="filled" disabled={state === 'sending'} onPress={() => setPicking('file')}>{t('cal.attach.choose')}</Button>
        </Row>
        {folder ? (
          <>
            {named ? <Text tone="muted">{t('cal.attach.folder.into', { name: named })}</Text> : null}
            <FileField label={t('cal.attach.files')} multiple disabled={state === 'sending'} error={state === 'failed' ? t('cal.attach.failed') : undefined} onChange={(files) => void send(files)} />
          </>
        ) : null}
        <Row>
          <Button disabled={state === 'sending'} onPress={() => setPicking('folder')}>{t(folder ? 'cal.attach.folder.change' : 'cal.attach.folder.choose')}</Button>
          <Button onPress={onClose}>{t('cal.close')}</Button>
        </Row>
      </Dialog>
      <FilePicker label={t('cal.attach.add')} kind="file" open={picking === 'file'} onClose={() => setPicking(null)} onChoose={({ id }) => void choose(String(id))} />
      <FilePicker label={t('cal.attach.folder')} kind="folder" write="needed" open={picking === 'folder'} onClose={() => setPicking(null)} onChoose={({ id }) => void choose(String(id))} />
    </>
  )
}
