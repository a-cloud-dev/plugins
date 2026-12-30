import { Button, FileLink, List, ListItem, Page, Row, Stack, Text, useT, useVisit } from '@a-cloud/ui'
import { get, type Pointed as Props } from '../generated.ts'

export function Pointed({ file, name }: Props) {
  const t = useT()
  const visit = useVisit()
  return (
    <Page title={t('pointed')}>
      <Stack gap={4}>
        <Text>{t('pointed.text')}</Text>
        <List label={t('document')} tiles>
          <ListItem title={name || t('document')} leading={[{ kind: 'preview', file, version: '' }]} trailing={[{ kind: 'place', file }]} />
        </List>
        <Row gap={2} wrap>
          <FileLink label={t('pointed.open')} node={Number(file)} name={name} variant="filled" />
          <Button onPress={() => void visit('get', get('/'))}>{t('pointed.back')}</Button>
        </Row>
      </Stack>
    </Page>
  )
}
