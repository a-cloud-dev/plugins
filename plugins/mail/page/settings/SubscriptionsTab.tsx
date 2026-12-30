import { Avatar, Button, Menu, Row, Section, Spacer, Stack, Text, useNarrow, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { addressTitle, fill, isByMail, leaveSaid, leaveWhy, many, short } from '../shared/format.ts'
import { mailPath } from '../shared/paths.ts'
import { nameOf } from '../shared/people.ts'
import type { SubscriptionRow } from '../shared/types.ts'
import type { TabProps } from './tab.ts'
import { useGoing } from '../shared/visit.ts'

const LONGEST_LINK = 2000

function Way({ one, onAsk }: { one: SubscriptionRow; onAsk: () => void }) {
  const t = useT()
  if (one.left === 'waiting' || (one.left === 'done' && !one.ignored)) return <Button variant="text" disabled>{leaveSaid(t, one.link, one.left)}</Button>
  if (one.at_once && (one.left === '' || isByMail(one.link))) return <Button variant="outlined" onPress={onAsk}>{t('subs.leave')}</Button>
  if (one.link.length > LONGEST_LINK) return null
  return <Button variant="outlined" to={one.link}>{t('leave.failed')}</Button>
}

export function SubscriptionsTab({ view, teller, here }: TabProps) {
  const t = useT()
  const visit = useGoing()
  const narrow = useNarrow()
  const [asked, setAsked] = useState<SubscriptionRow | null>(null)
  if (view.subscriptions.length === 0) return <Section title={t('tab.subscriptions')} hint={t('subs.none.body')}><Text tone="muted">{t('subs.none')}</Text></Section>
  return (
    <Section title={t('tab.subscriptions')}>
      <Stack gap={3}>
        <Text tone="muted" size="small">{t('subs.note')}</Text>
        {view.subscriptions.map((one) => (
          <Row key={one.address} gap={3}>
            <Avatar name={nameOf(one)} />
            <Stack gap={0}>
              <Text>{nameOf(one)}</Text>
              <Text tone="muted" size="small">{addressTitle(one.address)}</Text>
              {one.ignored ? <Text tone="danger" size="small">{t('leave.ignored')}</Text> : null}
              <Text tone="muted" size="small">{[one.count > 0 ? many(t, 'subs.count', one.count) : '', fill(t('subs.last'), { when: short(t, one.last_at) })].filter(Boolean).join(' · ')}</Text>
              {narrow ? <Row><Way one={one} onAsk={() => setAsked(one)} /></Row> : null}
            </Stack>
            <Spacer />
            {narrow ? null : <Way one={one} onAsk={() => setAsked(one)} />}
            <Menu label={t('more')} icon="more" items={[{ id: 'show', label: t('subs.show'), icon: 'search' }, { id: 'block', label: t(one.blocked ? 'sender.unblock' : 'sender.block'), icon: 'lock' }]} onChoose={(id) => (id === 'show' ? void visit('get', mailPath({ place: 'inbox', query: `from:${one.address}`, unread: false })) : void teller.run('post', post('/block'), { address: one.address, on: !one.blocked }, here))} />
          </Row>
        ))}
      </Stack>
      {asked ? <Confirm title={fill(t('leave.ask'), { name: nameOf(asked) })} why={leaveWhy(t, asked.link)} yes={t('unsubscribe')} onClose={() => setAsked(null)} onYes={() => void teller.run('post', post('/leave'), { address: asked.address }, here)} /> : null}
    </Section>
  )
}
