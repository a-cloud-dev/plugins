import { useRef, useState, useT } from '@a-cloud/ui'
import { useAsk } from './act.ts'
import type { FoundPage } from './types.ts'

type Found = { query: string; hits: { title: string; to: string }[] }

const MOST = 20

export function usePages(without: number, near?: number) {
  const t = useT()
  const { ask } = useAsk()
  const latest = useRef('')
  const [found, setFound] = useState<Found>({ query: '', hits: [] })
  const search = async (query: string) => {
    latest.current = query
    const pages = await ask<FoundPage[]>(`/find/pages?q=${encodeURIComponent(query)}&near=${near ?? ''}`, [])
    if (latest.current !== query) return
    const hits = pages.filter((page) => page.id !== without).slice(0, MOST)
    setFound({ query, hits: hits.map((page) => ({ title: (page.title || t('untitled')).slice(0, 200), to: `/pages/${page.id}` })) })
  }
  return { found, onSearch: (query: string) => void search(query) }
}
