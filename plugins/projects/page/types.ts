export type ProjectView = {
  id: number
  key: string
  name: string
  description: string
  leadId: string | null
  leadName: string | null
  color: string
  kind: string
  archived: boolean
  starred: boolean
  role: number
  rights: Rights
  openIssues: number | null
}

export type FilterView = { id: number; name: string; query: string; ownerName: string; mine: boolean; days?: number[] }

export type Frame = { me: string; projects: ProjectView[]; filters: FilterView[]; keys: boolean }

export type IssueType = { id: number; name: string; icon: string; color: string; level: number; layout?: Layout | null }

export type Start = { priority: number | null; assignee: string | null; labels: string[]; values?: Record<string, string | number | string[]> }

export type Layout = { start?: Start; needs: string[]; hidden: string[]; template: Doc | null }

export type OwnField = { id: number; name: string; kind: string; options: string[] }

export type Status = { id: number; projectId?: number; name: string; category: string; position: number }

export type Column = { id: number; name: string; position: number; wipLimit: number | null; statusIds: number[] }

export type Rights = { comment: number; sprints: number; archive: number; remove: number }

export type Member = { id: number; userId: string | null; groupId: string | null; everyone: boolean; name: string; role: string }

export type Colleague = { id: string; name: string; role: string }

export type Person = { id: string; name: string }

export type Names = { types: IssueType[]; statuses: Status[] }

export type Found = { q: string; offset: number; page: { issues: IssueRow[]; total: number }; error: string | null; exported: string; kept?: number[]; staying?: IssueRow[]; unfit?: number[]; offers?: Offer[] }

export type Offer = { to: number[]; issues: number[] }

export type Crew = { projects: number[]; people: Person[] }

export type Shape = { field: string; pattern: string }
export type Gate = { who: string; people: string[]; except: string; query: string; told: string; needs: string[]; shapes: Shape[]; assign: string; actions: RuleAction[] }

export type Shared = { from: string | null; key: string | null; with: string[]; hidden: number }

export type SecurityLevel = { id: number; name: string; standard: boolean; least: number | null; people: Person[] }

export type Component = { id: number; name: string; description?: string | null; leadId?: string | null; assigns?: boolean | null }

export type Transition = { id: number; typeId: number | null; name: string; fromStatusId: number | null; toStatusId: number; gate: Gate | null }

export type Drawing = Record<string, [number, number]>

export type DaysOff = { weekdays: number[]; dates: string[] }

export type Config = {
  types: IssueType[]
  statuses: Status[]
  transitions: Transition[]
  columns: Column[]
  components: Component[]
  versions: { id: number; name: string; released: boolean; archived: boolean }[]
  members: Member[]
  fields: OwnField[]
  sprints: Sprint[]
  security: SecurityLevel[]
}

export type Sprint = { id: number; projectId?: number; name: string; goal: string; state: string; startsAt: number | null; endsAt: number | null; committedPoints?: number | null; completedPoints?: number | null; capacity?: number | null }

export type BacklogAsked = { text: string; mine: boolean; epic: string; version: number; shown: number }

export type Named = Pick<EpicName, 'id' | 'key' | 'summary'>

export type EpicName = { id: number; key: string; summary: string; total: number; done: number }

export type LeanRow = Pick<IssueRow, 'id' | 'key' | 'projectId' | 'summary' | 'typeId' | 'statusId' | 'priority'> & Partial<IssueRow>

export type LeanBacklog = Omit<BacklogData, 'issues'> & { issues: LeanRow[] }

export type Keeping = { kept: number[]; staying: IssueRow[]; offers: Offer[] }

export type BacklogData = { issues: IssueRow[]; epics: EpicName[]; sprints: Sprint[]; asked: BacklogAsked; total: number; points: number; usual?: Usual | null }

export type Usual = { low: number; high: number; sprints: number }

export type IssueRow = {
  id: number
  key: string
  projectId: number
  projectKey: string
  summary: string
  typeId: number
  statusId: number
  priority: number
  assigneeId: string | null
  assigneeName: string | null
  reporterId: string | null
  dueDate: string | null
  startDate: string | null
  points: number | null
  parentId: number | null
  parentKey: string | null
  parentSummary: string | null
  labels: string[]
  sprintId: number | null
  securityId: number | null
  teamId: number | null
  teamName: string | null
  resolved: boolean; flagged: boolean; archived: boolean
  createdAt: number
  updatedAt: number
  more?: More | null
}

type OwnCell = { name: string; kind: string; value: unknown; unit?: string }

export type More = { reporter: string | null; sprint: string | null; components: string[]; versions: string[]; own: OwnCell[] }

export type SheetData = { from: string; everyone: boolean; person: string; name: string; project: string; lines: { id: string; key: string; title: string; days: number[] }[]; days: number[] }

