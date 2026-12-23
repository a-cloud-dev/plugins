import { Avatar, Button, Dialog, Image, Row, Surface, Text, useState, useT } from '@a-cloud/ui'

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
    <Row gap={3} align="start">
      {stored && photo === null ? <Image file="photo" alt={t('photo')} /> : <Avatar name={name.slice(0, 100) || '?'} />}
      <Button onPress={() => setOpen(true)}>{t(has ? 'photo.change' : 'photo.add')}</Button>
      {has ? (
        <Button variant="text" onPress={() => onChange('')}>
          {t('photo.remove')}
        </Button>
      ) : null}
      {photo ? <Text tone="muted">{t('photo.new')}</Text> : null}
      <Dialog title={t('photo')} open={open} onClose={() => setOpen(false)}>
        <Surface name="photo" label={t('photo')} data={words} height={420} onMessage={take} />
      </Dialog>
    </Row>
  )
}
