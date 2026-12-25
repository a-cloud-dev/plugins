import { List, Stack, TextField, useCall, useRef, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { get } from './generated.ts'
import { useText } from './model.ts'

export type Hit = { id: number; key: string; summary: string }

type IssueSearchProps = { label: string; value: string; error?: string | undefined; without: string; isFirst?: boolean; onChange: (key: string, hit?: Hit) => void }

export function IssueSearch({ label, value, error, without, isFirst = false, onChange }: IssueSearchProps) {
  const t = useText()
  const call = useCall()
  const latest = useRef('')
  const [text, setText] = useState(value)
  const [hits, setHits] = useState<Hit[]>([])
  const search = async (typed: string) => {
    const words = typed.trim()
    setText(typed)
    latest.current = words
    onChange(/^[a-z][a-z0-9]*-\d+$/i.test(words) ? words.toUpperCase() : '')
    if (words === '') return setHits([])
    const { data } = await call('get', get(`/quick?q=${encodeURIComponent(words)}` as '/quick'))
    if (latest.current === words) setHits(((data as Hit[] | undefined) ?? []).filter((hit) => hit.key !== without))
  }
  const choose = (hit: Hit) => {
    setText(`${hit.key} ${hit.summary}`)
    setHits([])
    onChange(hit.key, hit)
  }
  return (
    <Stack gap={1}>
      <TextField label={label} required autoFocus={value === '' && !isFirst} value={text} error={error} hint={t('prj.link.hint')} onChange={(typed) => void search(typed)} />
      {hits.length > 0 ? (
        <List label={label}>
          {hits.map((hit) => <ListItem key={hit.id} title={hit.summary.slice(0, 500)} leading={[{ kind: 'text', text: hit.key, tone: 'muted' }]} onPress={() => choose(hit)} />)}
        </List>
      ) : null}
    </Stack>
  )
}