export type GoalView = { id: number; name: string; description: string; state: string; ownerId: string | null; ownerName: string | null; dueDate: string | null; done: number; total: number; mayEdit: boolean }

export type GoalWork = { id: number; key: string; summary: string; resolved: boolean; done: number; total: number }

export type GoalDetailData = { goal: GoalView; work: GoalWork[]; notes: { id: number; userName: string | null; at: number; state: string; note: string }[] }

export type NamedQuery = { name: string; query: string; signal?: string | null }

export type BoardSettings = { everywhere: boolean; swimlane: string; cardFields: string[]; quickFilters: NamedQuery[]; lanes: NamedQuery[]; colourBy: string; colours: NamedQuery[] }

export type BoardSetup = { id: number; name: string; kind: string; query: string; settings: BoardSettings }

export type BoardRef = { id: number; name: string; kind: string }

export type Placed = { issue: number; column: number | null; lane: string | null; colour: string | null }

export type BoardData = { since: { issue: number; at: number }[]; setup: BoardSetup; types: IssueType[]; placed: Placed[]; columns: Column[]; issues: IssueRow[]; sprints: Sprint[]; cut?: boolean }

export type LeanBoard = Omit<BoardData, 'issues'> & { issues: LeanRow[]; parents?: Named[] }

export type Doc = { type: string; text?: string; marks?: { type: string; attrs?: { href?: string } }[]; content?: Doc[] }

export type Comment = { id: number; authorId: string; authorName: string | null; body: Doc; bodyText: string; createdAt: number; editedAt: number | null; audience: number | null; answersId: number | null; reactions: { sign: string; people: string[]; count: number; mine: boolean }[] }

export type CodePlace = { kind: string; page: string; creates: boolean }

export type Detail = {
  issue: IssueRow
  description: Doc | null
  originalEstimate: number | null
  remainingEstimate: number | null
  timeSpent: number
  goals: { id: number; name: string; state: string }[]
  sprintName: string | null
  rules: { id: number; name: string }[]
  worklogs: { id: number; userId: string; userName: string | null; minutes: number; workedOn: string; note: string }[]
  componentIds: number[]
  versionIds: number[]
  affectedIds: number[]
  resolution: string | null
  values: Record<string, unknown>
  links: { id: number; kind: string; outward: boolean; other: string; otherSummary: string; otherResolved: boolean }[]
  webLinks: WebLink[]
  code: CodeItem[]
  codePlaces: CodePlace[]
  watchers: Person[]
  watching: boolean
  votes: number
  voted: boolean
  attachments: { id: number; name: string; mediaType: string; size: number; preview: boolean; addedBy: string | null; createdAt: number }[]
  subtasks: IssueRow[]
  comments: Comment[]
  activity: { id: number; actorId: string; actorName: string | null; at: number; field: string; oldValue: string | null; newValue: string | null }[]
  transitions: { toStatusId: number }[]
  mayEdit: boolean
  reporterName: string | null
}

export type PanelData = { me: string; detail: Detail; project: ProjectView; config: Config; people: Person[] }

export type Release = { id: number; projectId: number; name: string; startDate: string | null; releaseDate: string | null; description: string; released: boolean; archived: boolean; total: number; done: number; driverId: string | null; driver: string | null; approvers: Approver[]; links: WebLink[] }

export type ReleaseHub = { release: Release; issues: IssueRow[]; slipped: IssueRow[]; openPulls: number; failedBuilds: number }

export type CodeItem = { id: number; kind: string; reference: string; title: string; url: string; state: string; author: string; at: number }

export type CodeSource = { kind: string; repository: string; openedAt: number; heardAt: number | null; creates: boolean }

export type WebLink = { id: number; title: string; url: string }

type Approver = { id: string; name: string | null; state: string; at: number | null }

export type Bar = Pick<IssueRow, 'id' | 'key' | 'summary' | 'startDate' | 'dueDate' | 'parentId' | 'sprintId' | 'resolved' | 'projectId'> & { teamId?: number | null; points?: number | null; started?: boolean }

export type RoadmapData = { epics: Bar[]; progress: { epicId: number; total: number; done: number }[]; children: Bar[]; links: { source: number; target: number }[]; milestones: { projectId: number; date: string; name: string }[] }

export type SprintLoad = { id: number; projectId: number; name: string; state: string; startsAt: number | null; endsAt: number | null; points: number; unsizedIssues: number; capacity: number | null; usual: number | null }

