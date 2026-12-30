import { useCall, useFormat, useLocale, useRef, useState, useT, useVisit, type IconName } from '@a-cloud/ui'
import { get, post } from './generated.ts'
import { fieldsOf } from './picture.ts'

const LONGEST = 200

type Hint = { kind: string; label: string; path: string; words: string; count: number }
const ICONS: Readonly<Record<string, IconName>> = { person: 'user', album: 'picture', folder: 'folder', place: 'flag', camera: 'eye' }

const isHint = (data: unknown): data is Hint => 'kind' in fieldsOf(data) && 'label' in fieldsOf(data)

export function useSearching(query: string) {
  const t = useT()
  const { many } = useFormat()
  const locale = useLocale()
  const visit = useVisit()
  const call = useCall()
  const [hints, setHints] = useState<Hint[]>([])
  const latest = useRef('')

  const search = (words: string) => {
    const wanted = words.trim().slice(0, LONGEST)
    void (wanted === '' ? visit('get', '/') : visit('get', get('/search'), { q: wanted }))
  }
  const follow = async (words: string) => {
    latest.current = words
    if (words.trim() === '') return setHints([])
    const { data } = await call('post', post('/hints'), { words: words.slice(0, LONGEST), german: locale.startsWith('de') })
    if (latest.current === words) setHints(Array.isArray(data) ? data.filter(isHint) : [])
  }
  const choose = (id: string) => {
    const hint = hints[Number(id)]
    if (!hint) return
    if (hint.path === '') search(hint.words)
    else void visit('get', hint.path)
  }
  const noteOf = ({ kind, count }: Hint) => (Number(count) > 0 ? many('faces.pictures', Number(count)) : t(`search.${kind}`))
  return {
    search: { placeholder: t('search'), value: query, hits: hints.map((hint, index) => ({ id: String(index), label: hint.label, note: noteOf(hint), icon: ICONS[hint.kind] ?? 'search' })) },
    onSearch: search,
    onSearchChange: (words: string) => void follow(words),
    onCommand: choose,
  }
}
