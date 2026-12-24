import { DateField, Dialog, Form, Select, Text, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { dayOf, usePlural, useText } from './model.ts'
import type { Save } from './release-dialog.tsx'
import type { Release } from './types.ts'

type PublishProps = { release: Release; others: { id: number; name: string }[]; error: string; onSave: Save; onClose: () => void }

export function PublishDialog({ release, others, error, onSave, onClose }: PublishProps) {
  const t = useText()
  const plural = usePlural()
  const [target, setTarget] = useState('')
  const [day, setDay] = useState(() => dayOf(Date.now() / 1000))
  const open = release.total - release.done
  const submit = async () => {
    const change = { action: 'releaseVersion', id: release.id, released: true, releaseDate: day, moveTo: target === '' ? null : Number(target) }
    if (await onSave(change)) onClose()
  }
  return (
    <Dialog title={t('prj.publish.title', { name: release.name })} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        {open === 0 ? null : <Text>{plural('prj.publish.open', open)}</Text>}
        {open === 0 || others.length === 0 ? null : <Select label={t('prj.publish.move')} value={target} options={[{ value: '', label: t('prj.publish.keep') }, ...others.map(({ id, name }) => ({ value: String(id), label: t('prj.publish.moveTo', { name }) }))]} onChange={setTarget} />}
        <DateField label={t('prj.publish.date')} value={day} onChange={setDay} />
        <Buttons label={t('prj.version.release')} disabled={day === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
