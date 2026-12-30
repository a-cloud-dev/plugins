import { Button, Dialog, Properties, Property, Stack, Text, useState, useT } from '@a-cloud/ui'

const HINTS = ['or', 'not', 'phrase', 'group', 'sender', 'date', 'amount', 'empty', 'own'] as const

export function HintsDialog({ open, onClose }: { open: boolean; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('hints')} open={open} onClose={onClose}>
      <Stack gap={3}>
        <Text>{t('hints.text')}</Text>
        <Properties>
          {HINTS.map((one) => <Property key={one} label={t(`hint.${one}`)}>{t(`hint.${one}.text`)}</Property>)}
        </Properties>
        <Text tone="muted">{t('hints.fields')}</Text>
      </Stack>
    </Dialog>
  )
}

export function Hints() {
  const t = useT()
  const [isOpen, setOpen] = useState(false)
  return (
    <>
      <Button onPress={() => setOpen(true)}>{t('hints')}</Button>
      <HintsDialog open={isOpen} onClose={() => setOpen(false)} />
    </>
  )
}
