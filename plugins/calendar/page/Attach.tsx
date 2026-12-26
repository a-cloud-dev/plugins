import { Button, Dialog, FileField, FilePicker, Row, Text, useCall, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import type { Json } from './relay.ts'

type Upload = { id: string }
type Props = { open: boolean; onFiles: (files: Json) => void; onClose: () => void }

export function Attach({ open, onFiles, onClose }: Props) {
  const t = useT()
  const call = useCall()
  const [state, setState] = useState<'ready' | 'sending' | 'failed'>('ready')
  const [isPicking, setPicking] = useState(false)
  const round = useRef(0)
  useEffect(() => {
    round.current += 1
    if (!open) return
    setState('ready')
    setPicking(false)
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
    onFiles(data as Json)
    onClose()
  }
  const send = (uploads: readonly Upload[]) => (uploads.length === 0 ? undefined : add('/files', {}, uploads.map(({ id }) => id)))
  const choose = (id: string) => {
    setPicking(false)
    return add('/files/chosen', { id }, [])
  }
  return (
    <>
      <Dialog title={t('cal.attach')} open={open && !isPicking} onClose={onClose}>
        <Text>{t(state === 'sending' ? 'cal.attach.sending' : 'cal.attach.hint')}</Text>
        <FileField label={t('cal.attach.files')} multiple disabled={state === 'sending'} error={state === 'failed' ? t('cal.attach.failed') : undefined} onChange={(files) => void send(files)} />
        <Row>
          <Button disabled={state === 'sending'} onPress={() => setPicking(true)}>{t('cal.attach.choose')}</Button>
          <Button onPress={onClose}>{t('cal.close')}</Button>
        </Row>
      </Dialog>
      <FilePicker label={t('cal.attach.add')} kind="file" open={isPicking} onClose={() => setPicking(false)} onChoose={({ id }) => void choose(String(id))} />
    </>
  )
}
