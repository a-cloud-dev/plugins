import { FilePicker, useState, useT, type Json } from '@a-cloud/ui'
import type { ReactNode } from 'react'
import { post } from '../generated.ts'
import { Sharing } from '../files/Sharing.tsx'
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
        {shared.length > 0 ? <Sharing files={shared} onClose={() => share([])} /> : null}
      </>
    ),
  }
}
