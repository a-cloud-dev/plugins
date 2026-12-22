import { TextField } from '@/ui/Fields'
import { DateField } from '@/ui/kit'
import type { LabeledValue } from '@/types/api'
import { useContactsT } from '../messages'
import { DATE_LABELS } from '../model/display'
import type { EditorAction } from '../model/editorState'
import { AddRow, FormField, RemovableRow } from './FormRows'
import { LabelSelect } from './LabelSelect'

type Props = { rows: readonly LabeledValue[]; dispatch: (action: EditorAction) => void }

export function DateRows({ rows, dispatch }: Props) {
  const t = useContactsT()
  const locale = t.locale === 'de' ? 'de' : 'en'
  return (
    <FormField label={t('con.field.date')}>
      {rows.map((row, index) => (
        <RemovableRow key={index} onRemove={() => dispatch({ type: 'removeRow', list: 'dates', index })}>
          <div className="min-w-0 flex-1">
            <DateField bare locale={locale} label={t('con.field.date')} value={row.value || null} onChange={(iso) => dispatch({ type: 'row', list: 'dates', index, value: iso ?? '', label: row.label })} openLabel={t('con.date.open')} />
          </div>
          <LabelSelect label={t('con.type.label')} value={row.label} presets={DATE_LABELS} onChange={(label) => dispatch({ type: 'row', list: 'dates', index, value: row.value, label })} />
        </RemovableRow>
      ))}
      <AddRow label={t('con.date.add')} onClick={() => dispatch({ type: 'addRow', list: 'dates', label: 'anniversary' })} />
    </FormField>
  )
}

export function CustomRows({ rows, dispatch }: Props) {
  const t = useContactsT()
  return (
    <FormField label={t('con.field.custom')}>
      {rows.map((row, index) => (
        <RemovableRow key={index} onRemove={() => dispatch({ type: 'removeRow', list: 'custom', index })}>
          <div className="grid min-w-0 flex-1 grid-cols-3 gap-2">
            <TextField label={t('con.field.customName')} value={row.label} onChange={(event) => dispatch({ type: 'row', list: 'custom', index, value: row.value, label: event.target.value })} />
            <div className="col-span-2">
              <TextField label={t('con.field.customValue')} value={row.value} onChange={(event) => dispatch({ type: 'row', list: 'custom', index, value: event.target.value, label: row.label })} />
            </div>
          </div>
        </RemovableRow>
      ))}
      <AddRow label={t('con.custom.add')} onClick={() => dispatch({ type: 'addRow', list: 'custom', label: '' })} />
    </FormField>
  )
}
