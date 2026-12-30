import { Button, Callout, DateText, Properties, Property, Row, Section, Stack, StatusChip, Text, useState, useT } from '@a-cloud/ui'
import { post, type RecordRow, type ZoneRow } from '../generated.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, soon, type Texts } from '../shared/format.ts'
import type { TabProps } from './tab.ts'

const SIGNALS = { unknown: 'gray', there: 'green', other: 'amber', missing: 'red' } as const

const LONGEST = 80
const brief = (value: string) => (value.length > LONGEST ? `${value.slice(0, 26)}…${value.slice(-8)}` : value)

function Entry({ row, host }: { row: RecordRow; host: string }) {
  const t = useT()
  const isDone = row.state === 'there'
  const isWrong = row.state === 'other'
  return (
    <Stack gap={2}>
      <Row gap={3} wrap>
        <Text>{t(`domains.${row.kind}`)}</Text>
        <StatusChip label={t(`domains.${row.state}`)} signal={SIGNALS[row.state]} />
      </Row>
      <Text tone="muted" size="small">{t(`domains.${row.kind}.why`)}</Text>
      {isWrong ? <Text size="small">{fill(t(`domains.${row.kind}.wrong`), { host })}</Text> : null}
      {isDone ? null : (
        <Properties label={t(`domains.${row.kind}`)}>
          <Property label={t('domains.type')}>TXT</Property>
          <Property label={t('domains.name')} copy={row.name}>{row.name}</Property>
          <Property label={t('domains.value')} copy={row.value}>{brief(row.value)}</Property>
        </Properties>
      )}
    </Stack>
  )
}

function stateOf(t: Texts, zone: ZoneRow): string {
  if (zone.old_until) return fill(t('domains.old'), { when: soon(t, zone.old_until) })
  if (zone.signed_from) return fill(t(zone.signed ? 'domains.next' : 'domains.soon'), { when: soon(t, zone.signed_from) })
  if (zone.stopped) return t('domains.stopped')
  return t(zone.signed ? 'domains.signed' : 'domains.unsigned')
}

function Zone({ zone, host, onCheck, busy }: { zone: ZoneRow; host: string; onCheck: () => void; busy: boolean }) {
  const t = useT()
  const isFine = zone.signed || zone.signed_from !== null
  return (
    <Section title={zone.domain}>
      <Stack gap={6}>
        <Callout tone={isFine ? 'success' : 'warning'}><Text>{stateOf(t, zone)}</Text></Callout>
        {zone.records.map((row) => <Entry key={row.name} row={row} host={host} />)}
        <Row gap={3} wrap>
          <Button variant="outlined" onPress={onCheck} disabled={busy || zone.checking}>{t(zone.checking ? 'domains.checking' : 'domains.check')}</Button>
          {zone.checked_at ? <Text tone="muted" size="small">{t('domains.checked')}</Text> : null}
          {zone.checked_at ? <DateText value={zone.checked_at} show="relative" /> : null}
        </Row>
      </Stack>
    </Section>
  )
}

export function DomainsTab({ view: { signing }, teller, here }: TabProps) {
  const t = useT()
  const [asked, setAsked] = useState<'key' | 'exposed' | null>(null)
  if (!signing) return null
  if (signing.zones.length === 0) return <Section title={t('tabs.domains')}><Text>{t('domains.none')}</Text></Section>
  const change = (exposed: boolean) => void teller.run('post', post('/domains/key'), { exposed }, here)
  const check = () => void teller.run('post', post('/domains/check'), {}, here)
  return (
    <>
      <Text>{t('domains.why')}</Text>
      {signing.host_missing ? <Callout tone="danger"><Text>{fill(t('domains.host'), { host: signing.host })}</Text></Callout> : null}
      {signing.zones.map((zone) => <Zone key={zone.domain} zone={zone} host={signing.host} onCheck={check} busy={teller.busy} />)}
      <Section title={t('domains.key.title')} hint={t(signing.changing ? 'domains.key.now' : 'domains.key.hint')}>
        <Row gap={2} wrap>
          <Button variant="outlined" disabled={signing.changing || teller.busy} onPress={() => setAsked('key')}>{t('domains.key.change')}</Button>
          <Button variant="text" disabled={teller.busy} onPress={() => setAsked('exposed')}>{t('domains.exposed')}</Button>
        </Row>
      </Section>
      {asked ? <Confirm title={t(`domains.${asked}.ask`)} why={t(`domains.${asked}.then`)} yes={t('domains.key.change')} onClose={() => setAsked(null)} onYes={() => change(asked === 'exposed')} /> : null}
    </>
  )
}
