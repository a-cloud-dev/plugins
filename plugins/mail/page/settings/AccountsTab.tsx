import { Button, Form, Menu, Row, Section, Spacer, Stack, Surface, Text, TextField, useNarrow, useState, useSurface, useT } from '@a-cloud/ui'
import type { Key, KeyData } from '../../surface/key/types.ts'
import { post, remove } from '../generated.ts'
import { NameDialog } from '../parts/NameDialog.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import { addressTitle, boxTitle, fill, many, short, type Texts } from '../shared/format.ts'
import { boxPath } from '../shared/paths.ts'
import type { AccountRow } from '../shared/types.ts'
import { useGoing } from '../shared/visit.ts'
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

function goesTo(t: Texts, { state, is_fixed, server, outlet }: AccountRow): string {
  if (state === 'unfound') return t('box.goes.both')
  if (!is_fixed) return fill(t('box.goes.open'), { server })
  return fill(t('box.goes'), { servers: [...new Set([server, outlet])].join(', ') })
}

function EnterKey({ row, teller, here, onDone }: Pick<TabProps, 'teller' | 'here'> & { row: AccountRow; onDone: () => void }) {
  const t = useT()
  const surface = useSurface()
  const enter = async ({ password, server, login, outlet }: Key) => {
    if (await teller.run('post', post(`/mailboxes/${row.id}/password`), { password, server, login, outlet }, here)) onDone()
  }
  const isUnfound = row.state === 'unfound'
  const data: KeyData = {
    words: { enter: t('box.enter'), connect: t('box.connect'), password: t('box.password'), server: t('box.server'), login: t('box.login'), outlet: t('box.outlet') },
    title: addressTitle(row.address),
    trouble: row.trouble === 'refused' ? troubleOf(t, row) : '',
    isUnfound,
    isOpen: !row.is_fixed,
    why: goesTo(t, row),
    server: row.server,
    login: row.login,
    outlet: row.outlet,
  }
  return <Surface name="key" label={t('box.enter')} surface={surface} data={data} height="content" onMessage={({ data: sent }) => void enter(sent as Key)} />
}

type What = 'name' | 'part' | 'key'
type Ask = (row: AccountRow, what: What) => void

function Doings({ row, onAsk }: { row: AccountRow; onAsk: Ask }) {
  const t = useT()
  const narrow = useNarrow()
  const visit = useGoing()
  if (row.state !== 'on') return <Button variant="text" onPress={() => onAsk(row, 'part')}>{t('cancel')}</Button>
  const open = { id: 'open', label: t('box.open'), icon: 'inbox' as const }
  const others = [{ id: 'name', label: t('box.name'), icon: 'edit' as const }, { id: 'key', label: t('box.key'), icon: 'lock' as const }, { id: 'part', label: t('box.part'), icon: 'trash' as const }]
  return (
    <>
      {narrow ? null : <Button variant="outlined" to={boxPath(String(row.id))}>{t('box.open')}</Button>}
      <Menu label={t('more')} icon="more" items={narrow ? [open, ...others] : others} onChoose={(id) => (id === 'open' ? void visit('get', boxPath(String(row.id))) : onAsk(row, id as What))} />
    </>
  )
}

function Account({ row, teller, here, onAsk }: Pick<TabProps, 'teller' | 'here'> & { row: AccountRow; onAsk: Ask }) {
  const t = useT()
  const trouble = troubleOf(t, row)
  const state = stateOf(t, row)
  const [isAsked, setAsked] = useState(false)
  const canEnter = isAsked || (row.trouble !== 'microsoft' && !WAITING.includes(row.state) && (row.state !== 'on' || row.trouble === 'refused'))
  return (
    <Stack gap={2}>
      <Row gap={3}>
        <Stack gap={0}>
          <Text>{boxTitle(row)}</Text>
          {row.name === '' ? null : <Text tone="muted" size="small">{addressTitle(row.address)}</Text>}
          {state === '' ? null : <Text tone="muted" size="small">{state}</Text>}
          {trouble === '' ? null : <Text tone="danger" size="small">{trouble}</Text>}
        </Stack>
        <Spacer />
        <Doings row={row} onAsk={(one, what) => (what === 'key' ? setAsked(true) : onAsk(one, what))} />
      </Row>
      {canEnter ? (
        <>
          {row.state === 'unfound' ? null : <Text>{row.hint?.text ?? t('box.usual')}</Text>}
          {row.hint?.link ? <Row><Button variant="text" to={row.hint.link}>{t('box.way')}</Button></Row> : null}
          <EnterKey row={row} teller={teller} here={here} onDone={() => setAsked(false)} />
        </>
      ) : null}
    </Stack>
  )
}

function Further({ teller, here }: Pick<TabProps, 'teller' | 'here'>) {
  const t = useT()
  const [address, setAddress] = useState('')
  const start = async () => {
    if (address.trim() !== '' && (await teller.run('post', post('/mailboxes'), { address: address.trim() }, here))) setAddress('')
  }
  return (
    <Section title={t('box.new')} hint={t('box.new.why')}>
      <Form onSubmit={() => void start()}>
        <TextField label={t('box.address')} value={address} maxLength={LONGEST} placeholder="name@web.de" onChange={setAddress} />
        <Button variant="filled" type="submit" disabled={address.trim() === '' || teller.busy}>{t('box.next')}</Button>
      </Form>
    </Section>
  )
}

export function AccountsTab({ view: { accounts }, teller, here }: TabProps) {
  const t = useT()
  const [wanted, setWanted] = useState(-1)
  const [asked, setAsked] = useState<{ row: AccountRow; what: What } | null>(null)
  const part = (row: AccountRow) => void teller.run('delete', remove(`/mailboxes/${row.id}`), {}, here)
  const isSettled = accounts.every((row) => row.state === 'on')
  const isWanted = accounts.length === 0 || wanted === accounts.length
  return (
    <>
      {accounts.length === 0 ? null : (
        <Section title={t('tab.accounts')} hint={t('box.stays')}>
          <Stack gap={6}>
            {accounts.map((row) => <Account key={row.id} row={row} teller={teller} here={here} onAsk={(one, what) => (one.state === 'on' ? setAsked({ row: one, what }) : part(one))} />)}
            {isSettled && !isWanted ? <Row><Button variant="outlined" onPress={() => setWanted(accounts.length)}>{t('box.another')}</Button></Row> : null}
          </Stack>
        </Section>
      )}
      {isSettled && isWanted ? <Further teller={teller} here={here} /> : null}
      {asked?.what === 'name' ? <NameDialog row={asked.row} teller={teller} here={here} onClose={() => setAsked(null)} /> : null}
      {asked?.what === 'part' ? <Confirm title={fill(t('box.part.ask'), { address: addressTitle(asked.row.address) })} why={t('box.part.why')} yes={t('box.part')} onClose={() => setAsked(null)} onYes={() => part(asked.row)} /> : null}
    </>
  )
}
