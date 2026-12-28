import { get } from './generated.ts'
import type { BacklogAsked } from './types.ts'

export type Exported = 'csv' | 'excel' | 'whole' | ''

type Asked = { q?: string; offset?: number; issue?: string; exported?: Exported; keep?: readonly number[] }

export function listAddress(path: string, { q = '', offset = 0, issue = '', exported = '', keep = [] }: Asked): ReturnType<typeof get> {
  const parts = [q === '' ? '' : `q=${encodeURIComponent(q)}`, offset > 0 ? `offset=${offset}` : '', issue === '' ? '' : `issue=${issue}`, exported === '' ? '' : `export=${exported}`, keep.length === 0 ? '' : `keep=${keep.join('.')}`].filter(Boolean)
  return get((parts.length === 0 ? path : `${path}?${parts.join('&')}`) as '/search')
}

export function issueAddress(projectKey: string, key: string) {
  return get(`/${projectKey}/issues/${key}`)
}

export function packAddress(key: string) {
  return get(`/${key.replace(/-\d+$/, '')}/issues/${key}?pack=true` as `/${string}/issues/${string}`)
}

export function boardAddress(projectKey: string, asked: { board?: number; quick?: number[]; only?: string; issue?: string }) {
  const quick = asked.quick ?? []
  const parts = [asked.board === undefined ? '' : `board=${asked.board}`, quick.length === 0 ? '' : `quick=${quick.join('.')}`, asked.only ? `only=${encodeURIComponent(asked.only)}` : '', asked.issue === undefined ? '' : `issue=${asked.issue}`].filter(Boolean)
  return get((parts.length === 0 ? `/${projectKey}/board` : `/${projectKey}/board?${parts.join('&')}`) as `/${string}/board`)
}

const PORTION = 100

export function backlogAddress(projectKey: string, asked: BacklogAsked, issue?: string, keep: readonly number[] = []) {
  const text = asked.text.trim()
  const parts = [text === '' ? '' : `text=${encodeURIComponent(text)}`, asked.mine ? 'mine=true' : '', asked.epic === '' ? '' : `epic=${asked.epic}`, asked.version === 0 ? '' : `version=${asked.version}`, asked.shown > PORTION ? `shown=${asked.shown}` : '', issue === undefined ? '' : `issue=${issue}`, keep.length === 0 ? '' : `keep=${keep.join('.')}`].filter(Boolean)
  return get((parts.length === 0 ? `/${projectKey}/backlog` : `/${projectKey}/backlog?${parts.join('&')}`) as `/${string}/backlog`)
}

export function goalsAddress(closed: boolean, goal?: number): '/goals' {
  const parts = [...(closed ? ['closed=true'] : []), ...(goal ? [`goal=${goal}`] : [])]
  return `/goals${parts.length === 0 ? '' : '?'}${parts.join('&')}` as '/goals'
}
