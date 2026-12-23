import { Avatar, Empty, Menu, RichText, Row, Section, Spacer, Stack, Text, useT, useVisit } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { fill, many, short } from '../shared/format.ts'
import { mailPath } from '../shared/paths.ts'
import { linked } from '../shared/words.ts'
import type { TabProps } from './tab.ts'

export function SubscriptionsTab({ view, teller, here }: TabProps) {
  const t = useT()
  const visit = useVisit()
  if (view.subscriptions.length === 0) return <Empty title={t('subs.none')} body={t('subs.none.body')} icon="inbox" />
  return (
    <Section title={t('tab.subscriptions')}>
      <Stack gap={3}>
        <Text tone="muted" size="small">{t('subs.note')}</Text>
        {view.subscriptions.map((one) => (
          <Row key={one.address} gap={3}>
            <Avatar name={one.name} />
            <Stack gap={0}>
              <Text>{one.name}</Text>
              <Text tone="muted" size="small">{one.address}</Text>
              <Text tone="muted" size="small">{[one.count > 0 ? many(t, 'subs.count', one.count) : '', fill(t('subs.last'), { when: short(t, one.last_at) })].filter(Boolean).join(' · ')}</Text>
            </Stack>
            <Spacer />
            <RichText label={t('subs.leave')} value={linked(t('subs.leave'), one.link)} readOnly />
            <Menu label={t('more')} icon="more" items={[{ id: 'show', label: t('subs.show'), icon: 'search' }, { id: 'block', label: t(one.blocked ? 'sender.unblock' : 'sender.block'), icon: 'lock' }]} onChoose={(id) => (id === 'show' ? void visit('get', mailPath({ place: 'inbox', query: `from:${one.address}`, unread: false })) : void teller.run('post', post('/block'), { address: one.address, on: !one.blocked }, here))} />
          </Row>
        ))}
      </Stack>
    </Section>
  )
}
