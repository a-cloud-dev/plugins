export type Answer = { id: number; form: number; code: string; person: string | null; sent_at: string | null; changed_at: string | null; given: unknown }
export type NewAnswer = { form: number; code: string; person?: string | null; sent_at?: string | null; changed_at?: string | null; given: unknown }
export type AnswerFile = { id: number; answer: number; item: string; name: string; blob: string }
export type NewAnswerFile = { answer: number; item: string; name: string; blob: string }
export type Brand = { id: number; owner: string; name: string; colour: string; logo: string | null; picture: string | null; closing: string; standard: boolean }
export type NewBrand = { owner: string; name: string; colour: string; logo?: string | null; picture?: string | null; closing: string; standard?: boolean }
export type Copied = { id: number; follower: number; file: number }
export type NewCopied = { follower: number; file: number }
export type Crowd = { id: number; form: number; people: unknown }
export type NewCrowd = { form: number; people: unknown }
export type Follower = { id: number; form: number; person: string; tell: string; told: number; folder: string | null; file: string | null; files: boolean; news: number; rev: number }
export type NewFollower = { form: number; person: string; tell: string; told: number; folder?: string | null; file?: string | null; files?: boolean; news: number; rev: number }
export type Form = { id: number; owner: string; title: string; head: unknown; paper: unknown; retired: unknown; rules: unknown; brand: number | null; state: string; wide: boolean; rev: number; news: number; created_at: string; edited_at: string; deleted_at: string | null }
export type NewForm = { owner: string; title: string; head: unknown; paper: unknown; retired: unknown; rules: unknown; brand?: number | null; state: string; wide?: boolean; rev: number; news: number; created_at: string; edited_at: string; deleted_at?: string | null }
export type Picture = { id: number; form: number; blob: string }
export type NewPicture = { form: number; blob: string }
export type Answers = { frame: Frame; part: string; names: boolean; total: number; from: number; item: string; is: string; items: Array<Item>; linked: Linked | null; tell: string; summary: Array<Summed>; rows: Array<AnswerRow> }
export type Brands = { brands: Array<BrandRow>; administrator: boolean }
export type Edit = { frame: Frame; sheets: Sheets; rules: Rules; brand: Dress | null; brands: Array<Named> }
export type Fill = { id: number; head: Head; brand: Dress | null; items: Array<Item>; left: Record<string, number>; door: Door; from: string | null; closed: string; names: boolean; once: boolean; progress: boolean; answered: boolean }
export type Home = { part: string; q: string; from: number; total: number; forms: Array<FormRow> }
export type Look = { frame: Frame; head: Head; brand: Dress | null; items: Array<Item>; rules: Rules; left: Record<string, number> }
export type Settings = { frame: Frame; rules: Rules; answered: boolean }
export type Frame = { id: number; title: string; state: string; edit: boolean; share: boolean; answers: boolean; owner: boolean }
export type Item = { id: string; kind: unknown; title: string; hint: string; needed: boolean; options: Array<Choice>; other: boolean; mixed: boolean; rows: Array<Line>; many: boolean; low: number; high: number; low_words: string; high_words: string; check: Check; when: When; next: string; points: number; right: Array<string>; praise: string; correction: string; picture: number | null }
export type Linked = { node: string; name: string; stale: boolean }
export type Summed = { id: string; kind: unknown; title: string; answered: number; average: number | null; bars: Array<Bar>; lanes: Array<Lane>; words: Array<string> }
export type AnswerRow = { code: string; name: string | null; sent_at: string | null; said: Array<Said> }
export type BrandRow = { id: number; name: string; colour: string; closing: string; logo: boolean; picture: boolean; edit: boolean; share: boolean; mine: boolean; standard: boolean }
export type Sheets = { rev: number; head: Head; items: Array<Item> }
export type Rules = { names: boolean; once: boolean; change: boolean; from: string | null; until: string | null; most: number | null; closed: string; thanks: string; progress: boolean; quiz: boolean; marks_now: boolean; approval: boolean }
export type Dress = { id: number; colour: string; logo: boolean; picture: boolean; closing: string }
export type Named = { id: number; name: string }
export type Head = { title: string; intro: string; colour: string; picture: number | null; position: number; logo: number | null }
export type Door = "open" | "early" | "closed" | "full"
export type FormRow = { id: number; title: string; state: string; edited_at: string; mine: boolean }
export type Choice = { id: string; text: string; places: number | null; goto: string }
export type Line = { id: string; text: string }
export type Check = { low: string; high: string; whole: boolean; like: string; mask: string; words: string }
export type When = { item: string; any: Array<string> }
export type Bar = { label: string; count: number }
export type Lane = { label: string; counts: Array<number> }
export type Said = { item: string; title: string; words: string; files: Array<unknown> }

export type GetPath = '/' | '/brands' | `/brands/${string}/people` | `/f/${string}` | `/forms/${string}` | `/forms/${string}/answers` | `/forms/${string}/export` | `/forms/${string}/look` | `/forms/${string}/people` | `/forms/${string}/people/find` | `/forms/${string}/settings` | '/people'
export type PostPath = '/brands' | `/f/${string}` | '/forms' | `/forms/${string}/back` | `/forms/${string}/copy` | `/forms/${string}/pictures` | `/forms/${string}/save` | `/forms/${string}/table`
export type PutPath = `/brands/${string}` | `/brands/${string}/logo` | `/brands/${string}/people` | `/brands/${string}/picture` | `/brands/${string}/standard` | `/brands/${string}/wide` | `/forms/${string}/brand` | `/forms/${string}/paper` | `/forms/${string}/people` | `/forms/${string}/rules` | `/forms/${string}/state` | `/forms/${string}/table` | `/forms/${string}/tell` | `/forms/${string}/wide`
export type DeletePath = `/bin/${string}` | `/brands/${string}` | `/forms/${string}` | `/forms/${string}/answers/${string}` | `/forms/${string}/table`

export const get = (path: GetPath): GetPath => path
export const post = (path: PostPath): PostPath => path
export const put = (path: PutPath): PutPath => path
export const remove = (path: DeletePath): DeletePath => path
