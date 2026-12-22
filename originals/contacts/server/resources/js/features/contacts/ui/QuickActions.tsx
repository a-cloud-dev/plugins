import { usePage } from '@inertiajs/react'
import type { ContactView } from '@/types/api'
import { useT } from '@/i18n'
import { startIn } from '@/features/connect/light'
import { Button } from '@/ui/Button'
import { copyText } from '@/ui/hooks/clipboard'
import { notify } from '@/ui/hooks/snackbar'
import { useContactsT } from '../messages'
import { telHref } from '../model/display'
import { CalendarPlusIcon, CopyIcon, MailIcon, PhoneIcon } from 'lucide-react'

export function QuickActions({ view }: { view: ContactView }) {
  const t = useContactsT()
  const core = useT()
  const disabled = usePage().props.instance?.disabledApps ?? []
  const email = view.emails[0]?.value
  const phone = view.phones[0]?.value
  const name = view.fullName || email || ''
  if (!email && !phone) return null
  const copy = () => void copyText(email ?? phone ?? '').then((done) => notify(done ? t('con.copied') : t('con.copyFailed')))
  const mailEnabled = !disabled.includes('mail')
  const calEnabled = !disabled.includes('calendar')
  return (
    <div role="group" aria-label={t('con.quick.label')} className="flex flex-wrap gap-2">
      {email ? (
        mailEnabled ? (
          <Button variant="outlined" icon={MailIcon} onClick={() => startIn('mail', { to: [{ name, email }] })}>{t('con.quick.mail')}</Button>
        ) : (
          <Button variant="outlined" icon={MailIcon} href={`mailto:${email}`}>{t('con.quick.mail')}</Button>
        )
      ) : null}
      {email && calEnabled ? (
        <Button variant="outlined" icon={CalendarPlusIcon} onClick={() => startIn('calendar', { guests: [{ name, email }] })}>{core('connect.meet')}</Button>
      ) : null}
      {phone ? <Button variant="outlined" icon={PhoneIcon} href={telHref(phone)}>{t('con.quick.call')}</Button> : null}
      <Button variant="outlined" icon={CopyIcon} onClick={copy}>{t('con.quick.copy')}</Button>
    </div>
  )
}
