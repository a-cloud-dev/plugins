import { Button, Callout, Dialog, Row, Stack, Text, useRef, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch } from './generated.ts'
import { both, isOverwriting } from './meanwhile.ts'
import { useText } from './model.ts'
import { Rich } from './rich.tsx'
import type { Doc, PanelData } from './types.ts'

type Kept = { doc: Doc | null }

export function Description({ data, back }: { data: PanelData; back: string }) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, project } = data
  const known = useRef(detail.description)
  const [mine, setMine] = useState<Kept | null>(null)
  const keep = async (description: Doc | null) => {
    setMine(null)
    const before = known.current
    known.current = description
    const isSaved = await act('patch', patch(`/issues/${detail.issue.id}`), { patch: { description }, back })
    if (!isSaved) known.current = before
    return isSaved
  }
  const save = (description: Doc | null) => {
    if (!isOverwriting(description, known.current, detail.description)) return keep(description)
    setMine({ doc: description })
  }
  const leave = () => {
    known.current = detail.description
    setMine(null)
  }
  if (detail.description === null && !detail.mayEdit) return null
  const shown = (label: string, doc: Doc | null) => (
    <Stack gap={1}>
      <Text tone="muted">{label}</Text>
      {doc === null ? <Text>{t('prj.meanwhile.none')}</Text> : <Rich label={label} value={doc} projectKey={project.key} />}
    </Stack>
  )
  return (
    <Stack gap={1}>
      <Text tone="muted">{t('prj.description')}</Text>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      <Rich label={t('prj.description')} placeholder={t('prj.description.empty')} value={detail.description} projectKey={project.key} onSave={detail.mayEdit ? save : undefined} />
      {mine === null ? null : (
        <Dialog title={t('prj.meanwhile.title')} description={t('prj.meanwhile.body')} open onClose={leave}>
          {shown(t('prj.meanwhile.mine'), mine.doc)}
          {shown(t('prj.meanwhile.theirs'), detail.description)}
          <Row gap={2} align="end" wrap>
            <Button variant="text" onPress={leave}>{t('prj.meanwhile.keepTheirs')}</Button>
            <Button variant="outlined" onPress={() => void keep(mine.doc)}>{t('prj.meanwhile.keepMine')}</Button>
            <Button variant="filled" onPress={() => void keep(both(mine.doc, detail.description))}>{t('prj.meanwhile.keepBoth')}</Button>
          </Row>
        </Dialog>
      )}
    </Stack>
  )
}
