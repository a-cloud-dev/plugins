import { useMemo, useRef } from '@a-cloud/ui'
import { backlogAddress } from './address.ts'
import { useFiltered } from './backlog-filters.tsx'
import { choosing } from './cell-choices.ts'
import { fullBacklog } from './lean.ts'
import { useListChanges } from './list-changes.ts'
import { ROLE, useText } from './model.ts'
import type { Config, Found, Keeping, LeanBacklog, Person, ProjectView } from './types.ts'

const NOTHING: Keeping = { kept: [], staying: [], offers: [] }

type RowsProps = { project: ProjectView; config: Config; backlog: LeanBacklog; keeping?: Keeping | undefined; people: Person[]; me: string; selected: string | undefined; onTogether: () => void }

export function useBacklogRows({ project, config, backlog: lean, keeping = NOTHING, people, me, selected, onTogether }: RowsProps) {
  const t = useText()
  const backlog = useMemo(() => fullBacklog(lean, project.key), [lean, project.key])
  const { narrowed, filters } = useFiltered(backlog, project, me)
  const place = JSON.stringify([filters.text, filters.mine, filters.epic, filters.version])
  const changedIn = useRef(place)
  const given = useMemo((): Found => {
    const { kept, staying, offers } = changedIn.current === place ? keeping : { ...NOTHING, offers: keeping.offers }
    return { q: place, offset: 0, page: { issues: backlog.issues, total: backlog.total }, error: null, exported: '', kept, staying, offers }
  }, [backlog, keeping, place])
  const canEdit = project.role >= ROLE.member && !project.archived
  const editing = { mayEdit: ({ archived }: { archived: boolean }) => canEdit && !archived, peopleOf: () => people, config }
  const addressOf = ({ issue, keep }: { issue?: string; keep?: readonly number[] }) => backlogAddress(project.key, backlog.asked, issue, keep)
  const { found, issues: all, save, open, changing, toast } = useListChanges({ addressOf, isBeside: true, given, selected, editing, onTogether })
  const { kept = [], staying = [], offers = [] } = found
  const fitting = new Set(narrowed(all).map(({ id }) => id))
  const issues = all.filter(({ id }) => fitting.has(id) || kept.includes(id))
  const unfit = new Set([...staying.map(({ id }) => id), ...kept.filter((id) => !fitting.has(id))])
  const cells = choosing({ ...editing, offers }, issues, config, t)
  const onType: typeof save = (...typed) => {
    changedIn.current = place
    save(...typed)
  }
  return { backlog, all, issues, unfit, kept, canEdit, open, changing, toast, filters, typing: canEdit ? { cells, onType } : undefined }
}
