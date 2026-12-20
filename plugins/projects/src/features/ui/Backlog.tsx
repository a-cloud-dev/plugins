import { useState } from 'react'
import type { BacklogView, IssueRowView, SprintView } from '@/types/api'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { StatusChip } from '@/ui/kit'
import { useCardDrag, slotIndex } from '@/ui/hooks/cardDrag'
import { cn } from '@/ui/cn'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { useScope } from '../state/context'
import { openCreate } from '../state/create'
import { Row } from './BacklogRow'
import { SprintDialog } from './SprintDialog'
import { useCursor } from './useCursor'
import { PlusIcon } from 'lucide-react'

type Dialog = { kind: 'start' | 'complete'; sprint: SprintView } | null

function Section({ title, sprint, issues, selected, drag, extra }: { title: string; sprint: SprintView | null; issues: IssueRowView[]; selected: string | null; drag: ReturnType<typeof useCardDrag<IssueRowView>>; extra?: React.ReactNode }) {
  const { t, canEdit, project } = useScope()
  const [over, setOver] = useState(false)
  const points = issues.reduce((sum, issue) => sum + (issue.points ?? 0), 0)
  const drop = (index: number) => {
    const moving = drag.dragged
    drag.end()
    if (!moving) return
    const others = issues.filter((issue) => issue.id !== moving.id)
    void act(() => projectsApi.move(moving.id, { sprintId: sprint?.id ?? null, afterId: others[index - 1]?.id, beforeId: others[index]?.id }))
  }
  return (
    <Frame
      onDragOver={(event) => {
        if (!drag.dragged) return
        event.preventDefault()
        setOver(true)
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(event) => {
        event.preventDefault()
        setOver(false)
        drop(slotIndex(event, event.currentTarget, '[data-issue]'))
      }}
      className={cn('overflow-hidden rounded-lg', over && 'border-ring')}
    >
      <header className="flex h-11 items-center gap-3 bg-sidebar pr-2 pl-3">
        <h2 className="text-sm font-semibold">{title}</h2>
        {sprint ? <StatusChip label={t.by(`prj.sprint.${sprint.state}`)} signal={sprint.state === 'active' ? 'amber' : 'gray'} /> : null}
        <span className="truncate text-sm text-subtle">{`${t.plural('prj.backlog.issues', issues.length)} · ${t('prj.backlog.points', { points })}`}</span>
        <div className="ml-auto flex shrink-0 items-center gap-2">{extra}</div>
      </header>
      {issues.length === 0 ? <p className="border-t border-border px-3 py-3 text-sm text-muted-foreground">{t('prj.backlog.emptySection')}</p> : issues.map((issue) => <Row key={issue.id} issue={issue} selected={selected === issue.key} drag={drag} />)}
      {canEdit ? (
        <div className="border-t border-border p-1">
          <Button variant="quiet" compact icon={PlusIcon} onClick={() => openCreate({ project: project.id, sprint: sprint?.id ?? null })}>
            {t('prj.issue.create')}
          </Button>
        </div>
      ) : null}
    </Frame>
  )
}

export function Backlog({ backlog, selected }: { backlog: BacklogView; selected: string | null }) {
  const { t, canEdit, project } = useScope()
  const drag = useCardDrag<IssueRowView>()
  const [dialog, setDialog] = useState<Dialog>(null)
  const open = backlog.sprints.filter((sprint) => sprint.state !== 'closed')
  const active = open.some((sprint) => sprint.state === 'active')
  const ofSprint = (id: number | null) => backlog.issues.filter((issue) => issue.sprintId === id)
  useCursor(backlog.issues.map((issue) => issue.key), selected)
  return (
    <div className="grid gap-4 px-4 md:px-6 py-4">
      {open.map((sprint) => (
        <Section
          key={sprint.id}
          title={sprint.name}
          sprint={sprint}
          issues={ofSprint(sprint.id)}
          selected={selected}
          drag={drag}
          extra={
            canEdit ? (
              sprint.state === 'active' ? (
                <Button variant="outlined" compact onClick={() => setDialog({ kind: 'complete', sprint })}>{t('prj.sprint.complete')}</Button>
              ) : (
                <Button variant="filled" compact disabled={active} onClick={() => setDialog({ kind: 'start', sprint })}>{t('prj.sprint.start')}</Button>
              )
            ) : null
          }
        />
      ))}
      <Section
        title={t('prj.backlog.title')}
        sprint={null}
        issues={ofSprint(null)}
        selected={selected}
        drag={drag}
        extra={canEdit ? <Button variant="outlined" compact icon={PlusIcon} onClick={() => void act(() => projectsApi.createSprint(project.id, {}))}>{t('prj.sprint.create')}</Button> : null}
      />
      {dialog ? <SprintDialog kind={dialog.kind} sprint={dialog.sprint} others={open.filter((sprint) => sprint.id !== dialog.sprint.id)} counts={{ done: ofSprint(dialog.sprint.id).filter((issue) => issue.resolved).length, open: ofSprint(dialog.sprint.id).filter((issue) => !issue.resolved).length }} onClose={() => setDialog(null)} /> : null}
    </div>
  )
}
