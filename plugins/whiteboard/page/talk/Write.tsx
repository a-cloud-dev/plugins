import { Button, RichText, Row, Stack, useCall, useFound, useState, useT, type Doc } from '@a-cloud/ui'
import { get } from '../generated.ts'
import type { Talk } from './talk.ts'

type Hit = { id: string; name: string }
type Asked = { kind: 'mention' | 'issue'; query: string }
type Props = { id: string; label: string; send: string; talk: Talk; value?: Doc; isWanted?: boolean; onSend: (body: Doc) => Promise<boolean>; onCancel?: () => void }

const isHit = (one: unknown): one is Hit => typeof one === 'object' && one !== null && 'id' in one && 'name' in one
const hitsOf = (data: unknown): Hit[] => (Array.isArray(data) ? data.filter(isHit) : [])
export const isBlank = (doc: Doc | null): boolean => doc === null || !/"(text|userId)":/.test(JSON.stringify(doc))

function useMentions() {
  const call = useCall()
  return useFound(async ({ kind, query }: Asked) => {
    const { data } = kind === 'mention' ? await call('get', get('/people'), { words: query }) : { data: [] }
    const people = hitsOf(data)
    return { kind, query, hits: people.map(({ id, name }) => ({ id: Number(id), label: name, text: `@${name}` })) }
  })
}

export function Write({ id, label, send, talk, value, isWanted = false, onSend, onCancel }: Props) {
  const t = useT()
  const { found, onSearch } = useMentions()
  const [turn, setTurn] = useState(0)
  const [isBusy, setBusy] = useState(false)
  const doc = talk.drafts[id] ?? value ?? null
  const isEmpty = isBlank(doc)
  const submit = async () => {
    if (isBusy || doc === null || isEmpty) return
    setBusy(true)
    const isSent = await onSend(doc)
    setBusy(false)
    if (!isSent) return
    talk.keep(id, null)
    setTurn(turn + 1)
  }
  const cancel = () => {
    talk.keep(id, null)
    setTurn(turn + 1)
    onCancel?.()
  }
  return (
    <Stack gap={2}>
      <RichText key={`${id} ${turn} ${isWanted}`} variant="field" tools="marked" label={label} placeholder={label} value={doc} autoFocus={isWanted} found={found} onSearch={onSearch} onChange={(next) => talk.keep(id, isBlank(next) && value === undefined ? null : next)} />
      {isEmpty && !isWanted ? null : (
        <Row gap={2}>
          <Button variant="filled" disabled={isBusy || isEmpty} onPress={() => void submit()}>
            {send}
          </Button>
          <Button onPress={cancel}>{t('cancel')}</Button>
        </Row>
      )}
    </Stack>
  )
}
