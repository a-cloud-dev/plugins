import { chatPath, mailPath, mapPath, phonePath, smsPath } from './people.ts'
import { link } from './format.ts'
import type { Fields } from './types.ts'

type Way = { label: string; href: string }

export function waysTo(t: (key: string) => string, fields: Fields): Way[] {
  const mobile = fields.phones.find((phone) => phone.label === 'mobile')
  const phone = mobile ?? fields.phones.find((one) => one.label !== 'fax')
  const chat = fields.chats.map(chatPath).find((href) => href !== null)
  const [mail, address] = [fields.emails[0], fields.addresses[0]]
  const all: (Way | null)[] = [
    mail ? { label: t('way.mail'), href: mailPath(mail.value) } : null,
    phone ? { label: t('way.call'), href: phonePath(phone.value) } : null,
    mobile ? { label: t('way.sms'), href: smsPath(mobile.value) } : null,
    chat ? { label: t('way.chat'), href: chat } : null,
    address ? { label: t('way.map'), href: mapPath(address) } : null,
  ]
  return all.filter((way) => way !== null).filter((way) => link(way.href) !== undefined)
}
