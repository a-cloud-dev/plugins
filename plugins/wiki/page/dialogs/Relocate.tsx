import { Button, Checkbox, Dialog, Row, Select, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill, named } from '../shared/format.ts'
import type { FoundPage, Space } from '../shared/types.ts'
import { PagePicker } from './PagePicker.tsx'

type Props = { kind: 'move' | 'copy'; page: number; post?: boolean; space: Space; spaces: Space[]; act: Act; onClose: () => void }

export function Relocate({ kind, page, post = false, space, spaces, act, onClose }: Props) {
  const t = useT()
  const [target, setTarget] = useState(space.id)
  const [parent, setParent] = useState<FoundPage | null>(null)
  const [children, setChildren] = useState(true)
  const [names, setNames] = useState({ start: '', find: '', with: '' })
  const [failure, setFailure] = useState('')
  const goal = spaces.find((one) => one.id === target) ?? space
  const whole = kind === 'copy' && !post
  const field = (name: keyof typeof names) => ({ label: t(`copy.${name}`), value: names[name], maxLength: 100, onChange: (value: string) => setNames({ ...names, [name]: value }) })
  const send = async () => {
    const at = parent ? { space: parent.space_id, parent: parent.id } : { space: goal.id }
    const done = await act.run('post', `/pages/${page}/${kind}`, kind === 'copy' ? { ...at, children, ...(whole && children ? names : {}) } : at)
    if (done) onClose()
    else setFailure(t('move.failed'))
  }
  return (
    <Dialog title={t(post ? `blog.${kind}.title` : `${kind}.title`)} description={post && kind === 'move' ? undefined : t(post ? 'blog.copy' : 'move.body')} open onClose={onClose}>
      <Stack gap={3}>
        {post && kind === 'move' ? null : <PagePicker label={t('move.search')} near={target} moving={kind === 'move' ? page : null} selected={parent?.id} onPick={(picked) => setParent(picked.id === parent?.id ? null : picked)} />}
        <Select
          label={t(post ? 'blog.space' : 'move.space')}
          search
          value={String(target)}
          onChange={(value) => {
            setTarget(Number(value))
            setParent(null)
          }}
          options={spaces.map((one) => ({ value: String(one.id), label: named(one.emoji, one.name) }))}
        />
        <Text>{parent ? fill(t('move.under'), { title: parent.title || t('untitled') }) : fill(t(post ? 'blog.top' : 'move.top'), { space: goal.name })}</Text>
        {whole ? <Checkbox label={t('copy.children')} checked={children} onChange={setChildren} /> : null}
        {whole && children ? (
          <Stack gap={2}>
            <TextField {...field('start')} />
            <Stack columns={2} gap={2}>
              <TextField {...field('find')} />
              <TextField {...field('with')} />
            </Stack>
          </Stack>
        ) : null}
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
