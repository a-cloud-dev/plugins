import { IconButton, RichText, Row, Stack, Text, useState, useT } from '@a-cloud/ui'
import type { Body } from '../shared/types.ts'

export function MessageText({ body }: { body: Body }) {
  const t = useT()
  const [all, setAll] = useState(false)
  return (
    <Stack gap={3}>
      <RichText label={t('message')} value={body.text} readOnly />
      {body.trimmed ? <Row gap={0}><IconButton icon="more" label={all ? t('quote.hide') : t('quote.show')} pressed={all} onPress={() => setAll(!all)} /></Row> : null}
      {all && body.trimmed ? <RichText label={t('quote')} value={body.trimmed} readOnly /> : null}
      {body.cut ? <Text tone="muted" size="small">{t('message.cut')}</Text> : null}
    </Stack>
  )
}
