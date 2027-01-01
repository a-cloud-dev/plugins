import { Icon } from '@a-cloud/ui/surface-react'
import type { MouseEvent } from 'react'
import { hiddenIn } from '../core/linked.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import type { Trouble } from '../tex/log.ts'
import { plainly } from '../tex/plain.ts'
import { loadingOf } from '../tex/loading.ts'
import type { Running } from '../tex/running.ts'
import { useAround } from './around.ts'
import { Key } from './Key.tsx'
import { nameOf } from './tree.ts'

export type Shown = 'list' | 'log' | null
type Props = { shown: Shown; onShow: (shown: Shown) => void; onOpen: () => void }

const MADE: Words = ['Files of the last run', 'Dateien des letzten Laufs']
const MOST_FILES = 30
const STEPS: Record<string, Words> = {
  arriving: ['A file is still arriving', 'Eine Datei kommt noch an'],
  tex: ['Setting the pages', 'Die Seiten werden gesetzt'],
  biber: ['Sorting the sources', 'Die Quellen werden sortiert'],
  bibtex: ['Sorting the sources', 'Die Quellen werden sortiert'],
  makeindex: ['Making the index', 'Das Register wird angelegt'],
  pdf: ['Writing the PDF', 'Das PDF wird geschrieben'],
}

const counted = (count: number, one: Words, many: Words): Words => (count === 1 ? one : [`${count} ${many[0]}`, `${count} ${many[1]}`])

function summary({ isBusy, step, load, fault, troubles, pdf, took }: Running, locale: string): Words {
  if (load) return loadingOf(load, locale)
  if (isBusy) return STEPS[step] ?? ['Getting ready', 'Wird vorbereitet']
  if (fault === 'unloaded') return ['The typesetter could not be loaded', 'Der Setzer ließ sich nicht laden']
  if (fault === 'short') return ['This device has too little free memory to typeset. Close other pages and try again.', 'Dieses Gerät hat zu wenig freien Speicher zum Setzen. Schließ andere Seiten und versuch es noch einmal.']
  if (fault === 'long') return ['This takes long, so it no longer starts by itself. Press “Typeset” to let it run up to 15 minutes.', 'Das dauert lange, deshalb läuft es nicht mehr von selbst. Mit „Setzen“ darf es bis zu 15 Minuten laufen.']
  if (fault === 'broken') return ['The typesetting was cut short', 'Das Setzen ist abgebrochen']
  const errors = troubles.filter(({ level }) => level === 'error').length
  const others = troubles.length - errors
  const parts = [
    ...(errors > 0 ? [counted(errors, ['1 error', '1 Fehler'], ['errors', 'Fehler'])] : []),
    ...(others > 0 ? [counted(others, ['1 hint', '1 Hinweis'], ['hints', 'Hinweise'])] : []),
  ]
  if (parts.length > 0) return [parts.map(([en]) => en).join(', '), parts.map(([, de]) => de).join(', ')]
  const seconds = new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(took / 1000)
  return pdf ? [`No problems, ${seconds} s`, `Keine Probleme, ${seconds} s`] : ['Not typeset yet', 'Noch nicht gesetzt']
}

function Problem({ trouble, onPress }: { trouble: Trouble; onPress: () => void }) {
  const say = useWords()
  const { work } = useAround()
  const hidden = hiddenIn(trouble.message, work.seen.get().entries)
  const words: Words | null = hidden ? [`“${hidden.path}” lies in Files, and you may not see it there, or it is gone. Ask who put it here to share it.`, `„${hidden.path}“ liegt in Dateien, und du darfst sie dort nicht sehen, oder es gibt sie nicht mehr. Bitte darum, dass sie dir freigegeben wird.`] : plainly(trouble)
  const { level, path, line, message } = trouble
  return (
    <li>
      <button type="button" className="problem" data-level={level} disabled={path === ''} onClick={onPress}>
        <Icon name={level === 'hint' ? 'eye' : 'warning'} size={16} />
        <span>
          {words ? say(words) : message}
          <small>
            {path ? `${path}${line > 0 ? `, ${say(['line', 'Zeile'])} ${line}` : ''}` : ''}
          </small>
        </span>
      </button>
    </li>
  )
}

export function Problems({ shown, onShow, onOpen }: Props) {
  const { work, runner, tell } = useAround()
  const say = useWords()
  const running = useStore(runner.state)
  const { troubles, log, isBusy } = running
  const files = async (at: MouseEvent) => {
    const made = await runner.made()
    if (made.length === 0) return tell(say(['There are no files of a run yet. Typeset first.', 'Es gibt noch keine Dateien eines Laufs. Setze zuerst.']))
    const shown = made.toSorted(([one], [other]) => one.localeCompare(other)).slice(0, MOST_FILES)
    const wanted = await work.surface.menu(shown.map(([path], id) => ({ id: String(id), label: path, icon: 'file' })), { at: at.nativeEvent, label: say(MADE) })
    const [path, bytes] = (wanted === null ? undefined : shown[Number(wanted)]) ?? []
    if (path && bytes) await work.surface.download(nameOf(path), new Blob([new Uint8Array(bytes)])).catch(() => undefined)
  }
  const level = isBusy ? 'busy' : (troubles[0]?.level ?? 'none')
  return (
    <section className="problems" aria-label={say(['Problems', 'Probleme'])}>
      <header className="strip">
        <button type="button" className="ac-button ac-quiet ac-compact" data-level={level} aria-expanded={shown === 'list'} disabled={troubles.length === 0} onClick={() => onShow(shown === 'list' ? null : 'list')}>
          <Icon name={level === 'busy' ? 'refresh' : level === 'none' ? 'accept' : 'warning'} size={16} />
          <span role="status">{say(summary(running, work.surface.theme.locale))}</span>
        </button>
        <span className="room" />
        <Key icon="download" words={MADE} off={isBusy || !log} onPress={(at) => void files(at)} />
        <button type="button" className="ac-button ac-quiet ac-compact" aria-pressed={shown === 'log'} disabled={!log} onClick={() => onShow(shown === 'log' ? null : 'log')}>
          {say(['Raw log', 'Rohes Protokoll'])}
        </button>
      </header>
      {shown === 'list' && troubles.length > 0 ? (
        <ul className="ac-scroll">
          {troubles.map((trouble, at) => (
            <Problem key={at} trouble={trouble} onPress={() => (work.go(trouble.path, trouble.line, trouble.near.trim().split(/\s+/).at(-1)), onOpen())} />
          ))}
        </ul>
      ) : null}
      {shown === 'log' ? (
        <pre className="ac-scroll" tabIndex={0}>
          {log}
        </pre>
      ) : null}
    </section>
  )
}
