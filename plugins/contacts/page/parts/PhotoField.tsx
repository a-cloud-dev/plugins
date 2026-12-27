import { Avatar, Button, Dialog, Row, Stack, Surface, useState, useT } from '@a-cloud/ui'
import { Portrait } from './Portrait.tsx'

type Props = { name: string; stored: boolean; photo: string | null; onChange: (photo: string | null) => void }

export function PhotoField({ name, stored, photo, onChange }: Props) {
  const t = useT()
  const [open, setOpen] = useState(false)
  const has = photo === null ? stored : photo !== ''
  const take = ({ type, data }: { type: string; data: unknown }) => {
    if (type === 'photo' && typeof data === 'string') onChange(data)
    if (type === 'photo' || type === 'cancel') setOpen(false)
  }
  const words = Object.fromEntries(['choose', 'drop', 'zoom', 'use', 'cancel', 'move', 'broken', 'other'].map((key) => [key, t(`crop.${key}`)]))
  return (
    <Stack gap={2}>
      {has ? (
        <Portrait label={t('photo')} picture={photo ?? ''} />
      ) : (
        <Row>
          <Avatar name={name.slice(0, 100) || undefined} size="large" />
        </Row>
      )}
      <Row gap={3}>
        <Button onPress={() => setOpen(true)}>{t(has ? 'photo.change' : 'photo.add')}</Button>
        {has ? (
          <Button variant="text" onPress={() => onChange('')}>
            {t('photo.remove')}
          </Button>
        ) : null}
      </Row>
      <Dialog title={t('photo')} open={open} onClose={() => setOpen(false)}>
        <Surface name="photo" label={t('photo')} data={words} height={420} onMessage={take} />
      </Dialog>
    </Stack>
  )
}
