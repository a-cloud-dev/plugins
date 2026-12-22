import { notifyError } from '@/ui/hooks/snackbar'
import { contactsApi } from '../data/contactsApi'
import { mergeFields } from '../model/merge'
import { useContactActions, type Target } from '../state/actions'
import { useContacts } from '../state/context'

export function useListMerge(): (targets: readonly (Target & { addressBookId: string })[]) => Promise<void> {
  const { t } = useContacts()
  const actions = useContactActions()
  return async (targets) => {
    const book = targets[0]?.addressBookId
    if (!book || targets.some((target) => target.addressBookId !== book)) {
      notifyError(t('con.merge.sameBook'))
      return
    }
    try {
      const views = await Promise.all(targets.map((target) => contactsApi.get(book, target.uid)))
      const [keep, ...rest] = views
      if (!keep) return
      await actions.merge(book, keep.uid, rest.map((view) => view.uid), mergeFields(views))
    } catch (cause) {
      actions.failure(cause)
    }
  }
}
