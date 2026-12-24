import { useT, useVisit, type Page } from '@a-cloud/ui'
import type { FrameData } from './types.ts'

type Shown = Parameters<typeof Page>[0]
type Bar = Pick<Shown, 'search' | 'onSearch' | 'onSearchChange' | 'onFilter' | 'onCommand'>
export type Finder = { value: string; placeholder?: string; onType: (text: string) => void; onEnter?: (text: string) => void }

const PATHS: Record<string, string> = { overview: '/', mine: '/mine', spaces: '/spaces', tasks: '/tasks' }

export function useBar({ space }: FrameData, finder?: Finder, onCreate?: () => void): Bar {
  const t = useT()
  const visit = useVisit()
  const go = (path: string) => void visit('get', path)
  const commands = [
    ...(onCreate ? [{ id: 'create', label: t('page.new'), icon: 'plus' as const, keys: 'c' }] : []),
    { id: 'overview', label: t('nav.overview'), icon: 'board' as const },
    { id: 'mine', label: t('nav.mine'), icon: 'note' as const },
    { id: 'spaces', label: t('nav.spaces'), icon: 'folder' as const },
    { id: 'tasks', label: t('nav.tasks'), icon: 'checklist' as const },
  ]
  const onCommand = (id: string) => {
    if (id === 'create') onCreate?.()
    else go(PATHS[id] ?? '/')
  }
  const find = (text: string) => (text.trim() === '' ? undefined : go(`/search?q=${encodeURIComponent(text)}`))
  return {
    search: { placeholder: finder?.placeholder ?? t('search.label'), value: finder?.value ?? '', commands, ...(finder ? {} : { filter: t('bar.filter') }) },
    onSearch: finder ? (finder.onEnter ?? finder.onType) : find,
    ...(finder ? { onSearchChange: finder.onType } : {}),
    ...(finder ? {} : { onFilter: () => go(space ? `/search?space=${encodeURIComponent(space.key)}` : '/search') }),
    onCommand,
  }
}
