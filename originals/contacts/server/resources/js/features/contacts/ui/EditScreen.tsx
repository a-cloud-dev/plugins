import { useReducer, useState } from 'react'
import type { ContactFields, ContactView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Callout } from '@/ui/Callout'
import { contactsApi } from '../data/contactsApi'
import { changedKeys, cleanFields, fieldsOfView, hasChanges, isBlank, patchOf } from '../model/draft'
import { editorReducer, initialEditor } from '../model/editorState'
import { listView } from '../model/route'
import { useContactActions } from '../state/actions'
import { useContacts } from '../state/context'
import { EditForm } from './EditForm'
import { Missing } from './Missing'
import { ScreenHeader } from './ScreenHeader'

type Props = { book: string; contact: ContactView | null; seed?: Partial<ContactFields> }

export function EditScreen({ book, contact, seed }: Props) {
  const { view } = useContacts()
  if (view.kind === 'edit' && !contact) return <Missing />
  return <Editor key={contact?.etag ?? 'new'} book={book} view={contact} seed={seed} />
}

function Editor({ book, view, seed }: { book: string; view: ContactView | null; seed?: Partial<ContactFields> }) {
  const { t, go } = useContacts()
  const actions = useContactActions()
  const [state, dispatch] = useReducer(editorReducer, view, (initial) => initialEditor(initial, seed))
  const [saving, setSaving] = useState(false)
  const dirty = view ? hasChanges(state.base, state.fields, state.photo) : !isBlank(state.fields) || state.photo !== undefined
  const close = (replace = false) => go(view ? { kind: 'detail', book, uid: view.uid } : listView(), replace)

  const save = async () => {
    if (saving || !dirty) return
    setSaving(true)
    try {
      if (!view) {
        const created = await actions.create(book, cleanFields(state.fields), state.photo ?? undefined)
        if (created) go({ kind: 'detail', book: created.addressBookId, uid: created.uid }, true)
        return
      }
      const result = await actions.update(book, view.uid, patchOf(state.base, state.fields, state.photo), state.etag)
      if (result === 'stale') {
        const fresh = await contactsApi.get(book, view.uid)
        dispatch({ type: 'conflict', etag: fresh.etag, changed: changedKeys(state.base, fieldsOfView(fresh)) })
        return
      }
      if (result) close(true)
    } finally {
      setSaving(false)
    }
  }

  return (
    <form
      className="flex min-h-full flex-col"
      onSubmit={(event) => {
        event.preventDefault()
        void save()
      }}
      onKeyDown={(event) => {
        if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
          event.preventDefault()
          void save()
        }
      }}
    >
      <ScreenHeader
        title={view ? t('con.editTitle') : t('con.newTitle')}
        back={() => close()}
        actions={
          <>
            <Button variant="outlined" onClick={() => close()}>{t('con.cancel')}</Button>
            <Button variant="filled" type="submit" disabled={!dirty || saving}>{state.conflict ? t('con.save.anyway') : t('con.save')}</Button>
          </>
        }
      />
      {state.conflict ? (
        <div className="mx-6 mt-4 max-w-180">
          <Callout tone="danger" title={t('con.conflict.title')}>
            <p>{t('con.conflict.body')}</p>
            <div className="mt-2">
              <Button variant="outlined" compact onClick={() => close(true)}>{t('con.conflict.discard')}</Button>
            </div>
          </Callout>
        </div>
      ) : null}
      <EditForm state={state} dispatch={dispatch} view={view} />
    </form>
  )
}
