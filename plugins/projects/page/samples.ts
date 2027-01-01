import type { openPage } from '@a-cloud/ui/testing'

export const project = { id: 1, key: 'WEB', name: 'Website', leadName: 'Maya', color: '#4f5bd5', kind: 'kanban', archived: false, starred: false, role: 3, rights: { comment: 2, sprints: 3, archive: 3, remove: 3 }, openIssues: 2, description: '', leadId: 'maya' }
export const frame = { me: 'maya', projects: [project], filters: [], keys: true }
export const config = {
  types: [{ id: 1, name: 'Task', icon: 'task_alt', color: '#1a73e8', level: 1 }],
  statuses: [
    { id: 10, name: 'To Do', category: 'todo', position: 0 },
    { id: 11, name: 'Done', category: 'done', position: 1 },
  ],
  columns: [
    { id: 100, name: 'To Do', position: 0, wipLimit: null, statusIds: [10] },
    { id: 101, name: 'Done', position: 1, wipLimit: 2, statusIds: [11] },
  ],
  components: [],
  versions: [],
  fields: [],
  transitions: [],
  members: [],
  sprints: [],
  security: [{ id: 3, name: 'Board only', standard: false, least: 3, people: [] }],
}
export const issue = (id: number, statusId: number, assigneeId: string | null) => ({
  id, key: `WEB-${id}`, projectId: 1, projectKey: 'WEB', createdAt: 0, summary: `Issue ${id}`, typeId: 1, statusId, priority: 3, assigneeId, assigneeName: assigneeId, dueDate: null, startDate: null,
  points: null, parentId: null, parentKey: null, parentSummary: null, labels: [], sprintId: null, securityId: null, teamId: null, teamName: null, resolved: false, flagged: false, archived: false, updatedAt: 0,
})
export const OWN = { from: null, key: null, with: [], hidden: 0 }
export const setup = { id: 5, name: 'Website', kind: 'kanban', query: '', settings: { everywhere: false, swimlane: 'none', cardFields: ['priority', 'points'], quickFilters: [{ name: 'Urgent', query: 'priority = Highest' }], lanes: [], colourBy: 'none', colours: [] } }
export const board = { frame, project, config, boards: [{ id: 5, name: 'Website', kind: 'kanban' }], quick: [], board: { setup, types: [], placed: [], since: [], columns: config.columns, issues: [issue(1, 10, 'maya'), issue(2, 10, null), issue(3, 11, null)], sprints: [] }, panel: null }

export const detail = {
  issue: issue(1, 10, null), description: null, originalEstimate: null, remainingEstimate: null, timeSpent: 0, goals: [], sprintName: null, rules: [], worklogs: [], componentIds: [], versionIds: [], affectedIds: [], resolution: null, values: {},
  links: [], webLinks: [], code: [], codePlaces: [], watchers: [], watching: false, votes: 0, voted: false, attachments: [], subtasks: [], comments: [], activity: [], transitions: [], mayEdit: true, reporterName: 'Maya',
}
export const picks = { labels: ['harbour'], parents: [{ id: 4, key: 'WEB-4', summary: 'Launch' }], teams: [] }
export const panel = { me: 'maya', detail, project, config, people: [] }

type Page = Awaited<ReturnType<typeof openPage>>
const menuOf = (page: Page, label: string) => page.find('Menu', label)
export const choices = (items: ReturnType<typeof menuOf>['props']['items'] = []) => items.flatMap((item) => ('begin' in item ? [] : [item]))
export const openPart = (page: Page, part: string) => page.press(page.all('ListItem').find((row) => row.props.id === `part-${part}`)!)
