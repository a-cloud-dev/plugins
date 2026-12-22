import { useReducer, useRef } from 'react'
import type { ImportResult } from '@/types/api'
import { Button } from '@/ui/Button'
import { FilePicker } from '@/ui/FilePicker'
import { Meter } from '@/ui/Meter'
import { Properties, Property, Select } from '@/ui/kit'
import { listView } from '../model/route'
import { splitCards } from '../model/vcf'
import { useContactActions } from '../state/actions'
import { useContacts } from '../state/context'
import { ScreenHeader, useBackToList } from './ScreenHeader'
import { CheckIcon, FileUpIcon } from 'lucide-react'

const PER_CALL = 1000

type State = { phase: 'idle' } | { phase: 'running'; done: number; total: number } | { phase: 'done'; result: ImportResult; name: string } | { phase: 'empty'; name: string }

function Outcome({ result, name }: { result: ImportResult; name: string }) {
  const { t, go } = useContacts()
  const actions = useContactActions()
  return (
    <div className="flex flex-col gap-2">
      <p className="flex items-center gap-2 text-sm font-medium text-signal-green">
        <CheckIcon className="size-4" />
        {t('con.import.done', { name })}
      </p>
      <p className="text-sm">{t.plural('con.import.created', result.created)}</p>
      {result.skipped > 0 ? <p className="text-sm">{t.plural('con.import.skipped', result.skipped)}</p> : null}
      {result.failed.length > 0 ? (
        <section aria-label={t('con.import.failed')} className="flex flex-col gap-1">
          <p className="text-sm text-destructive">{t.plural('con.import.failedCount', result.failed.length)}</p>
          <ul className="m-0 list-disc pl-5 text-sm text-muted-foreground">
            {result.failed.slice(0, 20).map((reason, at) => <li key={at}>{reason}</li>)}
          </ul>
        </section>
      ) : null}
      <div className="flex gap-2 pt-2">
        <Button variant="filled" onClick={() => go(listView())}>{t('con.import.show')}</Button>
        <Button variant="outlined" onClick={() => void actions.undo()}>{t('con.undo')}</Button>
      </div>
    </div>
  )
}

export function ImportScreen({ book }: { book: string | null }) {
  const { t, books, defaultBook } = useContacts()
  const back = useBackToList()
  const actions = useContactActions()
  const input = useRef<HTMLInputElement>(null)
  const [state, set] = useReducer((_: State, next: State) => next, { phase: 'idle' })
  const [target, pick] = useReducer((_: string, next: string) => next, book ?? defaultBook)

  const run = async (files: FileList) => {
    const file = files[0]
    if (!file) return
    const parts = splitCards(await file.text(), PER_CALL)
    if (parts.length === 0) {
      set({ phase: 'empty', name: file.name })
      return
    }
    const total: ImportResult = { created: 0, skipped: 0, failed: [], changeId: null }
    const changeIds: string[] = []
    set({ phase: 'running', done: 0, total: parts.length })
    for (const [at, part] of parts.entries()) {
      const result = await actions.importText(target, part)
      if (!result) {
        actions.finishImport(total.created, changeIds)
        set({ phase: 'idle' })
        return
      }
      if (result.changeId) changeIds.push(result.changeId)
      total.created += result.created
      total.skipped += result.skipped
      total.failed.push(...result.failed)
      set({ phase: 'running', done: at + 1, total: parts.length })
    }
    actions.finishImport(total.created, changeIds)
    set({ phase: 'done', result: total, name: file.name })
  }

  return (
    <div className="flex min-h-full flex-col">
      <ScreenHeader title={t('con.nav.import')} back={back} />
      <div className="flex max-w-180 flex-col gap-4 px-6 py-6">
        <p className="text-sm text-muted-foreground">{t('con.import.body')}</p>
        <Properties>
          {books.length > 1 ? (
            <Property label={t('con.import.into')}>
              <div className="py-1">
                <Select field label={t('con.import.into')} value={target} options={books.map((entry) => ({ value: entry.id, label: entry.name, text: entry.name }))} onChange={pick} width={200} />
              </div>
            </Property>
          ) : null}
          <Property label={t('con.import.choose')}>
            <div className="py-1">
              <Button variant="outlined" icon={FileUpIcon} disabled={state.phase === 'running'} onClick={() => input.current?.click()}>{t('con.import.choose')}</Button>
            </div>
            <FilePicker ref={input} onFiles={(files) => void run(files)} />
          </Property>
        </Properties>
        {state.phase === 'running' ? <Meter value={state.done / state.total} label={t('con.import.running')} /> : null}
        <div aria-live="polite" role="status">
          {state.phase === 'empty' ? <p className="text-sm text-destructive">{t('con.import.empty', { name: state.name })}</p> : null}
          {state.phase === 'done' ? <Outcome result={state.result} name={state.name} /> : null}
        </div>
      </div>
    </div>
  )
}
