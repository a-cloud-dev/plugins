import { Button, Form, IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'
import { addedUnder, namesOf, openedOptions, raised, without, type Option } from './pairs.ts'
import type { SettingsProps } from './settings.tsx'
import type { OwnField } from './types.ts'

const MOST = 100
const MOST_PAIRS = 300
export const isChoice = (kind: string) => kind === 'select' || kind === 'multiselect' || kind === 'cascade'

export function FieldEditor({ field, change, onClose }: { field: OwnField; change: SettingsProps['change']; onClose: () => void }) {
  const t = useText()
  const isPaired = field.kind === 'cascade'
  const [name, setName] = useState(field.name)
  const [options, setOptions] = useState<Option[]>(openedOptions(field.options, isPaired))
  const [unit, setUnit] = useState(field.options[0] ?? '')
  const most = isPaired ? MOST_PAIRS : MOST
  const [busy, setBusy] = useState(false)
  const gone = field.options.filter((option) => !options.some((one) => one.was === option))
  const write = (at: number, text: string) => setOptions(options.map((one, index) => (index === at ? { ...one, name: text } : one)))
  const names = namesOf(options)
  const isNamed = options.every((one) => one.name.trim() !== '' && !(isPaired && !one.under && one.name.includes('→')))
  const isReady = name.trim() !== '' && (!isChoice(field.kind) || (names.length > 0 && isNamed && new Set(names).size === names.length))
  const submit = async () => {
    setBusy(true)
    const isKept = await change({ action: 'editField', id: field.id, name: name.trim(), options: field.kind === 'number' ? [{ name: unit }] : options.map((one, at) => ({ name: names[at], ...(one.was === null ? {} : { was: one.was }) })) })
    if (isKept) onClose()
    else setBusy(false)
  }
  return (
    <Form label={`${t('prj.settings.fieldEdit')}: ${field.name}`} onSubmit={() => void submit()}>
      <Stack gap={2}>
        <TextField label={t('prj.settings.fieldLabel')} maxLength={60} value={name} onChange={setName} />
        {field.kind === 'number' ? <TextField label={t('prj.settings.fieldUnit')} hint={t('prj.settings.fieldUnitHint')} maxLength={12} value={unit} onChange={setUnit} /> : null}
        {isChoice(field.kind) ? (
          <>
            {options.map((option, at) => (
              <Row key={at} gap={2}>
                {option.under ? <Text tone="muted">→</Text> : null}
                <TextField label={option.under ? t('prj.settings.fieldSecond', { n: at + 1, name: options.findLast((one, index) => index < at && !one.under)?.name ?? '' }) : t('prj.settings.fieldOption', { n: at + 1 })} maxLength={200} value={option.name} onChange={(text) => write(at, text)} />
                <IconButton icon="arrow-up" label={`${t('prj.settings.moveUp')}: ${option.name}`} disabled={at === 0 || (option.under && !options[at - 1]!.under)} onPress={() => setOptions(raised(options, at))} />
                {isPaired && !option.under ? <IconButton icon="plus" label={t('prj.settings.fieldUnder', { name: option.name })} disabled={options.length >= most} onPress={() => setOptions(addedUnder(options, at))} /> : null}
                <IconButton icon="trash" label={`${t('prj.delete')}: ${option.name}`} disabled={without(options, at).length === 0} onPress={() => setOptions(without(options, at))} />
              </Row>
            ))}
            <Row><Button variant="text" disabled={options.length >= most} onPress={() => setOptions([...options, { was: null, name: '', under: false }])}>{t('prj.settings.fieldOptionAdd')}</Button></Row>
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
