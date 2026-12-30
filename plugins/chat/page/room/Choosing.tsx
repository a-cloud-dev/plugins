import { Dialog, FileActions, FilePicker, Row, Stack, Text, useState, useT, type Json } from '@a-cloud/ui'
import type { ReactNode } from 'react'
import { post } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import type { ChosenFile } from '../shared/carried.ts'

export type Chosen = { into: string; file: ChosenFile }

export function useChoosing(act: Act, onChosen: (chosen: Chosen) => void): { heard: Record<string, (said: Json) => void>; shown: ReactNode } {
  const t = useT()
  const [into, setInto] = useState<string | null>(null)
  const [shared, share] = useState<ChosenFile[]>([])
  const choose = async (id: string) => {
    const target = into ?? ''
    setInto(null)
    const { ok, value, reason } = await act.ask<ChosenFile>(post('/files/chosen'), { id })
    if (ok && value) onChosen({ into: target, file: value })
    else act.say(reason)
  }
  return {
    heard: {
      fromFiles: (said) => setInto(String(said ?? '')),
      share: (said) => share(said as ChosenFile[]),
    },
    shown: (
      <>
        <FilePicker label={t('write.fromFiles')} kind="file" open={into !== null} onClose={() => setInto(null)} onChoose={({ id }) => void choose(String(id))} />
        {shared.length > 0 ? <Dialog title={t('file.share')} description={t('file.shareAbout')} open onClose={() => share([])}>
          <Stack gap={2}>
            {shared.map(({ id, name }) => <Row key={id} gap={2} wrap><Text>{name}</Text><FileActions node={id} actions={['share']} /></Row>)}
          </Stack>
        </Dialog> : null}
      </>
    ),
  }
}
