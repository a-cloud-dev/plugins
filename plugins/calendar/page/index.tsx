import { Button, Dialog, FileLink, NavAction, Page, Row, Surface, definePlugin, useCall, useEffect, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { de, en } from './messages.ts'
import { isAsk, relay, type Json } from './relay.ts'

type Asked = { event?: string | null; at?: number | null; new?: string | null; title?: string | null; find?: string | null }
type CalendarProps = { me: Json; calendars: Json; settings: Json; asked: Asked; exported: boolean; seen: number; mailed: number }

const COMMANDS = [
  { id: 'create', icon: 'plus' },
  { id: 'today', icon: 'calendar' },
  { id: 'findTime', icon: 'people' },
  { id: 'calendar', icon: 'plus' },
  { id: 'settings', icon: 'settings' },
  { id: 'print', icon: 'print' },
  { id: 'shortcuts', icon: 'list' },
] as const

function pathOf(asked: Asked): string {
  const wanted = Object.entries(asked).flatMap(([key, value]) => (value === null || value === undefined ? [] : [`${key}=${encodeURIComponent(String(value))}`]))
  return `/?${wanted.join('&')}`
}

function exportOf({ id }: { id: string | null }): string {
  return id === null ? '/export' : `/calendars/${encodeURIComponent(id)}/export`
}

function Calendar({ me, calendars, settings, asked, exported, seen, mailed }: CalendarProps) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const grid = useSurface()
  const [isHeldBack, setHeldBack] = useState(false)
  const [query, setQuery] = useState('')
  const [isCovered, setCovered] = useState(false)
  const [due, setDue] = useState<string | null>(null)
  const [start] = useState({ me, calendars, settings, path: pathOf(asked) })
  const path = pathOf(asked)
  const followed = useRef(path)
  useEffect(() => {
    if (followed.current === path) return
    followed.current = path
    grid.send('open', { path })
  }, [path])
  const last = useRef(seen)
  useEffect(() => {
    if (last.current === seen) return
    last.current = seen
    grid.send('changed', {})
  }, [seen])
  useEffect(() => {
    void relay(call, { id: 0, method: 'post', path: '/answers', body: {} })
  }, [mailed])
  const exportFile = async (wanted: { id: string | null }) => {
    setHeldBack(false)
    await visit('get', exportOf(wanted))
    grid.send('save', {})
  }
  const hear = (type: string, data: unknown) => {
    if (type === 'ask' && isAsk(data)) void relay(call, data).then((reply) => grid.send('answer', reply))
    if (type === 'export') void exportFile(data as { id: string | null })
    if (type === 'due') setDue((data as { title: string | null }).title)
    if (type === 'searched') setQuery('')
    if (type === 'covered') setCovered((data as { isCovered: boolean }).isCovered)
    if (type === 'saved') void visit('get', '/')
    if (type === 'heldBack') setHeldBack(true)
  }
  const search = (text: string, isEntered: boolean) => {
    setQuery(text)
    if (isEntered) grid.focus()
    grid.send('search', { text, isEntered })
  }
  const command = (id: string) => {
    search('', false)
    grid.focus()
    grid.send('command', { id })
  }
  const commands = COMMANDS.map(({ id, icon }) => ({ id, icon, label: t(`cal.${id}`) }))
  return (
    <Page title={due ?? t('cal.title')} fill nav="none" search={{ placeholder: t('cal.search'), value: query, commands }} onSearchChange={(text) => search(text, false)} onSearch={(text) => search(text, text !== '')} onCommand={command}>
      {isCovered ? null : <NavAction label={t('cal.create')} icon="plus" onPress={() => command('create')} />}
      <Surface name="calendar" label={t('cal.title')} surface={grid} data={start} files={exported ? { export: 'export' } : undefined} height="fill" autoFocus onMessage={({ type, data }) => hear(type, data)} />
      <Dialog title={t('cal.export.ready')} open={exported && isHeldBack} onClose={() => void visit('get', '/')}>
        <FileLink label={t('cal.export.save')} file="export" />
        <Row>
          <Button onPress={() => void visit('get', '/')}>{t('cal.close')}</Button>
        </Row>
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Calendar }, messages: { en, de } })
