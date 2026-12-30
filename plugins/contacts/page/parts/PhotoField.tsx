import { Avatar, Button, Dialog, FilePicker, Row, Stack, Surface, useState, useT } from '@a-cloud/ui'
import { Portrait } from './Portrait.tsx'

const KINDS = ['image/jpeg', 'image/png', 'image/webp', 'image/gif']

type Props = { name: string; stored: boolean; photo: string | null; picked: string; onPick: (file: string) => Promise<boolean>; onChange: (photo: string | null) => void }

export function PhotoField({ name, stored, photo, picked, onPick, onChange }: Props) {
  const t = useT()
  const [open, setOpen] = useState(false)
  const [isPicking, setPicking] = useState(false)
  const [isFromFiles, setFromFiles] = useState(false)
  const show = (fromFiles: boolean) => {
    setFromFiles(fromFiles)
    setOpen(true)
  }
  const pick = async (file: string) => {
    setPicking(false)
    if (await onPick(file)) show(true)
  }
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
      <Row gap={3} wrap>
        <Button onPress={() => show(false)}>{t(has ? 'photo.change' : 'photo.add')}</Button>
        <Button onPress={() => setPicking(true)}>{t('photo.files')}</Button>
        {has ? (
          <Button variant="text" onPress={() => onChange('')}>
            {t('photo.remove')}
          </Button>
        ) : null}
      </Row>
      <FilePicker label={t('photo.files')} kind="file" accept={KINDS} open={isPicking} onClose={() => setPicking(false)} onChoose={({ id }) => void pick(String(id))} />
      <Dialog title={t('photo')} open={open} onClose={() => setOpen(false)}>
        <Surface name="photo" label={t('photo')} data={words} height={420} files={isFromFiles && picked !== '' ? { photo: 'picked' } : undefined} onMessage={take} />
      </Dialog>
    </Stack>
  )
}
