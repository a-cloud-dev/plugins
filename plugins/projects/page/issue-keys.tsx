import { Callout, CommandPicker, useState } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { useAct, useTurn } from './act.ts'
import { get, patch, post } from './generated.ts'
import type { IssueProps } from './issue.tsx'
import { useText } from './model.ts'

const NOBODY = 'nobody'

export function IssueKeys({ data, back, full }: Pick<IssueProps, 'data' | 'back' | 'full'>) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [asking, setAsking] = useState<'assignee' | 'status' | null>(null)
  const { detail, people, config, project, me } = data
  const { issue } = detail
  const assign = (assigneeId: string | null) => void act('patch', patch(`/issues/${issue.id}`), { patch: { assigneeId }, back })
  const targets = config.statuses.filter((status) => detail.transitions.some((transition) => transition.toStatusId === status.id))
  const options = asking === 'status' ? targets.map((status) => ({ id: String(status.id), label: status.name })) : [{ id: NOBODY, label: t('prj.unassigned') }, ...people.map((person) => ({ id: person.id, label: person.name }))]
  const choose = (id: string) => {
    setAsking(null)
    if (asking === 'status') void act('post', post(`/issues/${issue.id}/move`), { to: { statusId: Number(id) }, back })
    else assign(id === NOBODY ? null : id)
  }
  return (
    <>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      {full ? null : <Key keys="o" label={t('prj.issue.openFull')} onPress={() => void visit('get', get(`/${project.key}/issues/${issue.key}`))} />}
      {detail.mayEdit ? (
        <>
          <Key keys="i" label={t('prj.issue.assignMe')} onPress={() => assign(me)} />
          <Key keys="a" label={t('prj.issue.assign')} onPress={() => setAsking('assignee')} />
          <Key keys="s" label={t('prj.issue.changeStatus')} onPress={() => setAsking('status')} />
        </>
      ) : null}
      {asking ? <CommandPicker label={t(asking === 'status' ? 'prj.issue.changeStatus' : 'prj.issue.assign')} open placeholder={issue.key} options={options} onChoose={choose} onClose={() => setAsking(null)} /> : null}
    </>
  )
}
