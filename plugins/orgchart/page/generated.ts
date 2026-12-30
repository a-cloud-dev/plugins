export type Change = { id: number; chart: number; seat: number; step: string; action: string; by: string; by_name: string; at: string; before: unknown | null; after: unknown; undone: boolean }
export type NewChange = { chart: number; seat: number; step: string; action: string; by: string; by_name: string; at: string; before?: unknown | null; after: unknown; undone?: boolean }
export type Chart = { id: number; name: string; owner: string; zone: string; leads_edit: boolean; own_details: boolean; hidden: unknown; named_on: string; made_at: string }
export type NewChart = { name: string; owner: string; zone: string; leads_edit?: boolean; own_details?: boolean; hidden: unknown; named_on: string; made_at: string }
export type Filed = { id: number; chart: number; person: string; kind: string; folder: string; file: string; name: string }
export type NewFiled = { chart: number; person: string; kind: string; folder: string; file: string; name: string }
export type Holder = { id: number; chart: number; seat: number; person: string | null; rank: number; name: string; address: string; phone: string; place: string; since: string }
export type NewHolder = { chart: number; seat: number; person?: string | null; rank: number; name: string; address: string; phone: string; place: string; since: string }
export type Import = { id: number; chart: number; person: string; name: string; blob: string; step: string; taken: number; joined: unknown; made_at: string }
export type NewImport = { chart: number; person: string; name: string; blob: string; step: string; taken: number; joined: unknown; made_at: string }
export type Offered = { id: number; chart: number; person: string; blob: string; made_at: string }
export type NewOffered = { chart: number; person: string; blob: string; made_at: string }
export type Planned = { id: number; chart: number; day: string; seat: number | null; patch: unknown; by: string; by_name: string; made_at: string; problem: string }
export type NewPlanned = { chart: number; day: string; seat?: number | null; patch: unknown; by: string; by_name: string; made_at: string; problem: string }
export type Profile = { id: number; chart: number; person: string; title: string; department: string }
export type NewProfile = { chart: number; person: string; title: string; department: string }
export type Seat = { id: number; chart: number; lead: number | null; second: number | null; deputy: number | null; title: string; department: string; place: string; roles: unknown; gone: boolean }
export type NewSeat = { chart: number; lead?: number | null; second?: number | null; deputy?: number | null; title: string; department: string; place: string; roles: unknown; gone?: boolean }
export type Board = { frame: Frame; show: string; at: number | null; columns: Columns; card: Card | null }
export type Changes = { frame: Frame; steps: Steps; ahead: Array<Ahead> }
export type Exchange = { frame: Frame; preview: Preview | null }
export type Export = { frame: Frame; columns: Columns; from: number | null; kept: Array<InFiles>; made: boolean }
export type Settings = { frame: Frame; leads_edit: boolean; own_details: boolean; hidden: Array<string>; access: Access }
export type Start = { is_administrator: boolean }
export type Frame = { id: number; name: string; charts: Array<ChartName>; is_administrator: boolean; may_edit: boolean; may_share: boolean; part: string; own: number | null; today: string }
export type Columns = { ids: Array<number>; leads: Array<number>; seconds: Array<number>; names: Array<string>; titles: Array<number>; departments: Array<number>; places: Array<number>; roles: Array<number>; words: Array<string>; mine: Array<number>; total: number; stamp: number }
export type Card = { seat: number; title: string; department: string; place: string; roles: Array<string>; holders: Array<Sitting>; lead: Named | null; second: Named | null; deputy: Named | null; stands_in: Array<Named>; may_change: boolean; is_own: boolean; mine: number | null; may_own: boolean; waiting: Array<Waiting> }
export type Steps = { steps: Array<Step>; next: number | null }
export type Ahead = { id: number; seat: number | null; day: string; label: string; by: string; problem: string; may_cancel: boolean; differences: Array<Difference> }
export type Preview = { id: number; name: string; step: string; taken: number; rows: number; added: Array<ImportLine>; added_count: number; changed: Array<ImportLine>; changed_count: number; same_count: number; doubles: Array<Double>; double_count: number; problems: Array<Problem>; problem_count: number }
export type InFiles = { kind: string; file: string; name: string }
export type Access = { owner: Entry | null; entries: Array<Entry> }
export type ChartName = { id: number; name: string }
export type Sitting = { person: string | null; name: string; address: string; phone: string; place: string; since: string }
export type Named = { seat: number; label: string; title: string }
export type Waiting = { id: number; day: string; by: string; problem: string; may_cancel: boolean }
export type Step = { step: string; last: number; action: string; by: string; at: string; count: number; undone: boolean; lines: Array<ChangeLine> }
export type Difference = { field: string; before: string; after: string }
export type ImportLine = { line: number; label: string; title: string; differences: Array<Difference> }
export type Double = { line: number; name: string; address: string; seat: number; title: string; held: string; joined: boolean }
export type Problem = { line: number; kind: string; value: string }
export type Entry = { id: string; title: string; group: boolean; role: string }
export type ChangeLine = { seat: number; label: string; kind: string; differences: Array<Difference> }

export type GetPath = '/' | `/c/${string}` | `/c/${string}/access` | `/c/${string}/changes` | `/c/${string}/changes/earlier` | `/c/${string}/columns` | `/c/${string}/export` | `/c/${string}/import` | `/c/${string}/import/${string}` | `/c/${string}/people` | `/c/${string}/seats/${string}` | `/c/${string}/settings`
export type PostPath = `/c/${string}/export` | `/c/${string}/export/files` | `/c/${string}/import` | `/c/${string}/import/${string}` | `/c/${string}/seats` | `/c/${string}/undo` | '/charts'
export type PutPath = `/c/${string}/access` | `/c/${string}/import/${string}/same` | `/c/${string}/me` | `/c/${string}/seats/${string}` | `/c/${string}/settings`
export type DeletePath = `/c/${string}` | `/c/${string}/import/${string}` | `/c/${string}/planned/${string}` | `/c/${string}/seats/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
