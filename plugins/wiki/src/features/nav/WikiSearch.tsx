import { appSearchHref, wantsEverywhere } from '@/features/search/light'
import { useRef, useState } from 'react'
import { usePage } from '@inertiajs/react'
import { useT } from '@/i18n'
import { useHotkeys } from '@/ui/hooks/useHotkeys'
import { SearchField } from '@/ui/kit'
import { visit } from '../data/api'

export function WikiSearch() {
  const t = useT()
  const { props } = usePage<{ query?: string; hits?: unknown }>()
  const [typed, setTyped] = useState<string | null>(null)
  const value = typed ?? (props.hits ? (props.query ?? '') : '')
  const inputRef = useRef<HTMLInputElement>(null)
  useHotkeys((event) => {
    if (event.key !== '/') return
    event.preventDefault()
    inputRef.current?.focus()
  })
  return (
    <SearchField
      label={t('wiki.search.label')}
      placeholder={t('wiki.search.placeholder')}
      clearLabel={t('wiki.search.clear')}
      value={value}
      inputRef={inputRef}
      maxWidth={560}
      onChange={setTyped}
      onKeyDown={(event) => {
        if (!wantsEverywhere(event) || value.trim() === '') return
        event.preventDefault()
        visit(appSearchHref(value, 'wiki'))
      }}
      onClear={() => setTyped('')}
      onSubmit={() => {
        visit(`/wiki/search?q=${encodeURIComponent(value.trim())}`)
        setTyped(null)
      }}
    />
  )
}
