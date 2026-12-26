import { useRef, useState, useT, useVisit, type Page } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import type { FrameData, FoundPage } from './types.ts'

type Shown = Parameters<typeof Page>[0]
type Bar = Pick<Shown, 'search' | 'onSearch' | 'onSearchChange' | 'onFilter' | 'onCommand'>
export type Finder = { value: string; placeholder?: string; onType: (text: string) => void; onEnter?: (text: string) => void }

const PAGE = 'page:'
const MOST = 5
const PATHS: Record<string, string> = { overview: '/', mine: '/mine', spaces: '/spaces', tasks: '/tasks' }

export function useBar({ space }: FrameData, finder?: Finder, onCreate?: () => void): Bar {
  const t = useT()
  const visit = useVisit()
  const { ask } = useAsk()
  const [found, setFound] = useState<FoundPage[]>([])
  const [typed, setTyped] = useState('')
  const last = useRef('')
  const suggest = async (text: string) => {
    last.current = text
    setTyped(text)
    const hits = text.trim() === '' ? [] : await ask<FoundPage[]>(`/find/pages?q=${encodeURIComponent(text)}${space ? `&near=${space.id}` : ''}`, [])
    if (last.current === text) setFound(hits.slice(0, MOST))
  }
  const go = (path: string) => void visit('get', path)
  const commands = [
    ...found.map((page) => ({ id: `${PAGE}${page.id}`, label: `${page.title || t('untitled')} · ${page.space}`.slice(0, 200), icon: 'note' as const })),
    ...(onCreate ? [{ id: 'create', label: t('page.new'), icon: 'plus' as const, keys: 'c' }] : []),
    { id: 'overview', label: t('nav.overview'), icon: 'board' as const },
    { id: 'mine', label: t('nav.mine'), icon: 'note' as const },
    { id: 'spaces', label: t('nav.spaces'), icon: 'folder' as const },
    { id: 'tasks', label: t('nav.tasks'), icon: 'checklist' as const },
  ]
  const onCommand = (id: string) => {
    void suggest('')
    if (id.startsWith(PAGE)) go(`/pages/${id.slice(PAGE.length)}`)
    else if (id === 'create') onCreate?.()
    else go(PATHS[id] ?? '/')
  }
  const find = (text: string) => (text.trim() === '' ? undefined : go(`/search?q=${encodeURIComponent(text)}`))
  return {
    search: { placeholder: finder?.placeholder ?? t('search.label'), value: finder?.value ?? typed, commands, ...(finder ? {} : { filter: t('bar.filter') }) },
    onSearch: finder ? (finder.onEnter ?? finder.onType) : find,
    onSearchChange: finder ? finder.onType : (text) => void suggest(text),
    ...(finder ? {} : { onFilter: () => go(space ? `/search?space=${encodeURIComponent(space.key)}` : '/search') }),
    onCommand,
  }
}
