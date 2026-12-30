import { Dialog, Stack, TextField, useState, useT } from '@a-cloud/ui'
import type { Deeds } from '../shared/deeds.tsx'
import type { Card } from '../shared/types.ts'

export function OwnDetails({ card, deeds, onClose }: { card: Card; deeds: Deeds; onClose: () => void }) {
  const t = useT()
  const mine = card.holders[card.mine ?? 0]
  const [phone, setPhone] = useState(mine?.phone ?? '')
  const [place, setPlace] = useState(mine?.place ?? '')
  const save = async () => {
    onClose()
    await deeds.own({ phone, place }, t('own.done'))
  }
  return (
    <Dialog title={t('own')} open onClose={onClose} confirm={{ label: t('save'), disabled: deeds.busy }} onConfirm={() => void save()}>
      <Stack gap={3}>
        <TextField label={t('phone')} value={phone} maxLength={50} autoFocus onChange={setPhone} />
        <TextField label={t('place')} value={place} maxLength={120} onChange={setPlace} />
      </Stack>
    </Dialog>
  )
}
