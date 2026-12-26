import { Dialog, RichText, Stack, Text, TextField, useEffect, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { inFields, mailToAll } from '../shared/people.ts'

type Props = { path: string; act: Act; onClose: () => void }

export function WriteTo({ path, act, onClose }: Props) {
  const t = useT()
  const [addresses, setAddresses] = useState<string[] | null>(null)
  useEffect(() => {
    void act.ask<string[]>(path, []).then(setAddresses)
  }, [path])
  const href = mailToAll(addresses ?? [])
  const words = fill(t('mail.to'), { n: count(t, addresses?.length ?? 0) })
  const link = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: words, marks: [{ type: 'link', attrs: { href: href ?? '' } }] }] }] }
  return (
    <Dialog title={t('mail.write')} open onClose={onClose}>
      <Stack gap={3}>
        {addresses === null ? <Text tone="muted">{t('loading')}</Text> : null}
        {addresses?.length === 0 ? <Text>{t('mail.none')}</Text> : null}
        {addresses && addresses.length > 0 && href ? <RichText readOnly label={words} value={link} /> : null}
        {addresses && addresses.length > 0 && !href ? <Text>{t('mail.many')}</Text> : null}
        {inFields(addresses ?? []).map((text, at, all) => (
          <TextField key={at} multiline label={all.length > 1 ? `${t('mail.addresses')} ${at + 1}/${all.length}` : t('mail.addresses')} hint={t(href ? 'mail.hidden' : 'mail.hide')} value={text} onChange={() => undefined} />
        ))}
      </Stack>
    </Dialog>
  )
}
