import { Hotkey, NavAction, useMemo, useNarrow, useState, useT, useVisit } from '@a-cloud/ui'
import { Departments } from '../parts/Departments.tsx'
import { EditSeat, type Editing } from '../parts/EditSeat.tsx'
import { MoveTo } from '../parts/MoveTo.tsx'
import { OwnDetails } from '../parts/OwnDetails.tsx'
import { NoSeats } from '../parts/NoSeats.tsx'
import { People } from '../parts/People.tsx'
import { SeatCard } from '../parts/SeatCard.tsx'
import { Tree } from '../parts/Tree.tsx'
import { Walk } from '../parts/Walk.tsx'
import { chartOf, search, type Seat } from '../shared/chart.ts'
import { DeedsTold, useDeeds } from '../shared/deeds.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useMoves } from '../shared/moves.ts'
import { boardPath, exportPath, mayLead, mayMove, type Board as BoardData } from '../shared/types.ts'

type Asked = Editing | { kind: 'move' | 'own'; seat: Seat }

const HITS = 8

export function Board({ frame, show, at, columns, card }: BoardData) {
  const t = useT()
  const visit = useVisit()
  const isPhone = useNarrow()
  const text = useMemo(() => JSON.stringify(columns), [columns])
  const chart = useMemo(() => chartOf(columns), [text])
  const [typed, setTyped] = useState('')
  const [asked, ask] = useState<Asked>()
  const here = boardPath(frame.id, show, at)
  const deeds = useDeeds(frame.id, here)
  const moves = useMoves(deeds, chart)
  const open = (seat: number | null, where = show) => void visit('get', boardPath(frame.id, where, seat), undefined, { only: ['show', 'at', 'card'] })
  const hits = useMemo(() => search(chart.seats, typed), [chart, typed])
  const shown = hits.slice(0, HITS).map((seat) => ({ id: String(seat.id), label: seat.label, note: [seat.people.length === 0 ? t('open') : seat.title, seat.department].filter(Boolean).join(' · ') }))
  const chosen = at === null ? undefined : chart.byId.get(at)
  const canAdd = frame.may_edit || (frame.part === 'below' && frame.own !== null)
  const begin = () => ask({ kind: 'add', seat: chosen && mayLead(frame, chosen) ? chosen : frame.part === 'below' && frame.own !== null ? chart.byId.get(frame.own) : undefined })
  const tell = (type: string, id: number) => {
    const seat = chart.byId.get(id)
    if (!seat) return
    if (type === 'export') void visit('get', exportPath(frame.id, id))
    if (type === 'add' && mayLead(frame, seat)) ask({ kind: 'add', seat })
    if (type === 'edit' && mayMove(frame, seat.isMine)) ask({ kind: 'edit', seat })
    if (type === 'moveTo' && mayMove(frame, seat.isMine)) ask({ kind: 'move', seat })
  }
  const editing: Editing | undefined = asked && (asked.kind === 'edit' || asked.kind === 'add') ? asked : undefined
  const close = () => ask(undefined)
  const views = {
    chart: () => (isPhone ? <Walk chart={chart} at={at} onOpen={open} /> : <Tree chart={chart} text={text} frame={frame} at={at} onOpen={open} onMove={moves.move} onAsk={tell} />),
    departments: () => <Departments chart={chart} frame={frame} />,
    people: () => <People chart={chart} at={at} typed={typed} found={hits} onOpen={open} />,
  }
  const isPeople = show === 'people'
  const view = show === 'departments' ? views.departments : isPeople ? views.people : views.chart
  const isEmpty = chart.seats.length === 0
  return (
    <Frame
      frame={frame}
      at={show === 'departments' || isPeople ? show : 'chart'}
      fill={show === 'chart' && !isPhone && !isEmpty}
      search={{ placeholder: t('search'), value: typed, hits: isPeople ? [] : shown }}
      onSearch={(words) => {
        const [first] = search(chart.seats, words)
        if (first && !isPeople) open(first.id)
      }}
      onSearchChange={setTyped}
      onCommand={(id) => open(Number(id))}
    >
      {isEmpty ? <NoSeats frame={frame} onAdd={begin} /> : view()}
      {card && at !== null ? <SeatCard key={card.seat} card={card} chart={chart} frame={frame} deeds={deeds} onOpen={open} onAsk={tell} onOwn={() => chosen && ask({ kind: 'own', seat: chosen })} /> : null}
      {editing ? <EditSeat key={editing.kind + editing.seat?.id} editing={editing} chart={chart} frame={frame} deeds={deeds} onClose={close} onAdded={(seat) => open(seat)} /> : null}
      {asked?.kind === 'move' ? <MoveTo seat={asked.seat} chart={chart} frame={frame} moves={moves} onClose={close} /> : null}
      {asked?.kind === 'own' && card ? <OwnDetails card={card} deeds={deeds} onClose={close} /> : null}
      <DeedsTold deeds={deeds} onShow={(seat) => open(seat)} />
      <Hotkey keys="mod+p" label={t('export.print')} onPress={() => void visit('get', `/c/${frame.id}/export`)} />
      {canAdd && !isEmpty ? <NavAction label={t('seat.new')} icon="plus" onPress={begin} /> : null}
    </Frame>
  )
}
