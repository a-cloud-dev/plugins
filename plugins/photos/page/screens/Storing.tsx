import { Dialog, FilePicker, ProgressBar, Stack, useCall, useFormat, useState, useT } from '@a-cloud/ui'
import type { Tell } from '../acting.ts'
import { post } from '../generated.ts'
import { fieldsOf, idsOf } from '../picture.ts'

const MOST = 1000

type Props = { album: number; name: string; tell: Tell; onClose: () => void }

export function Storing({ album, name, tell, onClose }: Props) {
  const t = useT()
  const { fill, many } = useFormat()
  const call = useCall()
  const [done, setDone] = useState<number | null>(null)

  const store = async (folder: string) => {
    setDone(0)
    const { data } = await call('post', post('/range'), { lens: 'album', album, someone: null, folder: null, query: '', from: 0, to: MOST })
    const ids = idsOf(data)
    const failed: number[] = []
    let stored = 0
    for (const [index, id] of ids.entries()) {
      const { data: answer, errors } = await call('post', post(`/photos/${id}/store`), { folder })
      if (!answer || Object.keys(errors ?? {}).length > 0) failed.push(id)
      else if (fieldsOf(answer).is_new === true) stored += 1
      setDone((index + 1) / ids.length)
    }
    onClose()
    tell(failed.length > 0 || ids.length === 0 ? fill('store.failed', { n: failed.length }) : many('store.done', stored))
  }
  return done === null ? (
    <FilePicker label={t('album.store')} kind="folder" write="needed" open onClose={onClose} onChoose={({ id }) => void store(String(id))} />
  ) : (
    <Dialog title={fill('store.title', { name })} description={t('store.text')} open onClose={onClose}>
      <Stack gap={3}>
        <ProgressBar label={t('store.progress')} value={done} />
      </Stack>
    </Dialog>
  )
}
