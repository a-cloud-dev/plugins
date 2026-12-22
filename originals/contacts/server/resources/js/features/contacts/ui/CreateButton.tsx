import { router, usePage } from '@inertiajs/react'
import type { AddressBookView } from '@/types/api'
import { useT } from '@/i18n'
import { useContributeNewEntries } from '@/ui/hooks/newEntries'
import { hrefOf } from '../model/route'
import { UserPlusIcon } from 'lucide-react'

export function CreateButton() {
  const t = useT()
  const { props } = usePage<{ books?: AddressBookView[] }>()
  const writable = props.books?.filter((entry) => entry.rights.mayWrite) ?? []
  const book = (writable.find((entry) => entry.isDefault) ?? writable[0])?.id ?? null
  useContributeNewEntries('contacts', writable.length === 0 ? [] : [{ id: 'contact', label: t('shell.new.contact'), icon: UserPlusIcon, onSelect: () => router.visit(hrefOf({ kind: 'new', book }), { preserveState: true }) }])
  return null
}
