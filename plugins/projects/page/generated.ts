export type Activity = { id: number; issue_id: number; actor_id: string; at: number; field: string; old_value: string | null; new_value: string | null }
export type NewActivity = { issue_id: number; actor_id: string; at: number; field: string; old_value?: string | null; new_value?: string | null }
export type Attachment = { id: number; issue_id: number; file: unknown; added_by: string; created_at: number }
export type NewAttachment = { issue_id: number; file: unknown; added_by: string; created_at: number }
export type Board = { id: number; project_id: number | null; name: string; kind: string; query: string; settings: unknown; position: number }
export type NewBoard = { project_id?: number | null; name: string; kind: string; query: string; settings: unknown; position: number }
export type BoardColumn = { id: number; board_id: number; name: string; position: number; wip_limit: number | null }
export type NewBoardColumn = { board_id: number; name: string; position: number; wip_limit?: number | null }
export type ColumnStatus = { id: number; column_id: number; status_id: number }
export type NewColumnStatus = { column_id: number; status_id: number }
export type Comment = { id: number; issue_id: number; author_id: string; body: unknown; body_text: string; created_at: number; edited_at: number | null }
export type NewComment = { issue_id: number; author_id: string; body: unknown; body_text: string; created_at: number; edited_at?: number | null }
export type Component = { id: number; project_id: number; name: string }
export type NewComponent = { project_id: number; name: string }
export type CustomField = { id: number; project_id: number; name: string; kind: string; options: unknown }
export type NewCustomField = { project_id: number; name: string; kind: string; options: unknown }
export type FixVersion = { id: number; project_id: number; name: string; start_date: string | null; release_date: string | null; description: string; released: boolean; archived: boolean }
export type NewFixVersion = { project_id: number; name: string; start_date?: string | null; release_date?: string | null; description: string; released?: boolean; archived?: boolean }
export type Gadget = { id: number; user_id: string; title: string; kind: string; query: string; group_by: string | null; position: number; created_at: number }
export type NewGadget = { user_id: string; title: string; kind: string; query: string; group_by?: string | null; position: number; created_at: number }
export type Issue = { id: number; project_id: number; number: number; type_id: number; summary: string; description: unknown | null; description_text: string; status_id: number; resolution: string | null; priority: number; assignee_id: string | null; reporter_id: string | null; start_date: string | null; due_date: string | null; points: number | null; original_estimate: number | null; remaining_estimate: number | null; parent_id: number | null; sprint_id: number | null; rank: string; labels: unknown; created_at: number; updated_at: number; resolved_at: number | null }
export type NewIssue = { project_id: number; number: number; type_id: number; summary: string; description?: unknown | null; description_text: string; status_id: number; resolution?: string | null; priority: number; assignee_id?: string | null; reporter_id?: string | null; start_date?: string | null; due_date?: string | null; points?: number | null; original_estimate?: number | null; remaining_estimate?: number | null; parent_id?: number | null; sprint_id?: number | null; rank: string; labels: unknown; created_at: number; updated_at: number; resolved_at?: number | null }
export type IssueComponent = { id: number; issue_id: number; component_id: number }
export type NewIssueComponent = { issue_id: number; component_id: number }
export type IssueLink = { id: number; from_id: number; to_id: number; kind: string }
export type NewIssueLink = { from_id: number; to_id: number; kind: string }
export type IssueType = { id: number; project_id: number; name: string; icon: string; color: string; level: number; position: number }
export type NewIssueType = { project_id: number; name: string; icon: string; color: string; level: number; position: number }
export type IssueValue = { id: number; issue_id: number; field_id: number; value: unknown }
export type NewIssueValue = { issue_id: number; field_id: number; value: unknown }
export type IssueVersion = { id: number; issue_id: number; version_id: number }
export type NewIssueVersion = { issue_id: number; version_id: number }
export type IssueView = { id: number; user_id: string; issue_id: number; viewed_at: number }
export type NewIssueView = { user_id: string; issue_id: number; viewed_at: number }
export type Project = { id: number; key: string; name: string; description: string; lead_id: string | null; color: string; kind: string; issue_counter: number; created_by: string; created_at: number; archived_at: number | null }
export type NewProject = { key: string; name: string; description: string; lead_id?: string | null; color: string; kind: string; issue_counter: number; created_by: string; created_at: number; archived_at?: number | null }
export type ProjectStar = { id: number; project_id: number; user_id: string }
export type NewProjectStar = { project_id: number; user_id: string }
export type Reminder = { id: number; user_id: string; issue_id: number; due_date: string }
export type NewReminder = { user_id: string; issue_id: number; due_date: string }
export type Rule = { id: number; project_id: number; name: string; event: string; to_status_id: number | null; action: string; argument: string; created_by: string; created_at: number }
export type NewRule = { project_id: number; name: string; event: string; to_status_id?: number | null; action: string; argument: string; created_by: string; created_at: number }
export type SavedFilter = { id: number; owner_id: string; name: string; query: string; created_at: number }
export type NewSavedFilter = { owner_id: string; name: string; query: string; created_at: number }
export type Sprint = { id: number; project_id: number; board_id: number; name: string; goal: string; state: string; starts_at: number | null; ends_at: number | null; completed_at: number | null; committed_points: number | null; completed_points: number | null; created_at: number }
export type NewSprint = { project_id: number; board_id: number; name: string; goal: string; state: string; starts_at?: number | null; ends_at?: number | null; completed_at?: number | null; committed_points?: number | null; completed_points?: number | null; created_at: number }
export type Status = { id: number; project_id: number; name: string; category: string; position: number }
export type NewStatus = { project_id: number; name: string; category: string; position: number }
export type StatusLog = { id: number; issue_id: number; status_id: number; category: string; at: number }
export type NewStatusLog = { issue_id: number; status_id: number; category: string; at: number }
export type Transition = { id: number; project_id: number; name: string; from_status_id: number | null; to_status_id: number }
export type NewTransition = { project_id: number; name: string; from_status_id?: number | null; to_status_id: number }
export type Watcher = { id: number; issue_id: number; user_id: string }
export type NewWatcher = { issue_id: number; user_id: string }
export type Worklog = { id: number; issue_id: number; user_id: string; minutes: number; worked_on: string; note: string; created_at: number }
export type NewWorklog = { issue_id: number; user_id: string; minutes: number; worked_on: string; note: string; created_at: number }

