type Named = { name: string }

export type Known = { statuses: Named[]; types: Named[]; sprints: Named[]; versions: (Named & { archived: boolean })[]; components: Named[] }

const FIELDS = ['project', 'key', 'type', 'status', 'statusCategory', 'assignee', 'reporter', 'priority', 'labels', 'component', 'fixVersion', 'sprint', 'text', 'summary', 'description', 'created', 'updated', 'resolved', 'due', 'start', 'resolution', 'parent', 'points', 'watcher']
const WORDS = ['AND', 'OR', 'ORDER BY']
const PRIORITY_NAMES = ['Highest', 'High', 'Medium', 'Low', 'Lowest']
const CATEGORIES = ['To Do', 'In Progress', 'Done']

export type Suggestion = { label: string; text: string }

function quoted(value: string): string {
  return /\s/.test(value) ? `"${value}"` : value
}

function valuesOf(field: string, config: Known | undefined): string[] {
  switch (field.toLowerCase()) {
    case 'status':
      return config?.statuses.map((status) => status.name) ?? []
    case 'statuscategory':
      return CATEGORIES
    case 'type':
    case 'issuetype':
      return config?.types.map((type) => type.name) ?? []
    case 'priority':
      return PRIORITY_NAMES
    case 'sprint':
      return config?.sprints.map((sprint) => sprint.name) ?? []
    case 'fixversion':
      return config?.versions.filter((version) => !version.archived).map((version) => version.name) ?? []
    case 'component':
      return config?.components.map((component) => component.name) ?? []
    case 'assignee':
    case 'reporter':
    case 'watcher':
      return ['currentUser()']
    default:
      return []
  }
}

function listSuggestions(text: string, config: Known | undefined): Suggestion[] | null {
  const list = /(\w+)\s+(?:not\s+)?in\s*\(([^)]*)$/i.exec(text)
  if (!list) return null
  const [, field = '', inside = ''] = list
  const cut = inside.lastIndexOf(',') + 1
  const done = inside.slice(0, cut)
  const partial = inside.slice(cut).trim().replace(/^"/, '')
  const taken = done.split(',').map((item) => item.trim().replace(/"/g, '').toLowerCase())
  const head = text.slice(0, text.length - inside.length + cut)
  return valuesOf(field, config)
    .filter((candidate) => candidate.toLowerCase().startsWith(partial.toLowerCase()) && !taken.includes(candidate.toLowerCase()))
    .slice(0, 8)
    .map((candidate) => ({ label: candidate, text: `${head}${cut > 0 ? ' ' : ''}${quoted(candidate)}` }))
}

export function suggest(text: string, config?: Known): Suggestion[] {
  const inList = listSuggestions(text, config)
  if (inList) return inList
  const value = /(\w+)\s*(?:!=|!~|>=|<=|=|~|>|<)\s*"?([^"\s]*)$/.exec(text)
  if (value) {
    const [match, field = '', partial = ''] = value
    const head = text.slice(0, text.length - match.length)
    return valuesOf(field, config)
      .filter((candidate) => candidate.toLowerCase().startsWith(partial.toLowerCase()) && candidate.toLowerCase() !== partial.toLowerCase())
      .slice(0, 8)
      .map((candidate) => ({ label: candidate, text: `${head}${field} = ${quoted(candidate)} ` }))
  }
  const word = /([A-Za-z]*)$/.exec(text)?.[1] ?? ''
  const head = text.slice(0, text.length - word.length)
  const afterClause = /[\w")]\s+$/.test(text)
  const pool = afterClause && word === '' ? WORDS : word === '' ? [] : [...FIELDS, ...WORDS]
  return pool
    .filter((candidate) => candidate.toLowerCase().startsWith(word.toLowerCase()) && candidate.toLowerCase() !== word.toLowerCase())
    .slice(0, 8)
    .map((candidate) => ({ label: candidate, text: `${head}${candidate} ` }))
}
