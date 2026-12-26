import { Button, Dialog, FileField, Row, Select, Stack, TextField, ToggleChip, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import { COVERS } from '../shared/look.ts'
import type { Attachment, PageInfo } from '../shared/types.ts'

const EMOJIS = ['📄', '📘', '📌', '✅', '🎯', '💡', '🚀', '🛠️', '📅', '👥', '📊', '🔒', '🏠', '⚓', '🌱', '❓']

export function Look({ page, home, attachments, act, onClose }: { page: PageInfo; home: boolean; attachments: Attachment[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [emoji, setEmoji] = useState(page.emoji)
  const [cover, setCover] = useState(page.cover)
  const pictures = attachments.filter((one) => one.picture)
  const options = [
    ...(home ? [{ value: '', label: t('cover.space') }] : []),
    { value: home ? 'none' : '', label: t('cover.none') },
    ...COVERS.map((value) => ({ value, label: t(`cover.${value}`) })),
    ...pictures.map((one) => ({ value: `attachment:${one.id}`, label: fill(t('cover.picture'), { name: one.name }) })),
  ]
  const save = async () => {
    if (await act.run('put', `/pages/${page.id}/look`, { emoji: emoji.trim(), cover })) onClose()
  }
  const upload = async (files: readonly { id: string }[]) => {
    const [file] = files
    if (file && (await act.run('post', `/pages/${page.id}/cover`, {}, '', { files: [file.id] }))) onClose()
  }
  return (
    <Dialog title={t('look.title')} open onClose={onClose}>
      <Stack gap={3}>
        <Row gap={1} wrap>
          {EMOJIS.map((one) => (
            <ToggleChip key={one} label={one} pressed={one === emoji} onChange={(on) => setEmoji(on ? one : '')} />
          ))}
        </Row>
        <TextField label={t('emoji.pick')} hint={t('emoji.hint')} value={emoji} maxLength={16} onChange={setEmoji} />
        <Select label={t('look.cover')} value={cover} onChange={setCover} options={options} />
        <FileField label={t('cover.upload')} accept="image/*" onChange={(files) => void upload(files)} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy} onPress={() => void save()}>
            {t('save')}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
