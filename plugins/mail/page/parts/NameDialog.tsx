import { Button, Dialog, Form, Row, TextField, useState, useT } from '@a-cloud/ui'
import { put } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { addressTitle } from '../shared/format.ts'
import type { AccountRow } from '../shared/types.ts'

const LONGEST = 60

type Props = { row: AccountRow; here: string; teller: Teller; onClose: () => void }

export function NameDialog({ row, here, teller, onClose }: Props) {
  const t = useT()
  const [name, setName] = useState(row.name)
  const save = async () => {
    if (await teller.run('put', put(`/mailboxes/${row.id}/name`), { name }, here)) onClose()
  }
  return (
    <Dialog title={t('box.name')} description={t('box.name.why')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <TextField label={t('name')} value={name} maxLength={LONGEST} placeholder={addressTitle(row.address)} onChange={setName} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={teller.busy}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
