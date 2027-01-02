import { Dialog, FilePicker, Stack, Text, useFormat, useT } from '@a-cloud/ui'
import type { useGiving } from './useGiving.ts'

export function Giving({ giving }: { giving: ReturnType<typeof useGiving> }) {
  const t = useT()
  const { fill } = useFormat()
  const { loss } = giving
  return (
    <>
      <Dialog title={t('bind.loses')} open={loss !== null} onClose={giving.leave} confirm={{ label: t('bind.loses.yes'), danger: true }} onConfirm={() => void giving.anyway()}>
        <Stack gap={3}>
          {loss?.signature ? <Text>{t('bind.loses.signature')}</Text> : null}
          {loss && loss.files.length > 0 ? <Text>{fill('bind.loses.files', { names: loss.files.map((name) => name || t('bind.loses.unnamed')).join(', ') })}</Text> : null}
          {loss?.bookmarks ? <Text>{t('bind.loses.bookmarks')}</Text> : null}
        </Stack>
      </Dialog>
      <FilePicker label={t('bind.where')} kind="folder" write="needed" open={giving.asksFolder} onClose={giving.leave} onChoose={({ id }) => void giving.into(String(id))} />
    </>
  )
}
