import { Button, Checkbox, Dialog, Row, Select, Stack, Text, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, named } from '../shared/format.ts'
import type { FoundPage, Space } from '../shared/types.ts'
import { PagePicker } from './PagePicker.tsx'

type Props = { kind: 'move' | 'copy'; page: number; space: Space; spaces: Space[]; act: Act; onClose: () => void }

export function Relocate({ kind, page, space, spaces, act, onClose }: Props) {
  const t = useT()
  const [target, setTarget] = useState(space.id)
  const [parent, setParent] = useState<FoundPage | null>(null)
  const [children, setChildren] = useState(true)
  const [failure, setFailure] = useState('')
  const goal = spaces.find((one) => one.id === target) ?? space
  const send = async () => {
    const at = parent ? { space: parent.space_id, parent: parent.id } : { space: goal.id }
    const done = await act.run('post', `/pages/${page}/${kind}`, kind === 'copy' ? { ...at, children } : at, t(`${kind}.done`))
    if (done) onClose()
    else setFailure(t('move.failed'))
  }
  return (
    <Dialog title={t(`${kind}.title`)} description={t('move.body')} open onClose={onClose}>
      <Stack gap={3}>
        <PagePicker label={t('move.search')} without={kind === 'move' ? page : undefined} selected={parent?.id} onPick={setParent} />
        <Select
          label={t('move.space')}
          search
          value={String(target)}
          onChange={(value) => {
            setTarget(Number(value))
            setParent(null)
          }}
          options={spaces.map((one) => ({ value: String(one.id), label: named(one.emoji, one.name) }))}
        />
        <Text>{parent ? fill(t('move.under'), { title: parent.title || t('untitled') }) : fill(t('move.top'), { space: goal.name })}</Text>
        {kind === 'copy' ? <Checkbox label={t('copy.children')} checked={children} onChange={setChildren} /> : null}
        {failure === '' ? null : <Text tone="danger">{failure}</Text>}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy} onPress={() => void send()}>
            {t(`page.${kind}`)}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
