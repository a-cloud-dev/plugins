import { Callout, CommandPicker, useState } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { useAct, useTurn } from './act.ts'
import { get, patch, post } from './generated.ts'
import type { IssueProps } from './issue.tsx'
import { assignable, PRIORITIES, useText } from './model.ts'
import { useOffers } from './offers.ts'
import { usePicks } from './picks.ts'

const NOBODY = 'nobody'
const MOST = 400

type Asking = 'status' | 'assignee' | 'labels' | 'priority'

const TITLES: Record<Asking, string> = { status: 'prj.issue.changeStatus', assignee: 'prj.issue.assign', labels: 'prj.issue.changeLabels', priority: 'prj.issue.changePriority' }

const KEYS: [string, Asking][] = [['a', 'assignee'], ['s', 'status'], ['l', 'labels']]

function Ask({ asking, data, onChoose, onClose }: Pick<IssueProps, 'data'> & { asking: Asking; onChoose: (id: string) => void; onClose: () => void }) {
  const t = useText()
  const { detail: { issue, transitions }, people, config } = data
  const { labels } = usePicks(issue.id, asking === 'labels')
  const options = {
    status: () => config.statuses.filter((status) => transitions.some((transition) => transition.toStatusId === status.id)).map((status) => ({ id: String(status.id), label: status.name })),
    assignee: () => [{ id: NOBODY, label: t('prj.unassigned') }, ...assignable(people, data.me).map((person) => ({ id: person.id, label: person.name }))],
    labels: () => [...new Set([...issue.labels, ...labels])].slice(0, MOST).map((name) => ({ id: name, label: issue.labels.includes(name) ? `✓ ${name}` : name })),
    priority: () => PRIORITIES.map((entry) => ({ id: String(entry.value), label: t(entry.key) })),
  }
  return <CommandPicker label={t(TITLES[asking])} open placeholder={issue.key} options={options[asking]()} onChoose={onChoose} onClose={onClose} />
}

export function IssueKeys({ data, back, full, onWrite }: Pick<IssueProps, 'data' | 'back' | 'full'> & { onWrite: () => void }) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [asking, setAsking] = useState<Asking | null>(null)
  const { detail, project, me } = data
  const { issue } = detail
  const change = (wanted: Record<string, unknown>) => void act('patch', patch(`/issues/${issue.id}`), { patch: wanted, back })
  const assignMe = () => change({ assigneeId: me })
  const openFull = () => void visit('get', get(`/${project.key}/issues/${issue.key}`))
  const choose = (id: string) => {
    setAsking(null)
    if (asking === 'status') void act('post', post(`/issues/${issue.id}/move`), { to: { statusId: Number(id) }, back })
    if (asking === 'assignee') change({ assigneeId: id === NOBODY ? null : id })
    if (asking === 'priority') change({ priority: Number(id) })
    if (asking === 'labels') change({ labels: issue.labels.includes(id) ? issue.labels.filter((name) => name !== id) : [...issue.labels, id] })
  }
  const asks = (Object.keys(TITLES) as Asking[]).map((id) => ({ id, label: t(TITLES[id]), run: () => setAsking(id) }))
  const offers = [
    ...(detail.mayEdit ? [{ id: 'mine', label: t('prj.issue.assignMe'), run: assignMe }, ...asks] : []),
    { id: 'comment', label: t('prj.comment.add'), run: onWrite },
    ...(full ? [] : [{ id: 'full', label: t('prj.issue.openFull'), run: openFull }]),
  ]
  useOffers('issue', offers.map((offer) => ({ ...offer, label: `${issue.key}: ${offer.label}` })))
  return (
    <>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      {full ? null : <Key keys="o" label={t('prj.issue.openFull')} onPress={openFull} />}
      {detail.mayEdit ? <Key keys="i" label={t('prj.issue.assignMe')} onPress={assignMe} /> : null}
      {detail.mayEdit ? KEYS.map(([keys, id]) => <Key key={id} keys={keys} label={t(TITLES[id])} onPress={() => setAsking(id)} />) : null}
      {asking ? <Ask asking={asking} data={data} onChoose={choose} onClose={() => setAsking(null)} /> : null}
    </>
  )
}
