export type Form = { id: number; owner: string; title: string; head: unknown; paper: unknown; retired: unknown; rules: unknown; state: string; wide: boolean; rev: number; created_at: string; edited_at: string; deleted_at: string | null }
export type NewForm = { owner: string; title: string; head: unknown; paper: unknown; retired: unknown; rules: unknown; state: string; wide?: boolean; rev: number; created_at: string; edited_at: string; deleted_at?: string | null }
export type Picture = { id: number; form: number; blob: string }
export type NewPicture = { form: number; blob: string }
export type Edit = { frame: Frame; sheets: Sheets; rules: Rules }
export type Home = { part: string; q: string; from: number; total: number; forms: Array<FormRow> }
export type Look = { frame: Frame; head: Head; items: Array<Item>; rules: Rules; left: Record<string, number> }
export type Frame = { id: number; title: string; state: string; edit: boolean; share: boolean; answers: boolean; owner: boolean }
export type Sheets = { rev: number; head: Head; items: Array<Item> }
export type Rules = { names: boolean; once: boolean; change: boolean; from: string | null; until: string | null; most: number | null; closed: string; thanks: string; progress: boolean; quiz: boolean; marks_now: boolean; approval: boolean }
export type FormRow = { id: number; title: string; state: string; edited_at: string; mine: boolean }
export type Head = { title: string; intro: string; colour: string; picture: number | null; position: number; logo: number | null }
export type Item = { id: string; kind: Kind; title: string; hint: string; needed: boolean; options: Array<Choice>; other: boolean; mixed: boolean; rows: Array<Line>; many: boolean; low: number; high: number; low_words: string; high_words: string; check: Check; when: When; next: string; points: number; right: Array<string>; praise: string; correction: string; picture: number | null }
export type Kind = "short" | "long" | "one" | "many" | "drop" | "scale" | "stars" | "grid" | "number" | "date" | "time" | "address" | "file" | "text" | "picture" | "section"
export type Choice = { id: string; text: string; places: number | null; goto: string }
export type Line = { id: string; text: string }
export type Check = { low: string; high: string; whole: boolean; like: string; mask: string; words: string }
export type When = { item: string; any: Array<string> }

export type GetPath = '/' | `/forms/${string}` | `/forms/${string}/look`
export type PostPath = '/forms' | `/forms/${string}/back` | `/forms/${string}/copy` | `/forms/${string}/pictures`
export type PutPath = `/forms/${string}/paper` | `/forms/${string}/state`
export type DeletePath = `/bin/${string}` | `/forms/${string}`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
