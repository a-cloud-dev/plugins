import { TextField } from '@/ui/Fields'
import type { Address } from '@/types/api'
import { useContactsT } from '../messages'
import { PRESET_LABELS } from '../model/display'
import type { EditorAction } from '../model/editorState'
import { AddRow, FormField, RemovableRow } from './FormRows'
import { LabelSelect } from './LabelSelect'

export function AddressRows({ rows, dispatch }: { rows: readonly Address[]; dispatch: (action: EditorAction) => void }) {
  const t = useContactsT()
  return (
    <FormField label={t('con.field.address')}>
      {rows.map((row, index) => {
        const set = (patch: Partial<Address>) => dispatch({ type: 'address', index, patch })
        return (
          <RemovableRow key={index} onRemove={() => dispatch({ type: 'removeAddress', index })}>
            <div className="grid min-w-0 flex-1 grid-cols-2 gap-2">
              <div className="col-span-2">
                <TextField label={t('con.field.street')} autoComplete="street-address" value={row.street} onChange={(event) => set({ street: event.target.value })} />
              </div>
              <TextField label={t('con.field.postalCode')} autoComplete="postal-code" value={row.postalCode} onChange={(event) => set({ postalCode: event.target.value })} />
              <TextField label={t('con.field.city')} autoComplete="address-level2" value={row.locality} onChange={(event) => set({ locality: event.target.value })} />
              <TextField label={t('con.field.region')} autoComplete="address-level1" value={row.region} onChange={(event) => set({ region: event.target.value })} />
              <TextField label={t('con.field.country')} autoComplete="country-name" value={row.country} onChange={(event) => set({ country: event.target.value })} />
            </div>
            <LabelSelect label={t('con.type.label')} value={row.label} presets={PRESET_LABELS} onChange={(label) => set({ label })} />
          </RemovableRow>
        )
      })}
      <AddRow label={t('con.address.add')} onClick={() => dispatch({ type: 'addAddress', label: 'home' })} />
    </FormField>
  )
}
