import { SearchField, type ComponentProps } from '@a-cloud/ui'
import { useText } from './model.ts'

export function QuerySearch(props: ComponentProps<'SearchField'>) {
  return <SearchField {...props} />
}

export function PageSearch({ text, onText }: { text: string; onText: (text: string) => void }) {
  const t = useText()
  return <QuerySearch label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={onText} />
}
