import { useState } from 'react'
import { useUnsaved } from '@/host/useUnsaved'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { writeTo } from '../data/people'
import type { Occurrence } from '../engine/occurrence'
import { useEnv } from '../state/env'
import { onSaveKeys } from './keys'

const LONGEST = 200

export function WriteDialog({ occurrence, onClose }: { occurrence: Occurrence; onClose: () => void }) {
  const { t } = useEnv()
  const [text, setText] = useState('')
  const [isSending, setSending] = useState(false)
  useUnsaved(text.trim() !== '')
  const isReady = text.trim() !== '' && !isSending
  const send = async () => {
    if (!isReady) return
    setSending(true)
    try {
      const missed = await writeTo(occurrence, text.trim())
      if (missed.length === 0) notify(t('cal.write.done'))
      else notifyError(t('cal.write.missed', { names: missed.join(', ') }))
      onClose()
    } catch {
      notifyError(t('cal.toast.failed'))
      setSending(false)
    }
  }
  const actions = (
    <>
      <Button onClick={onClose}>{t('cal.cancel')}</Button>
      <Button variant="filled" disabled={!isReady} onClick={() => void send()}>{t('cal.write.send')}</Button>
    </>
  )
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('cal.guests.write')} description={t('cal.write.hint', { title: occurrence.title || t('cal.noTitle') })} width={440} actions={actions} onKeyDown={onSaveKeys(() => void send())}>
      <TextField autoFocus label={t('cal.write.text')} value={text} maxLength={LONGEST} helper={`${text.length} / ${LONGEST}`} onChange={(event) => setText(event.target.value)} onKeyDown={(event) => event.key === 'Enter' && !event.ctrlKey && !event.metaKey && void send()} />
    </Dialog>
  )
}
