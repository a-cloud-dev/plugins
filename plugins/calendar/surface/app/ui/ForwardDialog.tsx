import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { PersonPicker, type PickedPerson } from '@/ui/PersonPicker'
import { passOn } from '../data/people'
import { useAccountPeople } from '../data/useTargetPeople'
import type { Occurrence } from '../engine/occurrence'
import { useEnv } from '../state/env'
import { onSaveKeys } from './keys'

export function ForwardDialog({ occurrence, onClose }: { occurrence: Occurrence; onClose: () => void }) {
  const { t, myAddresses } = useEnv()
  const [chosen, setChosen] = useState<PickedPerson[]>([])
  const [isSending, setSending] = useState(false)
  const invited = Object.values(occurrence.fields.participants).map((participant) => participant.email)
  const send = async () => {
    if (chosen.length === 0 || isSending) return
    setSending(true)
    try {
      await passOn(occurrence.source, chosen.map((person) => person.id))
      notify(t('cal.forward.done', { names: chosen.map((person) => person.name).join(', ') }))
      onClose()
    } catch {
      notifyError(t('cal.toast.failed'))
      setSending(false)
    }
  }
  const actions = (
    <>
      <Button onClick={onClose}>{t('cal.cancel')}</Button>
      <Button variant="filled" disabled={chosen.length === 0 || isSending} onClick={() => void send()}>{t('cal.forward.send')}</Button>
    </>
  )
  return (
    <Dialog open onOpenChange={(open) => (open ? undefined : onClose())} title={t('cal.forward')} description={t(occurrence.source.recurrenceRules.length > 0 ? 'cal.forward.series' : 'cal.forward.hint')} width={440} actions={actions} onKeyDown={onSaveKeys(() => void send())}>
      <PersonPicker chosen={chosen} onChange={setChosen} useMatches={useAccountPeople} exclude={[...myAddresses, ...invited]} label={t('cal.guests.add')} placeholder={t('cal.guests.add')} removeLabel={(name) => t('cal.guests.remove', { name })} />
    </Dialog>
  )
}
