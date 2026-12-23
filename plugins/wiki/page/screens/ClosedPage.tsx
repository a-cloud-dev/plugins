import { AppHeader, Button, Empty, Row, Stack, TextField, useState, useT } from '@a-cloud/ui'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData } from '../shared/types.ts'

export type ClosedData = { frame: FrameData; id: number }

export function ClosedPage({ frame, id }: ClosedData) {
  const t = useT()
  const act = useAct()
  const [words, setWords] = useState('')
  const [asked, setAsked] = useState<number | null>(null)
  const ask = async () => {
    if (await act.run('post', `/pages/${id}/ask`, { words })) setAsked(id)
  }
  return (
    <Frame title={t('ask.title')} frame={frame} at="page" act={act} readable>
      <AppHeader title={t('ask.title')} />
      {asked === id ? (
        <Empty icon="check" title={t('ask.sent')} body={t('ask.sent.body')} />
      ) : (
        <Stack gap={4}>
          <Empty icon="lock" title={t('ask.title')} body={t('ask.body')} />
          <TextField label={t('ask.words')} multiline maxLength={500} value={words} onChange={setWords} />
          <Row align="end">
            <Button variant="filled" disabled={act.busy} onPress={() => void ask()}>
              {t('ask.send')}
            </Button>
          </Row>
        </Stack>
      )}
    </Frame>
  )
}
