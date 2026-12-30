import { Avatar, Button, Callout, List, Properties, Property, Row, Section, SidePanel, Stack, Tag, Text, useFormat, useState, useT, type Mark } from '@a-cloud/ui'
import type { Chart, Seat } from '../shared/chart.ts'
import type { Deeds } from '../shared/deeds.tsx'
import type { Card, Frame, Named, Sitting } from '../shared/types.ts'
import { SeatLine } from './Walk.tsx'

type Props = { card: Card; chart: Chart; frame: Frame; deeds: Deeds; onOpen: (seat: number | null) => void; onAsk: (type: string, seat: number) => void; onOwn: () => void }

const SHOWN = 30
const isLetter = (address: string) => /^[^\s@]+@[^\s@]+$/.test(address)
const callable = (phone: string) => phone.replace(/[^\d+]/g, '')

function Person({ one, isAlone }: { one: Sitting; isAlone: boolean }) {
  const t = useT()
  const { when } = useFormat()
  return (
    <Stack gap={2}>
      <Row gap={2} cross="center" stays>
        <Avatar name={one.name} size={isAlone ? 'large' : 'medium'} />
        <Text size={isAlone ? 'large' : 'normal'}>{one.name}</Text>
      </Row>
      <Properties label={one.name}>
        {one.address === '' ? null : <Property label={t('address')} to={isLetter(one.address) ? `mailto:${one.address}` : undefined}>{one.address}</Property>}
        {one.phone === '' ? null : <Property label={t('phone')} to={callable(one.phone).length > 2 ? `tel:${callable(one.phone)}` : undefined}>{one.phone}</Property>}
        {one.place === '' ? null : <Property label={t('place')}>{one.place}</Property>}
        {one.since === '' ? null : <Property label={t('since')}>{when(one.since, 'date')}</Property>}
      </Properties>
    </Stack>
  )
}

function Team({ seat, onOpen }: { seat: Seat; onOpen: (seat: number) => void }) {
  const t = useT()
  const { many, count } = useFormat()
  const [shown, setShown] = useState(SHOWN)
  const facts: Mark[] = seat.below > seat.team.length ? [{ kind: 'text', text: many('below', seat.below) }] : []
  return (
    <Section title={many('team.count', seat.team.length)} facts={facts}>
      <List label={t('team')}>
        {seat.team.slice(0, shown).map((one) => (
          <SeatLine key={one.id} seat={one} onPress={() => onOpen(one.id)} />
        ))}
      </List>
      {seat.team.length > shown ? (
        <Row>
          <Button onPress={() => setShown(shown + 200)}>{many('more.show', seat.team.length - shown, { n: count(seat.team.length - shown) })}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

function Links({ card, chart, onOpen }: Pick<Props, 'card' | 'chart' | 'onOpen'>) {
  const t = useT()
  const line = (named: Named | null, label: string) => {
    const seat = named ? chart.byId.get(named.seat) : undefined
    return seat ? (
      <Section key={label} title={label}>
        <List label={label}>
          <SeatLine seat={seat} onPress={() => onOpen(seat.id)} />
        </List>
      </Section>
    ) : null
  }
  const stands = card.stands_in.flatMap((one) => chart.byId.get(one.seat) ?? [])
  return (
    <>
      {line(card.lead, t('lead'))}
      {line(card.second, t('second'))}
      {line(card.deputy, t('deputy'))}
      {stands.length > 0 ? (
        <Section title={t('stands.in')}>
          <List label={t('stands.in')}>
            {stands.map((seat) => (
              <SeatLine key={seat.id} seat={seat} onPress={() => onOpen(seat.id)} />
            ))}
          </List>
        </Section>
      ) : null}
    </>
  )
}

export function SeatCard({ card, chart, frame, deeds, onOpen, onAsk, onOwn }: Props) {
  const t = useT()
  const { fill, when } = useFormat()
  const seat = chart.byId.get(card.seat)
  if (!seat) return null
  const isVacant = card.holders.length === 0
  const remove = async () => {
    onOpen(null)
    const words = seat.team.length > 0 && seat.lead ? fill('removed.team', { name: seat.label, lead: seat.lead.label }) : fill('removed', { name: seat.label })
    await deeds.remove(seat.id, words)
  }
  const menu = [
    ...(frame.may_edit ? [{ id: 'add', label: t('add.below'), icon: 'plus' as const }] : []),
    { id: 'copy', label: t('link.copy'), icon: 'link' as const, copy: `/c/${frame.id}?at=${seat.id}` },
    ...(seat.team.length > 0 ? [{ id: 'export', label: t('export.below'), icon: 'print' as const }] : []),
    ...(frame.may_edit ? [{ id: 'remove', label: t('remove'), icon: 'trash' as const, danger: true }] : []),
  ]
  const actions = [...(card.may_change ? [{ id: 'edit', label: t('edit'), primary: true }, { id: 'moveTo', label: t('move.to') }] : []), ...(card.may_own && !card.may_change ? [{ id: 'own', label: t('own') }] : [])]
  const act = (id: string) => {
    if (id === 'own') onOwn()
    else if (id === 'remove') void remove()
    else if (id !== 'copy') onAsk(id, seat.id)
  }
  return (
    <SidePanel label={card.title || seat.label} linked actions={actions} menu={menu} onAction={act} onChoose={act} onClose={() => onOpen(null)}>
      <Stack gap={4}>
        {isVacant ? <Tag label={t('open')} signal="amber" /> : null}
        {card.holders.map((one) => (
          <Person key={one.person ?? one.name} one={one} isAlone={card.holders.length === 1} />
        ))}
        <Properties label={t('position')}>
          {card.title === '' ? null : <Property label={t('title')}>{card.title}</Property>}
          {card.department === '' ? null : <Property label={t('department')}>{card.department}</Property>}
          {card.roles.length === 0 ? null : <Property label={t('roles')}>{card.roles.join(', ')}</Property>}
          {isVacant && card.place !== '' ? <Property label={t('place')}>{card.place}</Property> : null}
        </Properties>
        {card.waiting.map((one) => (
          <Callout key={one.id} tone={one.problem === '' ? 'info' : 'warning'} title={fill('waiting', { day: when(one.day, 'date') })}>
            {one.problem === '' ? null : <Text>{fill('ahead.problem', { why: one.problem })}</Text>}
            {one.may_cancel ? <Button onPress={() => void deeds.act.run('delete', `/c/${frame.id}/planned/${one.id}`, undefined, { done: 'waiting.cancelled' })}>{t('waiting.cancel')}</Button> : null}
          </Callout>
        ))}
        <Links card={card} chart={chart} onOpen={onOpen} />
        {seat.team.length > 0 ? <Team seat={seat} onOpen={onOpen} /> : null}
      </Stack>
    </SidePanel>
  )
}
