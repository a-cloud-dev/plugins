import { AppHeader, Button, Callout, Page, Properties, Property, Row, Stack, Text, useLocale, useState, useT } from '@a-cloud/ui'
import { Filling } from '../ask/Filling.tsx'
import { linkOf } from '../ask/prefill.ts'
import { canonicalAll } from '../ask/words.ts'
import type { Values } from '../ask/value.ts'
import type { Dress, FrameData, Head, Item, Rules } from '../shared/types.ts'

export type LookData = { frame: FrameData; head: Head; brand: Dress | null; items: Item[]; rules: Rules; left: Record<string, number> }

export function Look({ frame, head, brand, items, rules, left }: LookData) {
  const t = useT()
  const [values, setValues] = useState<Values>({})
  const [at, setAt] = useState(0)
  const [isDone, setDone] = useState(false)
  const link = linkOf(frame.id, items, canonicalAll(items, values, useLocale()))
  const back = `/forms/${frame.id}`
  const again = () => {
    setValues({})
    setAt(0)
    setDone(false)
  }
  return (
    <Page title={head.title || t('form.untitled')} width="readable" heading="content" nav="none">
      <AppHeader title={head.title || t('form.untitled')}>
        <Button variant="outlined" to={back}>{t(frame.edit ? 'look.back' : 'back')}</Button>
      </AppHeader>
      <Stack gap={4}>
        <Callout>
          <Stack gap={2}>
            <Text>{t('look.told')}</Text>
            {link === `/f/${frame.id}` ? null : <Properties><Property label={t('look.link')} to={link} copy={link}>{t('look.link.open')}</Property></Properties>}
          </Stack>
        </Callout>
        {isDone ? (
          <Stack gap={3}>
            <Text size="large">{t('fill.thanks')}</Text>
            <Text>{rules.thanks || t('fill.sent')}</Text>
            <Row><Button variant="outlined" onPress={again}>{t('look.again')}</Button></Row>
          </Stack>
        ) : (
          <Filling head={head} brand={brand} items={items} values={values} at={at} mixing={frame.id} left={left} wrong={{}} progress={rules.progress} busy={false} sendWords={t('fill.send')} onValues={setValues} onAt={setAt} onSend={() => setDone(true)} />
        )}
      </Stack>
    </Page>
  )
}
