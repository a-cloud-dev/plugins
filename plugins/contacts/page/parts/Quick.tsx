import { RichText, useT } from '@a-cloud/ui'
import { chatPath, mailPath, mapPath, phonePath } from '../shared/people.ts'
import type { Fields } from '../shared/types.ts'

type Way = { label: string; href: string }

export function waysTo(t: (key: string) => string, fields: Fields): Way[] {
  const mobile = fields.phones.find((phone) => phone.label === 'mobile')
  const phone = mobile ?? fields.phones.find((one) => one.label !== 'fax')
  const chat = fields.chats.map(chatPath).find((href) => href !== null)
  const [mail, address] = [fields.emails[0], fields.addresses[0]]
  return [
    ...(mail ? [{ label: t('way.mail'), href: mailPath(mail.value) }] : []),
    ...(phone ? [{ label: t('way.call'), href: phonePath(phone.value) }] : []),
    ...(chat ? [{ label: t('way.chat'), href: chat }] : []),
    ...(address ? [{ label: t('way.map'), href: mapPath(address) }] : []),
  ]
}

export function Quick({ fields }: { fields: Fields }) {
  const t = useT()
  const ways = waysTo(t, fields)
  if (ways.length === 0) return null
  const words = ways.flatMap((way, at) => [...(at === 0 ? [] : [{ type: 'text', text: '   ·   ' }]), { type: 'text', text: way.label, marks: [{ type: 'link', attrs: { href: way.href } }] }])
  return <RichText readOnly label={t('way.all')} value={{ type: 'doc', content: [{ type: 'paragraph', content: words }] }} />
}
