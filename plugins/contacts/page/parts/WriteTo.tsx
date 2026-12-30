import { Button, Dialog, IconButton, Row, Stack, Text, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { short } from '../shared/format.ts'
import { mailToAll, parcels } from '../shared/people.ts'

type Props = { path: string; act: Act; onClose: () => void }

export function WriteTo({ path, act, onClose }: Props) {
  const t = useT()
  const { many } = useFormat()
  const [addresses, setAddresses] = useState<string[] | null>(null)
  useEffect(() => {
    void act.ask<string[]>(path, []).then(setAddresses)
  }, [path])
  const href = mailToAll(addresses ?? [])
  return (
    <Dialog title={t('mail.write')} open onClose={onClose}>
      {!addresses || addresses.length === 0 ? (
        <Text>{t(addresses ? 'mail.none' : 'loading')}</Text>
      ) : (
        <Stack gap={3}>
          {parcels(addresses).map((text) => (
            <Row key={text} gap={2} stays>
              <Text>{short(text, 300)}</Text>
              <IconButton icon="copy" label={t('mail.copy')} copy={{ text }} />
            </Row>
          ))}
          <Text tone="muted">{t(href ? 'mail.hidden' : 'mail.many')}</Text>
          {href ? <Row align="end"><Button variant="filled" to={href}>{many('mail.to', addresses.length)}</Button></Row> : null}
        </Stack>
      )}
    </Dialog>
  )
}
