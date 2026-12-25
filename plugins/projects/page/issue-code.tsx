import { Button, IconButton, List, Row, Stack, Text, useState, type Mark, type Signal } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { dateTime, useText } from './model.ts'
import type { CodeItem, CodePlace, Detail } from './types.ts'

const ORDER = ['deploy', 'pull', 'build', 'branch', 'commit']
const AT_FIRST = 6
const LONGEST_BRANCH = 60
const HASH = 8

const SIGNALS: Record<string, Signal> = { open: 'blue', draft: 'gray', merged: 'violet', closed: 'red', running: 'amber', passed: 'green', failed: 'red', stopped: 'gray' }

export function branchName(key: string, summary: string): string {
  const plain = summary.toLowerCase().replaceAll('ß', 'ss').replaceAll('ä', 'ae').replaceAll('ö', 'oe').replaceAll('ü', 'ue').normalize('NFD').replace(/\p{M}/gu, '')
  return `${key}-${plain.replace(/[^a-z0-9]+/g, '-')}`.slice(0, LONGEST_BRANCH).replace(/-+$/, '')
}

function branchPage({ kind, page }: CodePlace, name: string): `https://${string}` | undefined {
  if (!page.startsWith('https://')) return undefined
  const address = page as `https://${string}`
  return kind === 'gitlab' ? `${address}/-/branches/new?branch_name=${encodeURIComponent(name)}` : `${address}/branches`
}

function lead({ kind, reference }: CodeItem): Mark {
  const text = kind === 'commit' ? reference.slice(0, HASH) : (/[#!]\d+$/.exec(reference)?.[0] ?? '')
  return { kind: 'text', text, tone: 'muted' }
}

function Line({ item }: { item: CodeItem }) {
  const t = useText()
  const { kind, url, state, author, title } = item
  const about = [t(`prj.code.kind.${kind}`), author, dateTime(item.at, t)].filter(Boolean).join(' · ')
  const numbered = kind === 'commit' || kind === 'pull'
  const signal = SIGNALS[state]
  return (
    <ListItem
      title={title || item.reference}
      description={about}
      leading={numbered ? [lead(item)] : undefined}
      trailing={signal && kind !== 'branch' ? [{ kind: 'chip', label: t(`prj.code.state.${state}`), signal }] : undefined}
      to={url === '' ? undefined : (url as `https://${string}`)}
    />
  )
}

export function Code({ detail }: { detail: Detail }) {
  const t = useText()
  const [all, setAll] = useState(false)
  if (detail.code.length === 0 && detail.codePlaces.length === 0) return null
  const name = branchName(detail.issue.key, detail.issue.summary)
  const hasBranch = detail.code.some(({ kind, state }) => kind === 'branch' && state === 'open')
  const pages = hasBranch ? [] : detail.codePlaces.flatMap((place) => branchPage(place, name) ?? [])
  const items = [...detail.code].sort((a, b) => ORDER.indexOf(a.kind) - ORDER.indexOf(b.kind) || b.at - a.at)
  return (
    <Stack gap={2}>
      <Text>{t('prj.code.title')}</Text>
      {items.length === 0 ? <Text tone="muted">{t('prj.code.empty', { key: detail.issue.key })}</Text> : (
        <List label={t('prj.code.title')}>
          {(all ? items : items.slice(0, AT_FIRST)).map((item) => <Line key={item.id} item={item} />)}
        </List>
      )}
      {pages.length === 0 ? null : (
        <Row wrap>
          {pages.map((page) => <Button key={page} variant="outlined" to={page}>{t('prj.code.newBranch')}</Button>)}
          <IconButton icon="copy" label={t('prj.code.branchName')} copy={name} />
        </Row>
      )}
      {all || items.length <= AT_FIRST ? null : <Row><Button variant="text" onPress={() => setAll(true)}>{t('prj.code.all', { n: items.length })}</Button></Row>}
    </Stack>
  )
}
