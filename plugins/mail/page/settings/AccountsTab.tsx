import { Button, Form, Row, Section, Spacer, Stack, Surface, Text, TextField, useState, useSurface, useT } from '@a-cloud/ui'
import type { Key, KeyData } from '../../surface/key/types.ts'
import { post, remove } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { addressTitle, fill, many, short, type Texts } from '../shared/format.ts'
import { boxPath } from '../shared/paths.ts'
import type { AccountRow } from '../shared/types.ts'
import type { TabProps } from './tab.ts'

const WAITING = ['looking', 'checking']
const LONGEST = 320

function troubleOf(t: Texts, { address, state, trouble }: AccountRow): string {
  if (trouble === '') return state === 'unfound' ? t('box.unfound') : ''
  if (trouble === 'refused') return fill(t(state === 'on' ? 'box.refused' : 'box.wrong'), { address: addressTitle(address) })
  if (trouble === 'microsoft') return t('box.microsoft')
  return t(trouble === 'unsuited' ? 'box.unsuited' : 'box.unreachable')
}

function stateOf(t: Texts, row: AccountRow): string {
  if (row.state === 'looking') return t('box.looking')
  if (row.state === 'checking') return t('box.checking')
  if (row.state !== 'on') return ''
  if (!row.copied) return row.count === 0 ? t('box.beginning') : many(t, 'box.copying', row.count)
  const parts = [many(t, 'messages', row.count)]
  if (row.skipped > 0) parts.push(many(t, 'box.skipped', row.skipped))
  if (row.fetched_at) parts.push(fill(t('box.fetched'), { when: short(t, row.fetched_at) }))
  return parts.join(' · ')
}

function EnterKey({ row, teller, here }: Pick<TabProps, 'teller' | 'here'> & { row: AccountRow }) {
  const t = useT()
  const surface = useSurface()
  const enter = ({ password, server, login }: Key) => void teller.run('post', post(`/mailboxes/${row.id}/password`), { password, server, login }, here)
  const data: KeyData = {
    words: { enter: t('box.enter'), connect: t('box.connect'), password: t('box.password'), server: t('box.server'), login: t('box.login') },
    title: addressTitle(row.address),
    trouble: row.trouble === 'refused' ? troubleOf(t, row) : '',
    isUnfound: row.state === 'unfound',
    server: row.server,
    login: row.login,
  }
  return <Surface name="key" label={t('box.enter')} surface={surface} data={data} height="content" onMessage={({ data: sent }) => enter(sent as Key)} />
}

function Account({ row, teller, here, onPart }: Pick<TabProps, 'teller' | 'here'> & { row: AccountRow; onPart: () => void }) {
  const t = useT()
  const trouble = troubleOf(t, row)
  const state = stateOf(t, row)
  const isOn = row.state === 'on'
  const canEnter = row.trouble !== 'microsoft' && !WAITING.includes(row.state) && (!isOn || row.trouble === 'refused')
  return (
    <Stack gap={2}>
      <Row gap={3} wrap>
        <Stack gap={0}>
          <Text>{addressTitle(row.address)}</Text>
          {state === '' ? null : <Text tone="muted" size="small">{state}</Text>}
          {trouble === '' ? null : <Text tone="danger" size="small">{trouble}</Text>}
        </Stack>
        <Spacer />
        {isOn ? <Button variant="outlined" to={boxPath(row.id)}>{t('box.open')}</Button> : null}
        <Button variant="text" onPress={onPart}>{t(isOn ? 'box.part' : 'cancel')}</Button>
      </Row>
      {canEnter ? (
        <>
          {row.state === 'unfound' ? null : <Text>{row.hint?.text ?? t('box.usual')}</Text>}
          {row.hint?.link ? <Row><Button variant="text" to={row.hint.link}>{t('box.way')}</Button></Row> : null}
          <EnterKey row={row} teller={teller} here={here} />
        </>
      ) : null}
    </Stack>
  )
}

export function AccountsTab({ view, teller, here }: TabProps) {
  const t = useT()
  const [address, setAddress] = useState('')
  const [asked, setAsked] = useState<AccountRow | null>(null)
  const part = (row: AccountRow) => void teller.run('delete', remove(`/mailboxes/${row.id}`), {}, here)
  const start = async () => {
    if (address.trim() !== '' && (await teller.run('post', post('/mailboxes'), { address: address.trim() }, here))) setAddress('')
  }
  return (
    <>
      {view.accounts.length === 0 ? null : (
        <Section title={t('tab.accounts')} hint={t('box.stays')}>
          <Stack gap={6}>
            {view.accounts.map((row) => <Account key={row.id} row={row} teller={teller} here={here} onPart={() => (row.state === 'on' ? setAsked(row) : part(row))} />)}
          </Stack>
        </Section>
      )}
      {view.frame.may_connect ? (
        <Section title={t('box.new')} hint={t('box.new.why')}>
          <Form onSubmit={() => void start()}>
            <TextField label={t('box.address')} value={address} maxLength={LONGEST} placeholder="name@web.de" onChange={setAddress} />
            <Button variant="filled" type="submit" disabled={address.trim() === '' || teller.busy}>{t('box.next')}</Button>
          </Form>
        </Section>
      ) : null}
      {asked ? <Confirm title={fill(t('box.part.ask'), { address: addressTitle(asked.address) })} why={t('box.part.why')} yes={t('box.part')} onClose={() => setAsked(null)} onYes={() => part(asked)} /> : null}
    </>
  )
}
