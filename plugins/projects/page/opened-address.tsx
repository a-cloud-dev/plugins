import { Button, Callout, Dialog, Properties, Property, Stack, Text } from '@a-cloud/ui'
import { useText } from './model.ts'

export type Opening = { url: string; secret: string }

export function OpenedAddress({ title, steps, opened, onClose }: { title: string; steps: string; opened: Opening; onClose: () => void }) {
  const t = useText()
  return (
    <Dialog title={title} open onClose={onClose}>
      <Stack gap={4}>
        <Text>{steps}</Text>
        <Properties label={title}>
          <Property label={t('prj.code.address')} copy={opened.url}><Text>{opened.url}</Text></Property>
          <Property label={t('prj.code.secret')} copy={opened.secret}><Text>{opened.secret}</Text></Property>
        </Properties>
        <Callout>{t('prj.code.once')}</Callout>
        <Button variant="filled" onPress={onClose}>{t('prj.code.finished')}</Button>
      </Stack>
    </Dialog>
  )
}
