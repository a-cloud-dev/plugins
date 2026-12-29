import { useFound, useT } from '@a-cloud/ui'
import { addressOf } from './filter.ts'
import { useAsk } from './act.ts'
import type { FoundPage } from './types.ts'

const MOST = 20
const LONGEST = 200

export function usePages(without: number, near?: number) {
  const t = useT()
  const { ask } = useAsk()
  return useFound(async (query: string) => {
    const pages = await ask<FoundPage[]>(addressOf('/find/pages', { q: query, near: String(near ?? '') }), [])
    const hits = pages.filter((page) => page.id !== without).slice(0, MOST)
    return { query, hits: hits.map((page) => ({ title: (page.title || t('untitled')).slice(0, LONGEST), to: `/pages/${page.id}` })) }
  })
}
