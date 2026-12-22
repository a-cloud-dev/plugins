import { useState } from 'react'
import { Disclosure } from '@/ui/Disclosure'
import { TextField } from '@/ui/Fields'
import { DateField, InlineInput } from '@/ui/kit'
import type { ContactView } from '@/types/api'
import { useContactsT } from '../messages'
import { displayName } from '../model/draft'
import { mergeLabels, addPendingLabel, usePendingLabels } from '../model/pendingLabels'
import type { EditorAction, EditorState } from '../model/editorState'
import { useContacts } from '../state/context'
import { AddressRows } from './AddressRows'
import { ContactLabelsField } from './ContactLabelsField'
import { CustomRows, DateRows } from './ExtraRows'
import { FormField } from './FormRows'
import { LabelDialog } from './LabelDialog'
import { PhotoField } from './PhotoField'
import { ValueRows } from './ValueRows'
import { Properties } from '@/ui/kit'

type Props = { state: EditorState; dispatch: (action: EditorAction) => void; view: ContactView | null }
type TextKey = 'prefix' | 'givenName' | 'middleName' | 'familyName' | 'suffix' | 'nickname' | 'organization' | 'jobTitle'

export function EditForm({ state, dispatch, view }: Props) {
  const t = useContactsT()
  const { counts } = useContacts()
  const { fields } = state
  const pending = usePendingLabels()
  const [creating, setCreating] = useState(false)
  const known = mergeLabels(counts.labels.map((label) => label.name), [...pending, ...fields.labels])
  const text = (key: TextKey, label: Parameters<typeof t>[0], autoComplete?: string) => (
    <TextField label={t(label)} autoComplete={autoComplete} value={fields[key]} onChange={(event) => dispatch({ type: 'field', key, value: event.target.value })} />
  )
  const name = displayName(fields)
  return (
    <div className="flex max-w-180 flex-col gap-4 px-6 py-6">
      <div className="flex items-start gap-4">
        <PhotoField name={name || '?'} existing={view?.hasPhoto ? { book: view.addressBookId, uid: view.uid, etag: view.etag } : null} photo={state.photo} onChange={(photo) => dispatch({ type: 'photo', photo })} />
        <div className="grid min-w-0 flex-1 grid-cols-2 gap-3">
          {text('givenName', 'con.field.givenName', 'given-name')}
          {text('familyName', 'con.field.familyName', 'family-name')}
        </div>
      </div>
      <Disclosure title={t('con.field.moreNames')}>
        <div className="grid grid-cols-2 gap-3">
          {text('prefix', 'con.field.prefix', 'honorific-prefix')}
          {text('middleName', 'con.field.middleName', 'additional-name')}
          {text('suffix', 'con.field.suffix', 'honorific-suffix')}
          {text('nickname', 'con.field.nickname', 'nickname')}
        </div>
      </Disclosure>
      <Properties top label={t('con.detail.info')}>
        <FormField label={t('con.field.company')}>
          <div className="grid grid-cols-2 gap-2">
            {text('organization', 'con.field.company', 'organization')}
            {text('jobTitle', 'con.field.jobTitle', 'organization-title')}
          </div>
        </FormField>
        <ValueRows list="emails" title="con.field.email" rows={fields.emails} dispatch={dispatch} addKey="con.email.add" type="email" autoComplete="email" />
        <ValueRows list="phones" title="con.field.phone" rows={fields.phones} dispatch={dispatch} addKey="con.phone.add" type="tel" autoComplete="tel" />
        <AddressRows rows={fields.addresses} dispatch={dispatch} />
        <ValueRows list="urls" title="con.field.website" rows={fields.urls} dispatch={dispatch} addKey="con.website.add" type="url" autoComplete="url" />
        <FormField label={t('con.birthday')}>
          <div className="max-w-64">
            <DateField bare locale={t.locale === 'de' ? 'de' : 'en'} label={t('con.birthday')} value={fields.birthday} onChange={(iso) => dispatch({ type: 'field', key: 'birthday', value: iso })} openLabel={t('con.birthday.open')} />
          </div>
        </FormField>
        <DateRows rows={fields.dates} dispatch={dispatch} />
        <CustomRows rows={fields.custom} dispatch={dispatch} />
        <FormField label={t('con.notes')}>
          <InlineInput multiline label={t('con.notes')} placeholder={t('con.notes')} value={fields.notes} onChange={(event) => dispatch({ type: 'field', key: 'notes', value: event.target.value })} height={96} width="100%" />
        </FormField>
        <ContactLabelsField value={fields.labels} known={known} onChange={(labels) => dispatch({ type: 'labels', labels })} onNew={() => setCreating(true)} />
      </Properties>
      <LabelDialog
        open={creating}
        title={t('con.label.new')}
        initial=""
        confirm={t('con.label.apply')}
        taken={known}
        onClose={() => setCreating(false)}
        onSubmit={(label) => {
          setCreating(false)
          addPendingLabel(pending, label)
          dispatch({ type: 'labels', labels: [...fields.labels, label] })
        }}
      />
    </div>
  )
}
