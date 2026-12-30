import { Button, List, ListItem, Row, Section, Stack, useEffect, useFormat, useState, useT, type LeadMark } from '@a-cloud/ui'
import { above, type Chart, type Seat } from '../shared/chart.ts'

type Props = { chart: Chart; at: number | null; onOpen: (seat: number) => void }

const SHOWN = 200

export const wordsOf = (seat: Seat, open: string): string => [seat.people.length === 0 ? open : seat.title, seat.department].filter(Boolean).join(' · ')

export const faceOf = (seat: Seat, open: string): LeadMark => (seat.people[0] === undefined ? { kind: 'icon', icon: 'user', label: open, framed: true } : { kind: 'avatar', name: seat.people[0] })

export function SeatLine({ seat, onPress, strong = false }: { seat: Seat; onPress: () => void; strong?: boolean }) {
  const t = useT()
  const { many } = useFormat()
  return <ListItem title={seat.label} strong={strong} description={wordsOf(seat, t('open'))} meta={seat.below > 0 ? many('below', seat.below) : undefined} leading={[faceOf(seat, t('open'))]} onPress={onPress} />
}

function People({ label, seats, onPress, strong }: { label: string; seats: Seat[]; onPress: (seat: Seat) => void; strong?: boolean }) {
  const { many } = useFormat()
  const [shown, setShown] = useState(SHOWN)
  return (
    <Section title={label}>
      <List label={label}>
        {seats.slice(0, shown).map((seat) => (
          <SeatLine key={seat.id} seat={seat} strong={strong ?? false} onPress={() => onPress(seat)} />
        ))}
      </List>
      {seats.length > shown ? (
        <Row>
          <Button onPress={() => setShown(shown + SHOWN)}>{many('more.show', seats.length - shown)}</Button>
        </Row>
      ) : null}
    </Section>
  )
}

export function Walk({ chart, at, onOpen }: Props) {
  const t = useT()
  const { many } = useFormat()
  const only = chart.tops.length === 1 ? chart.tops[0]?.id : undefined
  const [walked, walk] = useState<number | null>(at ?? only ?? null)
  useEffect(() => {
    if (at !== null) walk(at)
  }, [at])
  const seat = walked === null ? undefined : chart.byId.get(walked)
  const go = (next: Seat) => (next.team.length > 0 ? walk(next.id) : onOpen(next.id))
  if (!seat) return <People key="tops" label={t('tops')} seats={chart.tops} onPress={go} />
  const leads = above(seat)
  return (
    <Stack gap={4} key={seat.id}>
      {leads.length > 0 ? <People label={t('lead')} seats={leads.slice(-1)} onPress={go} /> : chart.tops.length > 1 ? (
        <Row>
          <Button onPress={() => walk(null)}>{t('tops.all')}</Button>
        </Row>
      ) : null}
      <People label={t('walk.here')} seats={[seat]} strong onPress={() => onOpen(seat.id)} />
      {seat.team.length > 0 ? <People label={many('team.count', seat.team.length)} seats={seat.team} onPress={go} /> : null}
    </Stack>
  )
}
