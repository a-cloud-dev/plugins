import { Button, Callout, Dialog, FilePicker, Row as Line, Stack, Text, TextField, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { get, post, remove, type Proposal, type Row, type Shelf } from '../generated.ts'
import { PARTS, USUAL, usePattern } from './pattern.ts'
import type { Browsing } from './useShelf.ts'

const PAUSE = 400
const TRIED = 3

type Folder = { id: string; name: string }

export function useGoes(base: string) {
  const t = useT()
  const { fill } = useFormat()
  const names = (fields: Proposal['open']) => fields.map((field) => t(field)).join(', ')
  return {
    pathOf: ({ folders, name }: Proposal) => [base, ...folders, name].filter(Boolean).join(' / '),
    hintOf: ({ standing, missing, open }: Proposal) => {
      if (standing === 'missing') return missing.length > 0 ? fill('filing.missing', { fields: names(missing) }) : t('filing.nameless')
      if (standing === 'there') return t('filing.there')
      if (standing === 'locked') return t('filing.locked')
      return open.length > 0 ? fill('filing.open', { fields: names(open) }) : ''
    },
  }
}

export function Goes({ proposal, base }: { proposal: Proposal; base: string }) {
  const { pathOf, hintOf } = useGoes(base)
  const hint = hintOf(proposal)
  return (
    <Stack gap={1}>
      {proposal.standing === 'missing' ? null : <Text>{pathOf(proposal)}</Text>}
      {hint ? <Text tone="muted" size="small">{hint}</Text> : null}
    </Stack>
  )
}

export function FilingOf({ row, shelf }: { row: Row; shelf: Shelf }) {
  const t = useT()
  if (!row.filing || !shelf.filing) return null
  return (
    <Stack gap={1}>
      <Text tone="muted">{t('filing.proposal')}</Text>
      <Goes proposal={row.filing} base={shelf.filing.name} />
    </Stack>
  )
}

export function FilingList({ rows, base, onClose }: { rows: Row[]; base: string; onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('filing.proposal')} open onClose={onClose}>
      <Stack gap={4}>
        <Callout tone="info">{t('filing.still')}</Callout>
        {rows.map((row) => (row.filing ? (
          <Stack key={row.id} gap={1}>
            <Text tone="muted">{row.name}</Text>
            <Goes proposal={row.filing} base={base} />
          </Stack>
        ) : null))}
      </Stack>
    </Dialog>
  )
}

const knownOf = ({ sender, kind, about }: Row): number => [sender ?? about.named, kind ?? about.class, about.dated || null, about.number].filter((one) => one !== null).length

function useTried(text: string, isWrong: boolean, rows: Row[], browsing: Browsing) {
  const t = useT()
  const [tried, setTried] = useState<Proposal[]>([])
  const ids = [...rows].sort((one, other) => knownOf(other) - knownOf(one)).slice(0, TRIED).map(({ id }) => id).join(',')
  useEffect(() => {
    if (isWrong || ids === '') return
    let isLate = false
    const timer = setTimeout(async () => {
      const next = await browsing.act.ask<Proposal[]>('get', get('/filing/tried'), { pattern: text, language: t('language'), ids })
      if (next && !isLate) setTried(next)
    }, PAUSE)
    return () => {
      isLate = true
      clearTimeout(timer)
    }
  }, [text, isWrong, ids])
  return tried
}

export function FilingSetup({ shelf, browsing, onClose }: { shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const { shown, stored, wrongIn, wordOf } = usePattern()
  const [folder, setFolder] = useState<Folder | null>(null)
  const [isPicking, setPicking] = useState(false)
  const [text, setText] = useState(shown(shelf.filing?.pattern ?? USUAL))
  const { act } = browsing
  const wrong = wrongIn(text)
  const tried = useTried(stored(text), wrong !== '', shelf.rows, browsing)
  const base = folder?.name ?? shelf.filing?.name ?? ''
  const save = async () => {
    const sent = { folder: folder?.id ?? null, pattern: stored(text), language: t('language') }
    if (await act.run('post', post('/filing'), sent, { done: 'filing.kept' })) onClose()
  }
  const stop = async () => {
    if (await act.run('delete', remove('/filing'), {}, { done: 'filing.stopped' })) onClose()
  }
  const choose = async (id: string, mayWrite: boolean) => {
    setPicking(false)
    if (!mayWrite) return act.say(t('desk.locked'))
    const name = await act.ask<string>('get', get('/filing/folder'), { folder: id })
    if (name !== undefined) setFolder({ id, name })
  }
  return (
    <>
      <Dialog title={t('filing')} open={!isPicking} onClose={onClose} confirm={{ label: t('save'), disabled: wrong !== '' || base === '' }} onConfirm={() => void save()}>
        <Stack gap={4}>
          <Text tone="muted">{t('filing.text')}</Text>
          <Line gap={2} wrap>
            <Text>{base || t('filing.nowhere')}</Text>
            <Button onPress={() => setPicking(true)}>{t(base ? 'filing.other' : 'filing.choose')}</Button>
          </Line>
          <TextField label={t('filing.pattern')} value={text} error={wrong || undefined} hint={t('filing.hint')} onChange={setText} />
          <Line gap={1} wrap>
            {PARTS.map((part) => <Button key={part} variant="text" onPress={() => setText(`${text}{${wordOf(part)}}`)}>{wordOf(part)}</Button>)}
          </Line>
          {tried.length > 0 && !wrong ? (
            <Stack gap={2}>
              <Text tone="muted">{t('filing.tried')}</Text>
              {tried.map((proposal, at) => <Goes key={at} proposal={{ ...proposal, standing: proposal.standing === 'missing' ? 'missing' : 'ready', open: [] }} base={base} />)}
            </Stack>
          ) : null}
          <Callout tone="info">{t('filing.still')}</Callout>
          {shelf.filing ? <Button variant="text" onPress={() => void stop()}>{t('filing.stop')}</Button> : null}
        </Stack>
      </Dialog>
      <FilePicker label={t('filing.choose')} kind="folder" write="needed" open={isPicking} onClose={() => setPicking(false)} onChoose={({ id, write }) => void choose(String(id), write !== false)} />
    </>
  )
}
