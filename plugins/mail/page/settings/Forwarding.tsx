import { Button, Dialog, Form, Row, Section, Spacer, Stack, Switch, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, put, remove, type PostPath } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill } from '../shared/format.ts'
import type { ForwardRow } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

type Asked = { row?: ForwardRow; removing?: boolean }

function AddDialog({ teller, here, onClose }: Pick<TabProps, 'teller' | 'here'> & { onClose: () => void }) {
  const t = useT()
  const [address, setAddress] = useState('')
  const add = async () => {
    if (await teller.run('post', post('/forwards'), { address }, here)) onClose()
  }
  return (
    <Dialog title={t('forward.new')} description={t('forward.new.why')} open onClose={onClose}>
      <Form onSubmit={() => void add()}>
        <TextField label={t('forward.address')} value={address} onChange={setAddress} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={teller.busy || address.trim() === ''}>{t('forward.send')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

function CodeDialog({ row, teller, here, onClose }: Pick<TabProps, 'teller' | 'here'> & { row: ForwardRow; onClose: () => void }) {
  const t = useT()
  const [code, setCode] = useState('')
  const [wrong, setWrong] = useState(false)
  const confirm = async () => {
    const right = await teller.ask<boolean>('post', `/forwards/${row.id}/code` as PostPath, { code })
    if (right === null) return
    setWrong(!right)
    if (!right) return
    onClose()
    teller.say(t('forward.agreed'))
    await teller.reload(here)
  }
  return (
    <Dialog title={t('forward.code.enter')} description={fill(t('forward.code.why'), { address: row.address })} open onClose={onClose}>
      <Form onSubmit={() => void confirm()}>
        <TextField label={t('forward.code')} value={code} maxLength={12} error={wrong ? t('forward.code.wrong') : undefined} onChange={setCode} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={() => void teller.run('post', post('/forwards'), { address: row.address }, here, t('forward.sent'))}>{t('forward.again')}</Button>
          <Button variant="filled" type="submit" disabled={teller.busy || code.trim() === ''}>{t('forward.confirm')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Forwarding({ view, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<Asked | null>(null)
  const close = () => setAsked(null)
  const row = asked?.row
  return (
    <Section title={t('forward.title')} hint={t('forward.why')}>
      <Stack gap={3}>
        {view.forwards.map((one) => (
          <Row key={one.id} gap={3} wrap>
            <Stack gap={0}>
              <Text>{one.address}</Text>
              {one.confirmed ? null : <Text tone="muted" size="small">{t('forward.waits')}</Text>}
            </Stack>
            <Spacer />
            {one.confirmed ? (
              <Switch label={t('forward.everything')} checked={one.everything} onChange={(on) => void teller.run('put', put(`/forwards/${one.id}`), { on }, here)} />
            ) : (
              <Button variant="outlined" onPress={() => setAsked({ row: one })}>{t('forward.code.enter')}</Button>
            )}
            <Button variant="text" onPress={() => setAsked({ row: one, removing: true })}>{t('remove')}</Button>
          </Row>
        ))}
      </Stack>
      <Button variant="outlined" onPress={() => setAsked({})}>{t('forward.new')}</Button>
      {asked && !row ? <AddDialog teller={teller} here={here} onClose={close} /> : null}
      {row && !asked?.removing ? <CodeDialog row={row} teller={teller} here={here} onClose={close} /> : null}
      {row && asked?.removing ? <Confirm title={t('forward.remove')} why={row.address} onClose={close} onYes={() => void teller.run('delete', remove(`/forwards/${row.id}`), {}, here)} /> : null}
    </Section>
  )
}
