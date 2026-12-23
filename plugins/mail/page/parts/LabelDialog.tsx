import { Button, Checkbox, ColourField, Dialog, Form, Row, TextField, useState, useT } from '@a-cloud/ui'
import { post, put } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import type { LabelRow } from '../shared/types.ts'

type Props = { label?: LabelRow; labels: LabelRow[]; here: string; teller: Teller; onClose: () => void; onMade?: (label: LabelRow) => void }
type Colour = Parameters<typeof ColourField>[0]['value']

const COLOURS = ['blue', 'teal', 'green', 'amber', 'orange', 'red', 'pink', 'violet', 'indigo', 'gray'] as const

export function LabelDialog({ label, labels, here, teller, onClose, onMade }: Props) {
  const t = useT()
  const [name, setName] = useState(label?.name ?? '')
  const [colour, setColour] = useState<Colour>((label?.colour ?? 'blue') as Colour)
  const [hidden, setHidden] = useState(label?.hidden ?? false)
  const taken = labels.some((one) => one.keyword !== label?.keyword && one.name.toLowerCase() === name.trim().toLowerCase())
  const save = async () => {
    if (name.trim() === '' || taken) return
    const input = { name, colour, hidden }
    if (label) {
      if (await teller.run('put', put(`/labels/${label.keyword}`), input, here)) onClose()
      return
    }
    const made = await teller.ask<LabelRow>('post', post('/labels'), input)
    if (made === null) return
    onClose()
    if (onMade) onMade(made)
    else await teller.reload(here)
  }
  return (
    <Dialog title={label ? t('label.edit') : t('label.new')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <TextField label={t('name')} hint={t('label.hint')} value={name} error={taken ? t('label.taken') : undefined} autoFocus maxLength={60} onChange={setName} />
        <ColourField label={t('colour')} value={colour} options={COLOURS.map((value) => ({ value, label: t(`colour.${value}`) }))} onChange={(next) => setColour(next as Colour)} />
        {label ? <Checkbox label={t('label.hide')} checked={hidden} onChange={setHidden} /> : null}
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === '' || taken || teller.busy}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
