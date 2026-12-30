import { Button, Dialog, FilePicker, List, ListItem, Stack, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post, type Place } from '../generated.ts'

type Props = { files: readonly string[]; sources: readonly Place[]; tell: Tell; onClose: () => void }

export const recentFirst = (sources: readonly Place[]): Place[] =>
  sources.filter(({ writable }) => writable).sort((one, other) => Number(other.recent) - Number(one.recent))

export function Bring({ files, sources, tell, onClose }: Props) {
  const t = useT()
  const { many } = useFormat()
  const visit = useVisit()
  const places = recentFirst(sources)
  const [isPicking, setPicking] = useState(places.length === 0)

  const bring = async (folder: string) => {
    onClose()
    const { errors } = (await visit('post', post('/pictures'), { folder }, { files: [...files] })) ?? {}
    tell(Object.keys(errors ?? {}).length > 0 ? t('bring.failed') : many('bring.done', files.length))
  }
  return (
    <>
      <Dialog title={many('bring.title', files.length)} description={t('bring.text')} open={!isPicking} onClose={onClose}>
        <Stack gap={3}>
          <List label={t('folders')}>
            {places.map(({ id, name, folder }) => (
              <ListItem key={String(id)} title={name} leading={[{ kind: 'icon', icon: 'folder', label: t('folder') }]} onPress={() => void bring(folder)} />
            ))}
          </List>
          <Button variant="outlined" onPress={() => setPicking(true)}>{t('bring.other')}</Button>
        </Stack>
      </Dialog>
      <FilePicker label={t('bring.other')} kind="folder" write="needed" open={isPicking} onClose={() => (places.length === 0 ? onClose() : setPicking(false))} onChoose={({ id }) => void bring(String(id))} />
    </>
  )
}
