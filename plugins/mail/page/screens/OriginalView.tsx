import { Button, FileLink, Page, Properties, Property, Row, Stack, Text, TextField, useT } from '@a-cloud/ui'
import { full, headline } from '../shared/format.ts'
import { mailPath, stayIn } from '../shared/paths.ts'
import { written } from '../shared/people.ts'
import type { Original } from '../shared/types.ts'
import { useGoing } from '../shared/visit.ts'

const LIMIT = 20_000

export function OriginalView(view: Original) {
  stayIn(view.person)
  const t = useT()
  const visit = useGoing()
  return (
    <Page title={t('original')} tabTitle={`${t('original')} – ${headline(view.subject)}`}>
      <Stack gap={4}>
        <Row gap={2}>
          <Button variant="outlined" onPress={() => void visit('get', mailPath({ place: 'inbox', query: '', unread: false }, { open: view.talk }))}>{t('back')}</Button>
          <FileLink label={t('original.save')} file="source" />
        </Row>
        <Properties label={t('original')}>
          <Property label={t('subject')}><Text>{view.subject}</Text></Property>
          <Property label={t('from')}><Text>{written(view.from)}</Text></Property>
          <Property label={t('date')}><Text>{full(t, view.at)}</Text></Property>
          <Property label="Message-ID"><Text>{view.message_id}</Text></Property>
        </Properties>
        <TextField label={t('original.source')} value={view.text.slice(0, LIMIT)} multiline disabled />
        {view.cut || view.text.length > LIMIT ? <Text tone="muted">{t('original.cut')}</Text> : null}
      </Stack>
    </Page>
  )
}
