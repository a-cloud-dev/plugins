import { Dialog, FilePicker, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, type Row } from '../generated.ts'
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
      <Dialog title={t('unlock')} open={giving.asks === null} onClose={onClose} confirm={{ label: t('unlock'), disabled: password === '' || browsing.act.busy }} onConfirm={() => void open()}>
        <Stack gap={3}>
          <Text>{t('unlock.text')}</Text>
          <TextField label={t('unlock.password')} value={password} onChange={type} error={isWrong ? t('unlock.wrong') : undefined} secret autoFocus />
        </Stack>
      </Dialog>
      <FilePicker label={t('bind.where')} kind="folder" write="needed" open={giving.asks === 'folder'} onClose={giving.leave} onChoose={({ id }) => void giving.into(String(id))} />
    </>
  )
}
