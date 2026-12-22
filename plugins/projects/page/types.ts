export type ProjectView = {
  id: number
  key: string
  name: string
  leadName: string | null
  color: string
  kind: string
  archived: boolean
  starred: boolean
  role: number
  openIssues: number
}

export type FilterView = { id: number; name: string; query: string }

export type Frame = { me: string; projects: ProjectView[]; filters: FilterView[] }

export type IssueType = { id: number; name: string; icon: string; color: string; level: number }

export type Status = { id: number; name: string; category: string; position: number }

export type Column = { id: number; name: string; position: number; wipLimit: number | null; statusIds: number[] }

export type Config = {
  types: IssueType[]
  statuses: Status[]
  columns: Column[]
  components: { id: number; name: string }[]
  versions: { id: number; name: string; archived: boolean }[]
  fields: { id: number; name: string; kind: string; options: string[] }[]
  sprints: Sprint[]
}

export type Sprint = { id: number; name: string; goal: string; state: string; startsAt: number | null; endsAt: number | null }

export type BacklogData = { issues: IssueRow[]; sprints: Sprint[] }

export type IssueRow = {
  id: number
  key: string
  summary: string
  typeId: number
  statusId: number
  priority: number
  assigneeId: string | null
  assigneeName: string | null
  dueDate: string | null
  startDate: string | null
  points: number | null
  parentId: number | null
  parentKey: string | null
  parentSummary: string | null
  labels: string[]
  sprintId: number | null
  resolved: boolean
  updatedAt: number
}

export type BoardData = { columns: Column[]; issues: IssueRow[]; sprint: { id: number; name: string } | null }

export type Doc = { type: string; text?: string; marks?: { type: string; attrs?: { href?: string } }[]; content?: Doc[] }

export type Comment = { id: number; authorId: string; authorName: string | null; body: Doc; bodyText: string; createdAt: number; editedAt: number | null }

export type Detail = {
  issue: IssueRow
  description: Doc | null
  originalEstimate: number | null
  remainingEstimate: number | null
  timeSpent: number
  worklogs: { id: number; userId: string; userName: string | null; minutes: number; workedOn: string; note: string }[]
  componentIds: number[]
  versionIds: number[]
  values: Record<string, unknown>
  links: { id: number; kind: string; outward: boolean; other: string; otherSummary: string; otherResolved: boolean }[]
  watching: boolean
  attachments: { id: number; fileId: string; name: string | null; size: number | null; accessible: boolean }[]
  subtasks: IssueRow[]
  comments: Comment[]
  activity: { id: number; actorName: string | null; at: number; field: string; oldValue: string | null; newValue: string | null }[]
  transitions: { toStatusId: number }[]
  mayEdit: boolean
  reporterName: string | null
}

export type PanelData = { me: string; detail: Detail; project: ProjectView; config: Config; people: { id: string; name: string }[] }
