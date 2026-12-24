import { Button, Form, IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { OwnField } from './types.ts'

type Option = { was: string | null; name: string }

const MOST = 100
export const isChoice = (kind: string) => kind === 'select' || kind === 'multiselect'

export function FieldEditor({ field, change, onClose }: { field: OwnField; change: SettingsProps['change']; onClose: () => void }) {
  const t = useText()
  const [name, setName] = useState(field.name)
  const [options, setOptions] = useState<Option[]>(field.options.map((option) => ({ was: option, name: option })))
  const [busy, setBusy] = useState(false)
  const gone = field.options.filter((option) => !options.some((one) => one.was === option))
  const write = (at: number, text: string) => setOptions(options.map((one, index) => (index === at ? { ...one, name: text } : one)))
  const drop = (at: number) => setOptions(options.filter((_, index) => index !== at))
  const raise = (at: number) => setOptions(options.map((one, index) => (index === at - 1 ? options[at]! : index === at ? options[at - 1]! : one)))
  const names = options.map((one) => one.name.trim())
  const isReady = name.trim() !== '' && (!isChoice(field.kind) || (names.length > 0 && names.every(Boolean) && new Set(names).size === names.length))
  const submit = async () => {
    setBusy(true)
    const isKept = await change({ action: 'editField', id: field.id, name: name.trim(), options: options.map((one, at) => ({ name: names[at], ...(one.was === null ? {} : { was: one.was }) })) })
    if (isKept) onClose()
    else setBusy(false)
  }
  return (
    <Form label={`${t('prj.settings.fieldEdit')}: ${field.name}`} onSubmit={() => void submit()}>
      <Stack gap={2}>
        <TextField label={t('prj.settings.fieldLabel')} maxLength={60} value={name} onChange={setName} />
        {isChoice(field.kind) ? (
          <>
            {options.map((option, at) => (
              <Row key={at} gap={2}>
                <TextField label={t('prj.settings.fieldOption', { n: at + 1 })} maxLength={200} value={option.name} onChange={(text) => write(at, text)} />
                <IconButton icon="arrow-up" label={`${t('prj.settings.moveUp')}: ${option.name}`} disabled={at === 0} onPress={() => raise(at)} />
                <IconButton icon="trash" label={`${t('prj.delete')}: ${option.name}`} disabled={options.length === 1} onPress={() => drop(at)} />
              </Row>
            ))}
            <Row><Button variant="text" disabled={options.length >= MOST} onPress={() => setOptions([...options, { was: null, name: '' }])}>{t('prj.settings.fieldOptionAdd')}</Button></Row>
            {gone.length > 0 ? <Text tone="muted">{t('prj.settings.fieldGone', { list: gone.join(', ') })}</Text> : null}
          </>
        ) : null}
        <Row gap={2}>
          <Button type="submit" variant="filled" disabled={busy || !isReady}>{t('prj.save')}</Button>
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
        </Row>
      </Stack>
    </Form>
  )
}