export type GetPath = '/' | '/dashboard' | '/directory' | `/filters/${string}/candidates` | `/filters/${string}/shares` | `/options/${string}` | '/quick' | '/search' | `/${string}/backlog` | `/${string}/board` | `/${string}/candidates` | `/${string}/issues` | `/${string}/issues/${string}` | `/${string}/people` | `/${string}/releases` | `/${string}/reports` | `/${string}/roadmap` | `/${string}/settings`
export type PostPath = '/bulk' | '/dashboard/gadgets' | '/filters' | `/filters/${string}/shares` | `/issues/${string}/attachments` | `/issues/${string}/comments` | `/issues/${string}/links` | `/issues/${string}/move` | `/issues/${string}/worklogs` | '/projects' | `/${string}/config` | `/${string}/import` | `/${string}/issues` | `/${string}/rules` | `/${string}/sprints`
export type PutPath = `/comments/${string}` | `/filters/${string}` | `/issues/${string}/watch` | `/projects/${string}` | `/projects/${string}/star` | `/${string}/members`
export type PatchPath = `/issues/${string}`
export type DeletePath = `/attachments/${string}` | `/comments/${string}` | `/dashboard/gadgets/${string}` | `/filters/${string}` | `/filters/${string}/shares/${string}` | `/issues/${string}` | `/links/${string}` | `/projects/${string}` | `/rules/${string}` | `/worklogs/${string}` | `/${string}/members/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const patch = (path: PatchPath): PatchPath => path
export const remove = (path: DeletePath): DeletePath => path
