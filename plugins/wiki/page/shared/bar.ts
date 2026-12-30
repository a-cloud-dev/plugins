import { useFound, useState, useT, useVisit, type Page } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import { addressOf } from './filter.ts'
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
  const [typed, setTyped] = useState('')
  const { found = [], onSearch } = useFound(async (text: string) => (text.trim() === '' ? [] : ask<FoundPage[]>(addressOf('/find/pages', { q: text, near: space ? String(space.id) : '' }), [])))
  const suggest = (text: string) => {
    setTyped(text)
    onSearch(text)
  }
  const go = (path: string) => void visit('get', path)
  const commands = [
    ...found.slice(0, MOST).map((page) => ({ id: `${PAGE}${page.id}`, label: `${page.title || t('untitled')} · ${page.space}`.slice(0, 200), icon: 'note' as const })),
    ...(onCreate ? [{ id: 'create', label: t('page.new'), icon: 'plus' as const, keys: 'c' }] : []),
    { id: 'overview', label: t('nav.overview'), icon: 'board' as const },
    { id: 'mine', label: t('nav.mine'), icon: 'note' as const },
    { id: 'spaces', label: t('nav.spaces'), icon: 'folder' as const },
    { id: 'tasks', label: t('nav.tasks'), icon: 'checklist' as const },
  ]
  const onCommand = (id: string) => {
    suggest('')
    if (id.startsWith(PAGE)) go(`/pages/${id.slice(PAGE.length)}`)
    else if (id === 'create') onCreate?.()
    else go(PATHS[id] ?? '/')
  }
  const find = (text: string) => (text.trim() === '' ? undefined : go(addressOf('/search', { q: text })))
  return {
    search: { placeholder: finder?.placeholder ?? t('search.label'), value: finder?.value ?? typed, commands, ...(finder ? {} : { filter: t('bar.filter') }) },
    onSearch: finder ? (finder.onEnter ?? finder.onType) : find,
    onSearchChange: finder ? finder.onType : suggest,
    ...(finder ? {} : { onFilter: () => go(addressOf('/search', { space: space?.key ?? '' })) }),
    onCommand,
  }
}
