import { Dialog, FileActions, FilePicker, List, ListItem, Row, Stack, Text, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { ChosenFile } from '../shared/types.ts'

type Props = { open: boolean; teller: Teller; onCopy: (id: number) => void; onLink: (file: ChosenFile) => void; onClose: () => void }

export function FromFiles({ open, teller, onCopy, onLink, onClose }: Props) {
  const t = useT()
  const [chosen, setChosen] = useState<ChosenFile | null>(null)
  const choose = async (id: number) => {
    onClose()
    const file = await teller.ask<ChosenFile>('post', post('/files/chosen'), { id: String(id) })
    if (file?.way === '') return onCopy(id)
    setChosen(file)
  }
  const end = (act: (file: ChosenFile) => void) => () => {
    if (chosen) act(chosen)
    setChosen(null)
  }
  return (
    <>
      <FilePicker label={t('file.drive')} open={open} kind="file" onChoose={({ id }) => void choose(id)} onClose={onClose} />
      {chosen ? (
        <Dialog title={fill(t('attach.how'), { name: chosen.name })} open onClose={() => setChosen(null)}>
          <Stack gap={4}>
            <List label={t('file.drive')}>
              <ListItem title={t('attach.link')} description={t('attach.link.why')} onPress={end(onLink)} />
              <ListItem title={t('attach.copy')} description={t('attach.copy.why')} onPress={end(({ id }) => onCopy(Number(id)))} />
            </List>
            <Row gap={2} wrap>
              <Text tone="muted" size="small">{t('attach.share')}</Text>
              <FileActions node={chosen.id} actions={['share']} />
            </Row>
          </Stack>
        </Dialog>
      ) : null}
    </>
  )
}
