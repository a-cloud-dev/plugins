import { router } from '@inertiajs/react'
import { createRichEngine, type ChildLink, type RichEngine } from '@/features/richtext'
import { useLocale, useT } from '@/i18n'
import type { JsonValue } from '@/types/api'

type Options = { model: JsonValue; editable: boolean; label: string; children: readonly ChildLink[]; onChange?: () => void; onAnchor?: (id: number) => void }

const engines = new WeakMap<object, RichEngine | null>()

export function useRichPage({ model, editable, label, children, onChange, onAnchor }: Options): RichEngine | null {
  const t = useT()
  const locale = useLocale()
  const build = () =>
    createRichEngine({
      model,
      label,
      lang: locale,
      readOnly: !editable,
      context: { tocTitle: t('rt.toc'), childrenTitle: t('rt.children'), children: () => children },
      onAnchor: (id) => onAnchor?.(id),
      onChange: () => onChange?.(),
      onNavigate: (href) => router.visit(href),
    })
  if (typeof model !== 'object' || model === null) return build()
  if (!engines.has(model)) engines.set(model, build())
  return engines.get(model) ?? null
}
