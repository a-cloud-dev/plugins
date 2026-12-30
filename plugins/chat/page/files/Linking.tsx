import { Button, Dialog, FileActions, FilePicker, Row, Text, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Act } from '../shared/act.ts'
import type { ChosenFile } from '../shared/carried.ts'

export type Linked = { nodes: string[]; copies: string[] }

export function Linking({ act, onAdd }: { act: Act; onAdd: (linked: Linked) => Promise<void> }) {
  const t = useT()
  const [isPicking, setPicking] = useState(false)
  const [chosen, setChosen] = useState<ChosenFile | null>(null)
  const choose = async (id: string) => {
    setPicking(false)
    const { ok, value, reason } = await act.ask<ChosenFile>(post('/files/chosen'), { id })
    if (ok && value) setChosen(value)
    else act.say(reason)
  }
  const add = (linked: Linked) => {
    setChosen(null)
    void onAdd(linked)
  }
  return (
    <>
      <Button onPress={() => setPicking(true)}>{t('write.fromFiles')}</Button>
      <FilePicker label={t('write.fromFiles')} kind="file" open={isPicking} onClose={() => setPicking(false)} onChoose={({ id }) => void choose(String(id))} />
      {chosen ? (
        <Dialog title={chosen.name} open onClose={() => setChosen(null)}>
          <Row gap={2} wrap><Text tone="muted">{t('write.linked')}</Text><FileActions node={chosen.id} actions={['share']} /></Row>
          <Row align="end" gap={2} wrap>
            <Button onPress={() => add({ nodes: [], copies: [chosen.id] })}>{t('write.asCopy')}</Button>
            <Button variant="filled" onPress={() => add({ nodes: [chosen.id], copies: [] })}>{t('files.add')}</Button>
          </Row>
        </Dialog>
      ) : null}
    </>
  )
}
