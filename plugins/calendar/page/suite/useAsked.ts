import { useEffect } from '@a-cloud/ui'
import { pathOf, type Asked } from '../shown.ts'

type Doings = {
  create: (title: string) => void
  run: (what: string) => void
  changeView: (view: string) => void
  wish: (event: string, at: number | null) => void
  goto: (at: number) => void
}

export function useAsked(asked: Asked, { create, run, changeView, wish, goto }: Doings): void {
  useEffect(() => {
    const at = typeof asked.at === 'number' ? asked.at * 1000 : null
    if (asked.new === '1') create(asked.title ?? '')
    if (asked.settings) run('settings')
    if (asked.view) changeView(asked.view)
    if (asked.find) run('findTime')
    if (asked.event) wish(asked.event, at)
    else if (at !== null) goto(at)
  }, [pathOf(asked)])
}
