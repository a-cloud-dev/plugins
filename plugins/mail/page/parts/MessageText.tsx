import { Button, RichText, Stack, Text, useState, useT } from '@a-cloud/ui'
import type { Body } from '../shared/types.ts'

export function MessageText({ body }: { body: Body }) {
  const t = useT()
  const [all, setAll] = useState(false)
  return (
    <Stack gap={3}>
      <RichText label={t('message')} value={body.text} readOnly />
      {body.trimmed ? <Button variant="text" onPress={() => setAll(!all)}>{all ? t('quote.hide') : t('quote.show')}</Button> : null}
      {all && body.trimmed ? <RichText label={t('quote')} value={body.trimmed} readOnly /> : null}
      {body.cut ? <Text tone="muted" size="small">{t('message.cut')}</Text> : null}
    </Stack>
  )
}
