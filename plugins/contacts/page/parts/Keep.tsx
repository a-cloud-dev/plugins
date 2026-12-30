import { Button, FileLink, FilePicker, Row, Text, useFormat, useRemember, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'

type Saved = { node: string; name: string; folder: string }

export function Keep({ id, act }: { id: number; act: Act }) {
  const t = useT()
  const { fill } = useFormat()
  const [folder, setFolder] = useRemember('', 'folder')
  const [isPicking, setPicking] = useState(false)
  const [saved, setSaved] = useState<Saved | null>(null)
  const save = async (into: string) => {
    setPicking(false)
    const isDone = await act.tell<Saved>(`/export/${id}/save`, { folder: into }, (made) => {
      setSaved(made)
      return ''
    })
    setFolder(isDone ? into : '')
  }
  return (
    <>
      <Row gap={2} wrap>
        <FileLink label={t('export.download')} file="export" variant="filled" />
        {saved === null ? (
          <Button disabled={act.busy} onPress={() => (folder === '' ? setPicking(true) : void save(folder))}>
            {t('export.save')}
          </Button>
        ) : (
          <Button variant="text" disabled={act.busy} onPress={() => setPicking(true)}>
            {t('export.elsewhere')}
          </Button>
        )}
      </Row>
      {saved === null ? null : (
        <Row gap={2} wrap>
          <Text>{fill('export.saved', { name: saved.name, folder: saved.folder })}</Text>
          <FileLink label={t('export.open')} node={Number(saved.node)} name={saved.name} />
        </Row>
      )}
      <FilePicker label={t('export.where')} kind="folder" write="needed" open={isPicking} onClose={() => setPicking(false)} onChoose={({ id: chosen }) => void save(String(chosen))} />
    </>
  )
}
