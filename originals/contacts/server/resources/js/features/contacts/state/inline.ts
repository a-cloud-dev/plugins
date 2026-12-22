import { useState } from 'react'
import type { ContactFields, ContactView } from '@/types/api'
import { contactsApi } from '../data/contactsApi'
import { fieldsOfView } from '../model/draft'
import { SaveQueue } from '../model/saveQueue'
import { useContactActions } from './actions'
import { refresh } from './context'

export type Save = (change: Partial<ContactFields>, photo?: string | null) => Promise<void>

export function useInlineSave(view: ContactView): { fields: ContactFields; save: Save } {
  const actions = useContactActions()
  const [queue] = useState(() => new SaveQueue({ update: actions.update, get: contactsApi.get, saved: refresh }))
  return { fields: fieldsOfView(view), save: (change, photo) => queue.save(view, change, photo) }
}
