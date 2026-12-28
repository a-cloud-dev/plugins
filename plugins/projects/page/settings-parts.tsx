import { Button, Form, Row, TextField, type ComponentProps } from '@a-cloud/ui'
import { useText } from './model.ts'
import { useDraft } from './unsaved.ts'

type AddNameProps = { place: string; label: string; onAdd: (name: string) => Promise<boolean>; children?: ComponentProps<'Row'>['children'] }

export function AddName({ place, label, onAdd, children }: AddNameProps) {
  const t = useText()
  const { draft: { name }, set, forget } = useDraft(place, { name: '' })
  const submit = async () => {
    if (name.trim() !== '' && (await onAdd(name.trim()))) forget()
  }
  return (
    <Form label={label} onSubmit={() => void submit()}>
      <Row gap={2} wrap>
        <TextField label={label} maxLength={60} value={name} onChange={(next) => set({ name: next })} />
        {children}
        <Button type="submit" variant="outlined" disabled={name.trim() === ''}>{t('prj.add')}</Button>
      </Row>
    </Form>
  )
}
