import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { listView } from '../model/route'
import { useContacts } from '../state/context'
import { CircleAlertIcon } from 'lucide-react'

export function Missing() {
  const { t, go } = useContacts()
  return <Empty icon={CircleAlertIcon} title={t('con.notFound')} body={t('con.notFound.body')} role="alert" action={<Button variant="filled" onClick={() => go(listView())}>{t('con.back')}</Button>} />
}
