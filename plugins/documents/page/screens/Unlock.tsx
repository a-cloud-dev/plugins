import { Dialog, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, type Row } from '../generated.ts'
import { Giving } from './Giving.tsx'
import { useGiving } from './useGiving.ts'
import type { Browsing } from './useShelf.ts'

export function Unlock({ row, browsing, onDone, onClose }: { row: Row; browsing: Browsing; onDone: () => void; onClose: () => void }) {
  const t = useT()
  const [password, setPassword] = useState('')
  const [isWrong, setWrong] = useState(false)
  const giving = useGiving(browsing.act, post(`/documents/${row.id}/unlocked`), onDone)
  const open = async () => {
    const outcome = await giving.give({ version: row.version, password })
    setWrong(outcome === 'locked')
  }
  const type = (next: string) => {
    setPassword(next)
    setWrong(false)
  }
  return (
    <>
      <Dialog title={t('unlock')} open={giving.loss === null && !giving.asksFolder} onClose={onClose} confirm={{ label: t('unlock'), disabled: password === '' || browsing.act.busy }} onConfirm={() => void open()}>
        <Stack gap={3}>
          <Text>{t('unlock.text')}</Text>
          <TextField label={t('unlock.password')} value={password} onChange={type} error={isWrong ? t('unlock.wrong') : undefined} secret autoFocus />
        </Stack>
      </Dialog>
      <Giving giving={giving} />
    </>
  )
}
