import { get } from './generated.ts'

type Asked = { q?: string; offset?: number; issue?: string; exported?: boolean }

export function listAddress(path: string, { q = '', offset = 0, issue = '', exported = false }: Asked): ReturnType<typeof get> {
  const parts = [q === '' ? '' : `q=${encodeURIComponent(q)}`, offset > 0 ? `offset=${offset}` : '', issue === '' ? '' : `issue=${issue}`, exported ? 'export=1' : ''].filter(Boolean)
  return get((parts.length === 0 ? path : `${path}?${parts.join('&')}`) as '/search')
}

export function issueAddress(projectKey: string, key: string) {
  return get(`/${projectKey}/issues/${key}`)
}

export function boardAddress(projectKey: string, asked: { board?: number; quick?: number[]; issue?: string }) {
  const quick = asked.quick ?? []
  const parts = [asked.board === undefined ? '' : `board=${asked.board}`, quick.length === 0 ? '' : `quick=${quick.join('.')}`, asked.issue === undefined ? '' : `issue=${asked.issue}`].filter(Boolean)
  return get((parts.length === 0 ? `/${projectKey}/board` : `/${projectKey}/board?${parts.join('&')}`) as `/${string}/board`)
}
