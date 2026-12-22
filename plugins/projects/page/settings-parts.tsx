import { Button, Form, Row, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { useText } from './model.ts'

type AddNameProps = { label: string; onAdd: (name: string) => Promise<boolean>; children?: ComponentProps<'Row'>['children'] }

export function AddName({ label, onAdd, children }: AddNameProps) {
  const t = useText()
  const [name, setName] = useState('')
  const submit = async () => {
    if (name.trim() !== '' && (await onAdd(name.trim()))) setName('')
  }
  return (
    <Form label={label} onSubmit={() => void submit()}>
      <Row gap={2} wrap>
        <TextField label={label} maxLength={60} value={name} onChange={setName} />
        {children}
        <Button type="submit" variant="outlined" disabled={name.trim() === ''}>{t('prj.add')}</Button>
      </Row>
    </Form>
  )
}
