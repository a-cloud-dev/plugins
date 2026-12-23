import { ListItem, type ComponentProps, type Mark } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { dateOf, useText } from './model.ts'
import type { ProjectView, Release } from './types.ts'

const SHOWN_LINKS = 2

type RowProps = { release: Release; project: ProjectView; within?: string; grouped?: boolean; me: string; onEdit?: () => void; onRelease?: () => void; onLinks?: () => void; onDecide: (state: string) => void }

type Action = NonNullable<ComponentProps<'ListItem'>['actions']>[number]

export function ReleaseRow({ release, project, within, grouped, me, onEdit, onRelease, onLinks, onDecide }: RowProps) {
  const t = useText()
  const visit = useTurn()
  const { name, approvers, driver } = release
  const progress = release.total === 0 ? t('prj.release.noIssues') : t('prj.release.progress', { done: release.done, total: release.total })
  const approved = approvers.filter((entry) => entry.state === 'approved').length
  const declined = approvers.filter((entry) => entry.state === 'declined').map((entry) => entry.name ?? t('prj.deletedUser'))
  const mine = approvers.find((entry) => entry.id === me)
  const approval: Mark[] = approvers.length === 0 ? [] : [{ kind: 'chip', label: declined.length > 0 ? t('prj.release.declinedBy', { names: declined.slice(0, 2).join(', ') }) : t('prj.release.approvals', { done: approved, total: approvers.length }), signal: declined.length > 0 ? 'red' : approved === approvers.length ? 'green' : 'amber' }]
  const trailing: Mark[] = [
    ...release.links.slice(0, SHOWN_LINKS).map((link): Mark => ({ kind: 'tag', icon: 'link', label: link.title, to: link.url as `https://${string}` })),
    ...approval,
    ...(release.total === 0 ? [] : [{ kind: 'progress', value: release.done / release.total, label: progress } as const]),
    ...(release.archived || release.released ? [{ kind: 'chip', label: t(release.archived ? 'prj.release.archived' : 'prj.release.released'), signal: release.released ? 'green' : 'gray' } as const] : []),
    ...(driver === null ? [] : [{ kind: 'avatar', name: driver, label: `${t('prj.release.driver')}: ${driver}` } as const]),
  ]
  const decision = (state: string, icon: 'check' | 'close'): Action => ({ id: state, icon, label: `${t(`prj.release.${state}`)}: ${name}` })
  const decisions = mine?.state === 'open' ? [decision('approved', 'check'), decision('declined', 'close')] : [decision('open', 'close')]
  const actions: Action[] = [
    ...(mine ? decisions : []),
    ...(onRelease ? [{ id: 'release', icon: 'rocket', label: `${t(release.released ? 'prj.version.unrelease' : 'prj.version.release')}: ${name}`, pressed: release.released } as const] : []),
    ...(onLinks ? [{ id: 'links', icon: 'link', label: `${t('prj.web.links')}: ${name}` } as const] : []),
    ...(onEdit ? [{ id: 'edit', icon: 'edit', label: `${t('prj.release.edit')}: ${name}` } as const] : []),
  ]
  const choose = (id: string) => {
    if (id === 'edit') return onEdit?.()
    if (id === 'links') return onLinks?.()
    if (id === 'release') return onRelease?.()
    onDecide(id)
  }
  const due = release.releaseDate === null ? [] : [t('prj.release.due', { date: dateOf(release.releaseDate, t) })]
  return (
    <ListItem
      title={grouped && within ? within : name}
      description={[...(within && !grouped ? [within] : []), progress, ...due, ...(release.description === '' ? [] : [release.description.slice(0, 300)])].join(' · ')}
      trailing={trailing}
      onPress={() => void visit('get', listAddress(`/${project.key}/issues`, { q: `fixVersion = "${name.replaceAll('"', '')}"` }))}
      actions={actions.length === 0 ? undefined : actions}
      onAction={choose}
    />
  )
}
