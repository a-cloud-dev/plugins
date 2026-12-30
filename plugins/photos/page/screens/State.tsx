import { Button, Dialog, Stack, Text, useFormat, useState, useT } from '@a-cloud/ui'
import type { Work } from '../generated.ts'

export function State({ work }: { work: Work }) {
  const t = useT()
  const { count, fill, many } = useFormat()
  const [isOpen, setOpen] = useState(false)
  const [waiting, odd] = [Number(work.waiting), Number(work.odd)]
  if (!work.looking && waiting === 0 && odd === 0) return null
  const short = waiting > 0 ? fill('reading', { n: count(waiting) }) : work.looking ? t('looking') : many('odd', odd)
  return (
    <>
      <Button variant="text" onPress={() => setOpen(true)}>{short}</Button>
      <Dialog title={t('state.title')} open={isOpen} onClose={() => setOpen(false)}>
        <Stack gap={2}>
          {work.looking ? <Text>{t('state.looking')}</Text> : null}
          {waiting > 0 ? <Text>{many('state.waiting', waiting)}</Text> : null}
          {odd > 0 ? <Text>{many('state.odd', odd)}</Text> : null}
        </Stack>
      </Dialog>
    </>
  )
}
