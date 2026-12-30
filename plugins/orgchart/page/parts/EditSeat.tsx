import { Button, Callout, DateField, Dialog, Row, Stack, Text, TextField, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { isBelow, type Chart, type Seat } from '../shared/chart.ts'
import type { Deeds } from '../shared/deeds.tsx'
import { draftOf, patchOf, type Draft } from '../shared/draft.ts'
import { mayLead, type Candidate, type Card, type Frame, type Sitting } from '../shared/types.ts'
import { Details, Holders } from './Holders.tsx'
import { SeatField } from './SeatField.tsx'

export type Editing = { kind: 'edit'; seat: Seat } | { kind: 'add'; seat: Seat | undefined }
type Props = { editing: Editing; chart: Chart; frame: Frame; deeds: Deeds; onClose: () => void; onAdded: (seat: number) => void }

function useDraft({ editing, frame, deeds }: Props) {
  const [start, setStart] = useState<Draft | undefined>(editing.kind === 'add' ? draftOf(undefined, editing.seat) : undefined)
  const [draft, setDraft] = useState(start)
  useEffect(() => {
    if (editing.kind !== 'edit') return
    void deeds.act.ask<Card>('get', `/c/${frame.id}/seats/${editing.seat.id}`).then((card) => {
      if (!card) return
      const made = draftOf(card)
      setStart(made)
      setDraft(made)
    })
  }, [])
  return { start, draft, set: (changes: Partial<Draft>) => setDraft((before) => before && { ...before, ...changes }) }
}

function Taken({ taken, lead, chart, onSecond, onLeave }: { taken: Candidate; lead: Seat | undefined; chart: Chart; onSecond: () => void; onLeave: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const seat = taken.seat === null ? undefined : chart.byId.get(taken.seat)
  if (!seat) return null
  const canSecond = lead !== undefined && lead !== seat && seat.lead !== lead
  return (
    <Callout tone="warning" title={fill('taken', { name: taken.name, title: seat.title || seat.department || seat.label })}>
      <Stack gap={2}>
        <Text>{canSecond ? fill('taken.offer', { name: taken.name, lead: lead.label }) : t('taken.only')}</Text>
        <Row gap={2} wrap>
          {canSecond ? <Button onPress={onSecond}>{fill('taken.second', { lead: lead.label })}</Button> : null}
          <Button onPress={onLeave}>{t('taken.other')}</Button>
        </Row>
      </Stack>
    </Callout>
  )
}

type Fields = Pick<Props, 'editing' | 'chart' | 'frame'> & { draft: Draft; set: (changes: Partial<Draft>) => void }

function Links({ editing, chart, frame, draft, set }: Fields) {
  const t = useT()
  const seat = editing.kind === 'edit' ? editing.seat : undefined
  const out = (one: Seat) => !mayLead(frame, one) || one.id === seat?.id
  return (
    <>
      <SeatField label={t('lead')} chart={chart} value={draft.lead} onChange={(lead) => set({ lead })} without={(one) => out(one) || (seat !== undefined && isBelow(one, seat))} />
      <SeatField label={t('second')} chart={chart} value={draft.second} hint={t('second.hint')} onChange={(second) => set({ second })} without={(one) => out(one) || one.id === draft.lead} />
      <SeatField label={t('deputy')} chart={chart} value={draft.deputy} onChange={(deputy) => set({ deputy })} without={out} />
    </>
  )
}

function Words({ draft, set, all }: Pick<Fields, 'draft' | 'set'> & { all: boolean }) {
  const t = useT()
  const isOpen = draft.holders.length === 0
  return (
    <>
      {all ? (
        <>
          <TextField label={t('title')} value={draft.title} maxLength={120} hint={isOpen ? t('title.hint') : undefined} onChange={(title) => set({ title })} />
          <TextField label={t('department')} value={draft.department} maxLength={120} onChange={(department) => set({ department })} />
          <TextField label={t('roles')} value={draft.roles} maxLength={600} hint={t('roles.hint')} onChange={(roles) => set({ roles })} />
        </>
      ) : null}
      {isOpen ? <TextField label={t('place')} value={draft.place} maxLength={120} onChange={(place) => set({ place })} /> : null}
    </>
  )
}

function Sitters({ chart, frame, draft, set, seat, taken, setTaken, onSecond }: Omit<Fields, 'editing'> & { seat: number | undefined; taken: Candidate | undefined; setTaken: (taken: Candidate | undefined) => void; onSecond: () => void }) {
  const detail = (at: number, changes: Partial<Sitting>) => set({ holders: draft.holders.map((one, index) => (index === at ? { ...one, ...changes } : one)) })
  const leave = (person: string) => {
    set({ holders: draft.holders.filter((one) => one.person !== person) })
    setTaken(undefined)
  }
  if (!frame.may_edit) return <Details holders={draft.holders} onDetail={detail} all={false} />
  return (
    <>
      <Holders
        frame={frame}
        holders={draft.holders}
        onDetail={detail}
        onChange={(holders, chosen) => {
          const isTaken = chosen !== undefined && chosen.seat !== null && chosen.seat !== seat
          setTaken(isTaken ? chosen : taken && holders.some((one) => one.person === taken.id) ? taken : undefined)
          set({ holders })
        }}
      />
      {taken ? <Taken taken={taken} lead={chart.byId.get(draft.lead)} chart={chart} onSecond={onSecond} onLeave={() => leave(taken.id)} /> : null}
    </>
  )
}

export function EditSeat(props: Props) {
  const { editing, chart, frame, deeds, onClose, onAdded } = props
  const t = useT()
  const { fill } = useFormat()
  const { start, draft, set } = useDraft(props)
  const [day, setDay] = useState('')
  const [taken, setTaken] = useState<Candidate>()
  const seat = editing.kind === 'edit' ? editing.seat : undefined
  if (!draft || !start) return null
  const patch = patchOf(start, draft)
  const isNothing = draft.title.trim() === '' && draft.holders.length === 0
  const name = draft.holders.map((one) => one.name).join(', ') || draft.title
  const save = async () => {
    if (seat) {
      if (Object.keys(patch).length === 0 || (await deeds.change(seat.id, patch, fill('changed', { name }), { day }))) onClose()
      return
    }
    const added = await deeds.add(patch, fill('added', { name }), day)
    if (added === undefined) return
    onClose()
    if (added > 0) onAdded(added)
  }
  const asSecond = async () => {
    if (!taken?.seat) return
    const lead = chart.byId.get(draft.lead)
    onClose()
    await deeds.change(taken.seat, { second: draft.lead }, fill('second.done', { name: taken.name, lead: lead?.label ?? '' }))
  }
  return (
    <Dialog title={seat ? fill('edit.title', { name: seat.label }) : t('seat.new')} open onClose={onClose} confirm={{ label: t(seat ? 'save' : 'seat.add'), disabled: isNothing || deeds.busy || taken !== undefined }} onConfirm={() => void save()}>
      <Stack gap={4}>
        <Sitters chart={chart} frame={frame} draft={draft} set={set} seat={seat?.id} taken={taken} setTaken={setTaken} onSecond={() => void asSecond()} />
        <Words draft={draft} set={set} all={frame.may_edit} />
        <Links editing={editing} chart={chart} frame={frame} draft={draft} set={set} />
        <DateField label={t('later')} value={day} min={frame.today} onChange={setDay} />
      </Stack>
    </Dialog>
  )
}
