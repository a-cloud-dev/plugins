import type { Mark } from '@a-cloud/ui'
import { chatPath, mailPath, mapPath, phonePath, smsPath } from './people.ts'
import type { Fields } from './types.ts'

type Way = { label: string; icon: 'inbox' | 'phone' | 'comment' | 'open' | 'send'; href: string }

const MOST_WAYS = 3

export function waysTo(t: (key: string) => string, fields: Fields): Way[] {
  const mobile = fields.phones.find((phone) => phone.label === 'mobile')
  const phone = mobile ?? fields.phones.find((one) => one.label !== 'fax')
  const chat = fields.chats.map(chatPath).find((href) => href !== null)
  const [mail, address] = [fields.emails[0], fields.addresses[0]]
  const all: (Way | null)[] = [
    mail ? { label: t('way.mail'), icon: 'inbox', href: mailPath(mail.value) } : null,
    phone ? { label: t('way.call'), icon: 'phone', href: phonePath(phone.value) } : null,
    mobile ? { label: t('way.sms'), icon: 'send', href: smsPath(mobile.value) } : null,
    chat ? { label: t('way.chat'), icon: 'comment', href: chat } : null,
    address ? { label: t('way.map'), icon: 'open', href: mapPath(address) } : null,
  ]
  return all.filter((way) => way !== null).slice(0, MOST_WAYS)
}

export const waysAsMarks = (ways: Way[]): Mark[] => ways.map(({ label, icon, href }) => ({ kind: 'tag', label, icon, to: href, filled: true, strong: true, signal: 'indigo' }))
