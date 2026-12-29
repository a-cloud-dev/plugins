import { Button, Checkbox, Dialog, Row, Select, Stack, Text, TextField, useFormat, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { named } from '../shared/format.ts'
import type { Several } from '../shared/several.ts'
import type { FoundPage, Space } from '../shared/types.ts'
import { PagePicker } from './PagePicker.tsx'

type Props = { kind: 'move' | 'copy'; page: number; post?: boolean; several?: Several & { count: number }; space: Space; spaces: Space[]; act: Act; onClose: () => void }

export function Relocate({ kind, page, post = false, several, space, spaces, act, onClose }: Props) {
  const t = useT()
  const { fill } = useFormat()
  const [target, setTarget] = useState(space.id)
  const [parent, setParent] = useState<FoundPage | null>(null)
  const [children, setChildren] = useState(true)
  const [names, setNames] = useState({ start: '', find: '', with: '' })
  const [failure, setFailure] = useState('')
  const goal = spaces.find((one) => one.id === target) ?? space
  const whole = kind === 'copy' && !post
  const field = (name: keyof typeof names) => ({ label: t(`copy.${name}`), value: names[name], maxLength: 100, onChange: (value: string) => setNames({ ...names, [name]: value }) })
  const wrong = several ? several.failure : failure === '' ? '' : act.message || failure
  const send = async () => {
    const at = parent ? { space: parent.space_id, parent: parent.id } : { space: goal.id }
    if (several) return void several.change({ action: 'move', ...at })
    const done = await act.run('post', `/pages/${page}/${kind}`, kind === 'copy' ? { ...at, children, ...(whole && children ? names : {}) } : at)
    if (!done) return setFailure(t('move.failed'))
    onClose()
  }
  return (
    <Dialog title={several && several.count > 1 ? fill('several.move', { n: several.count }) : t(post ? `blog.${kind}.title` : `${kind}.title`)} description={post && kind === 'move' ? undefined : t(post ? 'blog.copy' : 'move.body')} open onClose={onClose}>
      <Stack gap={3}>
        {post && kind === 'move' ? null : <PagePicker label={t('move.search')} near={target} moving={kind === 'move' && !several ? page : null} selected={parent?.id} onPick={(picked) => setParent(picked.id === parent?.id ? null : picked)} />}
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
        <Text>{parent ? fill('move.under', { title: parent.title || t('untitled') }) : fill(post ? 'blog.top' : 'move.top', { space: goal.name })}</Text>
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
        {wrong === '' ? null : <Text tone="danger">{wrong}</Text>}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" disabled={act.busy || several?.busy} onPress={() => void send()}>
            {several ? t('several.go') : t(`page.${kind}`)}
          </Button>
        </Row>
      </Stack>
    </Dialog>
  )
}
