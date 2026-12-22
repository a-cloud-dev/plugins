import { appSearchHref, wantsEverywhere } from '@/features/search/light'
import { useRef, useState } from 'react'
import { router, usePage } from '@inertiajs/react'
import { debounced } from '@/ui/hooks/debounce'
import { useHotkeys } from '@/ui/hooks/useHotkeys'
import { SearchField } from '@/ui/kit'
import { useContactsT } from '../messages'
import { hrefOf, listView, viewOf } from '../model/route'

const VIEW_PROPS = ['counts', 'list', 'contact', 'duplicates']

let issuing = false

const searchVisit = debounced((href: string, replace: boolean, issued: () => void) => {
  issued()
  issuing = true
  router.visit(href, { replace, preserveState: true, only: VIEW_PROPS })
  issuing = false
}, 200)

router.on('before', () => {
  if (!issuing) searchVisit.cancel()
})

export function ContactsSearch() {
  const t = useContactsT()
  const { url } = usePage()
  const view = viewOf(url)
  const fromUrl = view.kind === 'list' ? view.q : ''
  const [typed, setTyped] = useState<{ text: string; base: string } | null>(null)
  const inputRef = useRef<HTMLInputElement>(null)
  const text = typed && (fromUrl === typed.base || fromUrl === typed.text.trim()) ? typed.text : fromUrl
  useHotkeys((event) => {
    if (event.key !== '/') return
    event.preventDefault()
    inputRef.current?.focus()
  })
  const visit = (q: string) => {
    const base = view.kind === 'list' ? view : null
    searchVisit.call(hrefOf(listView({ ...(base ?? {}), q: q.trim(), offset: 0 })), view.kind === 'list', () => setTyped((current) => (current ? { ...current, base: q.trim() } : current)))
  }
  const change = (next: string) => {
    setTyped({ text: next, base: fromUrl })
    visit(next)
  }
  return (
    <SearchField
      inputRef={inputRef}
      label={t('con.search.label')}
      placeholder={t('con.search.placeholder')}
      clearLabel={t('con.search.clear')}
      value={text}
      maxWidth={720}
      onChange={change}
      onClear={() => change('')}
      onKeyDown={(event) => {
        if (wantsEverywhere(event) && text.trim() !== '') {
          event.preventDefault()
          router.visit(appSearchHref(text, 'contact'))
        } else if (event.key === 'Escape') change('')
      }}
    />
  )
}
