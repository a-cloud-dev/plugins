import { TextField } from '@/ui/Fields'
import type { LabeledValue } from '@/types/api'
import { useContactsT, type ContactsKey } from '../messages'
import type { ValueList } from '../model/draft'
import { PHONE_LABELS, PRESET_LABELS } from '../model/display'
import type { EditorAction } from '../model/editorState'
import { AddRow, FormField, RemovableRow } from './FormRows'
import { LabelSelect } from './LabelSelect'

type Props = {
  list: ValueList
  title: ContactsKey
  rows: readonly LabeledValue[]
  dispatch: (action: EditorAction) => void
  addKey: ContactsKey
  type: 'email' | 'tel' | 'url'
  autoComplete: string
}

export function ValueRows({ list, title, rows, dispatch, addKey, type, autoComplete }: Props) {
  const t = useContactsT()
  const presets = list === 'phones' ? PHONE_LABELS : PRESET_LABELS
  const defaultLabel = list === 'phones' ? 'mobile' : 'home'
  return (
    <FormField label={t(title)}>
      {rows.map((row, index) => (
        <RemovableRow key={index} onRemove={() => dispatch({ type: 'removeRow', list, index })}>
          <div className="min-w-0 flex-1">
            <TextField filled label={t(title)} type={type} autoComplete={autoComplete} value={row.value} onChange={(event) => dispatch({ type: 'row', list, index, value: event.target.value, label: row.label })} />
          </div>
          <LabelSelect label={t('con.type.label')} value={row.label} presets={presets} onChange={(label) => dispatch({ type: 'row', list, index, value: row.value, label })} />
        </RemovableRow>
      ))}
      <AddRow label={t(addKey)} onClick={() => dispatch({ type: 'addRow', list, label: defaultLabel })} />
    </FormField>
  )
}