export type Team = { id: number; name: string; people: Person[]; pace: number | null; mine: boolean }
export type Pace = { projectId: number; pointsADay: number | null; daysOff: { weekdays: number[]; dates: string[] } }
export type ProgramData = { sprints: SprintLoad[]; issues: IssueRow[]; cut: boolean; blockers: { issue: number; by: number; key: string; sprintId: number | null }[] }
export type ProjectStanding = { projectId: number; open: number; resolved: number; created: number; overdue: number; flagged: number }
export type SprintStanding = { id: number; projectId: number; name: string; startsAt: number; endsAt: number; total: number; done: number }
export type Standing = { projects: ProjectStanding[]; sprints: SprintStanding[] }
export type SavedPlan = { id: number; name: string; mine: boolean; ownerName: string; partial: boolean }
export type Scenario = { id: number; name: string; mine: boolean; author: string; shifts: { id: number; start: string; end: string }[] }
export type PlanData = { projects: number[]; roadmap: RoadmapData; sprints: SprintLoad[]; people: { id: string; name: string; points: number; issues: number; late: number }[]; scenarios: Scenario[]; paces: Pace[]; teams: Team[] }

export type Closed = { id: number; key: string; summary: string; at: number; cycle: number; lead: number }

export type Report = {
  sprint: Sprint | null
  sprintDone: number
  sprintOpen: number
  sprintEarly: { issues: number; points: number }
  burndown: { at: number; remaining: number | null; ideal: number; scope: number | null; done: number | null }[]
  flow: { at: number; todo: number; progress: number; done: number }[]
  velocity: { id: number; sprint: string; committed: number; completed: number }[]
  throughput: { at: number; created: number; resolved: number }[]
  outcome: { done: IssueRow[]; open: IssueRow[]; removed: IssueRow[]; added: number[] } | null
  cycle: { count: number; average: number; median: number; most: number; issues: Closed[] } | null
  stays: { status: string; category: string; issues: number; average: number }[]
  loads: { name: string; issues: number; points: number; minutes: number }[]
  tracked: { id: number; key: string; summary: string; estimate: number | null; spent: number; remaining: number | null }[]
  gathered: Gathered | null
}

export type Step = { name: string; remaining: number; done: number; added: number }

export type Gathered = {
  steps?: Step[]
  choices: { id: number; name: string }[]
  chosen: number | null
  totals: { issues: number; done: number; points: number; pointsDone: number; unestimated: number; recent: number }
  done: IssueRow[]
  open: IssueRow[]
  ready: number | null
}

export type Gadget = { id: number; title: string; kind: string; query: string; groupBy: string | null; across: string | null }

export type DashboardView = { id: number; name: string; mine: boolean; ownerName: string }

export type GadgetData = { gadget: Gadget; total: number; issues: IssueRow[]; buckets: { label: string; count: number }[]; columns: string[]; lines: { label: string; total: number; counts: number[] }[]; weeks: { at: number; created: number; resolved: number }[]; sprints: { id: number; name: string; project: string; endsAt: number | null; issues: number; done: number; points: number; pointsDone: number }[]; burndown: Report['burndown']; days: { at: number; issues: number; days: number | null }[]; stays: { status: string; issues: number; days: number }[]; ahead: { id: number; name: string; project: string; projectKey: string; date: string | null; issues: number; done: number }[]; changes: OverviewData['changes']; error: string | null }

export type RuleAction = { kind: string; argument: string }
export type RuleStep = { scope: string; query: string; otherwise: boolean; actions: RuleAction[] }
export type Rule = { id: number; name: string; event: string; also: string[]; toStatusId: number | null; field: string | null; query: string; steps: RuleStep[]; days: number[]; hour: number; zone: string; enabled: boolean; projects: number[]; home: string | null }
export type Question = { field: string; title: string; needed: boolean; when?: { field: string; value: string } }
export type FormView = { id: number; name: string; intro: string; typeId: number; questions: Question[]; label: string; everyone: boolean; open: boolean; entries: number }
export type OfferedForm = { id: number; name: string; project: string; color: string }
export type AskedForm = { id: number; name: string; intro: string; project: string; questions: Question[]; fields: OwnField[]; components: { id: number; name: string }[]; entries: { key: string; summary: string; at: number; status: string; category: string }[]; open: boolean; inside: boolean }
export type RuleLine = { id: number; ruleId: number; key: string; at: number; outcome: 'done' | 'none' | 'failed'; detail: string; gone: boolean }

export type Share = { id: number; userId: string | null; groupId: string | null; everyone: boolean; name: string }

export type Candidates = { people: Person[]; groups: Person[] }

export type CalendarData = { view: string; day: string; issues: IssueRow[]; cut: boolean; undated: IssueRow[]; undatedTotal: number; sprints: Sprint[]; releases: { id: number; projectId?: number; name: string; date: string; released: boolean }[] }

export type SummaryCell = { status: number; kind: number; priority: number; person: string; name: string | null; count: number; completed: number; updated: number; created: number; due: number }

export type OverviewData = {
  cells: SummaryCell[]
  labels: string[]
  components: { name: string; lead: string | null; open: number; total: number }[]
  epics: { id: number; key: string; summary: string; progress: { total: number; done: number } }[]
  changes: { key: string; summary: string; kind: number; priority: number; person: string; change: PanelData['detail']['activity'][number] }[]
}
