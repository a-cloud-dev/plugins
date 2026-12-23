import { Dialog, Form, Graph, Select, TextField, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { statusSignal, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { Drawing, Transition } from './types.ts'

export const CATEGORIES = ['todo', 'progress', 'done'] as const

const ANY = 'any'

type Place = [number, number]

type DiagramProps = Pick<SettingsProps, 'config' | 'change'> & { drawing: Drawing; typeId: number | null; ways: Transition[]; onOpen: (id: number) => void }

const nodeOf = (id: number | null) => (id === null ? ANY : String(id))
const statusOf = (id: string) => (id === ANY ? null : Number(id))
const at = (place: Place | undefined) => (place ? { x: place[0], y: place[1] } : {})

function NewStatus({ change, place, onClose }: Pick<SettingsProps, 'change'> & { place: Place; onClose: () => void }) {
  const t = useText()
  const [name, setName] = useState('')
  const [category, setCategory] = useState('todo')
  const add = async () => {
    if (await change({ action: 'addStatus', name: name.trim(), category, at: place })) onClose()
  }
  return (
    <Dialog title={t('prj.workflow.newStatus')} open onClose={onClose}>
      <Form onSubmit={() => void add()}>
        <TextField label={t('prj.workflow.statusName')} required autoFocus maxLength={60} value={name} onChange={setName} />
        <Select label={t('prj.settings.category')} value={category} options={CATEGORIES.map((id) => ({ value: id, label: t(`prj.cat.${id}`) }))} onChange={setCategory} />
        <Buttons label={t('prj.add')} disabled={name.trim() === ''} onClose={onClose} />
      </Form>
    </Dialog>
  )
}

export function Diagram({ config, change, drawing, typeId, ways, onOpen }: DiagramProps) {
  const t = useText()
  const [adding, setAdding] = useState<Place | null>(null)
  const nodes = [
    ...config.statuses.map((status) => ({ id: String(status.id), label: status.name, signal: statusSignal(status, config.statuses), ...at(drawing[String(status.id)]) })),
    { id: ANY, label: t('prj.settings.anyStatus'), ...at(drawing[ANY]) },
  ]
  const nameOf = (id: string) => config.statuses.find((status) => String(status.id) === id)?.name ?? ''
  const edges = ways.map(({ fromStatusId, toStatusId, name }) => ({ source: nodeOf(fromStatusId), target: String(toStatusId), ...(name === nameOf(String(toStatusId)) ? {} : { label: name }) }))
  const wayOf = (from: string, to: string) => ways.find((way) => nodeOf(way.fromStatusId) === from && String(way.toStatusId) === to)
  const connect = ({ from, to }: { from: string; to: string }) => {
    if (from === to || to === ANY || wayOf(from, to)) return
    void change({ action: 'addTransition', name: nameOf(to), typeId, fromStatusId: statusOf(from), toStatusId: Number(to) })
  }
  const disconnect = ({ from, to }: { from: string; to: string }) => {
    const way = wayOf(from, to)
    if (way) void change({ action: 'removeTransition', id: way.id })
  }
  return (
    <>
      <Graph
        label={t('prj.workflow.drawn')}
        nodes={nodes}
        edges={edges}
        onMove={({ id, x, y }) => void change({ action: 'placeStatus', id: statusOf(id), at: [x, y] })}
        onConnect={connect}
        onDisconnect={disconnect}
        onOpen={(id) => { if (id !== ANY) onOpen(Number(id)) }}
        onAdd={({ x, y }) => setAdding([x, y])}
      />
      {adding ? <NewStatus change={change} place={adding} onClose={() => setAdding(null)} /> : null}
    </>
  )
}
