import { MultiSelectField, Property, TextField, useState } from '@a-cloud/ui'
import { useText } from './model.ts'

const NEW = ' new'
const MOST = 100

export function Labels({ value, known, disabled, plain = false, onChange }: { value: string[]; known: string[]; disabled: boolean; plain?: boolean; onChange: (labels: string[]) => void }) {
  const t = useText()
  const [writing, setWriting] = useState(false)
  const label = t('prj.field.labels')
  const add = (text: string) => {
    setWriting(false)
    const added = text.split(/\s+/).filter((word) => word !== '' && !value.includes(word))
    if (added.length > 0) onChange([...value, ...added])
  }
  const options = [...new Set([...value, ...known])].map((name) => ({ value: name, label: name }))
  const field = writing ? (
    <TextField label={t('prj.label.new')} autoFocus maxLength={200} value="" placeholder={t('prj.label.new')} onCommit={add} />
  ) : (
    <MultiSelectField label={label} disabled={disabled} values={value.slice(0, MOST)} options={[{ value: NEW, label: t('prj.label.new') }, ...options]} onChange={(next) => (next.includes(NEW) ? setWriting(true) : onChange(next))} />
  )
  return plain ? field : <Property label={label}>{field}</Property>
}
