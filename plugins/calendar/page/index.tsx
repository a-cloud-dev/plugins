import { Button, Dialog, FileLink, NavAction, NavItem, NavSection, Page, Row, Surface, definePlugin, useCall, useEffect, useLocale, useNarrow, useRef, useShared, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { Attach } from './Attach.tsx'
import { Bar } from './Bar.tsx'
import { Keys } from './Keys.tsx'
import { de, en } from './messages.ts'
import { calmed, gateOf } from './pace.ts'
import { isAsk, relay, type Json } from './relay.ts'
import { atFirst, pathOf, placeOf, VIEWS, type Asked, type Shown } from './shown.ts'

type CalendarProps = { me: Json; calendars: Json; settings: { defaultView: string; [key: string]: Json }; asked: Asked; exported: boolean; seen: number }

const CALLS_AT_MOST = 50
const CALLS_WITHIN_MS = 10_500
const CALM_MS = 2500

const COMMANDS = [
  { id: 'create', icon: 'plus' },
  { id: 'today', icon: 'calendar' },
  { id: 'goto', icon: 'arrow-right' },
  { id: 'findTime', icon: 'people' },
  { id: 'tasks', icon: 'check' },
  { id: 'calendar', icon: 'plus' },
  { id: 'settings', icon: 'settings' },
  { id: 'trash', icon: 'trash' },
  { id: 'print', icon: 'print' },
  { id: 'shortcuts', icon: 'list' },
] as const

type Wanted = { key: string; event: string | null }

function fileOf({ key, event }: Wanted): string {
  return `/files/${encodeURIComponent(key)}${event === null ? '' : `?event=${encodeURIComponent(event)}`}`
}

function exportOf({ id }: { id: string | null }): string {
  return id === null ? '/export' : `/calendars/${encodeURIComponent(id)}/export`
}

function Calendar({ me, calendars, settings, asked, exported, seen }: CalendarProps) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const grid = useSurface()
  const [isHeldBack, setHeldBack] = useState(false)
  const [query, setQuery] = useState('')
  const locale = useLocale()
  const narrow = useNarrow()
  const [shown, setShown] = useShared<Shown>('shown', atFirst(locale, settings.defaultView, narrow))
  const [isUnsaved, setUnsaved] = useState(false)
  const [isAttaching, setAttaching] = useState(false)
  const [due, setDue] = useState<string | null>(null)
  const [start] = useState({ me, calendars, settings, path: pathOf(asked), place: placeOf(shown, asked) })
  const path = pathOf(asked)
  const followed = useRef(path)
  useEffect(() => {
    if (followed.current === path) return
    followed.current = path
    grid.send('open', { path })
  }, [path])
  const isSetting = typeof asked.settings === 'string'
  useEffect(() => {
    if (isSetting) void visit('get', '/')
  }, [isSetting])
  const [enter] = useState(() => gateOf(CALLS_AT_MOST, CALLS_WITHIN_MS))
  const [tellChanged] = useState(() => calmed(() => grid.send('changed', {}), CALM_MS))
  const last = useRef(seen)
  useEffect(() => {
    if (last.current === seen) return
    last.current = seen
    tellChanged()
  }, [seen])
  const giveFile = async (address: string) => {
    setHeldBack(false)
    const errors = await visit('get', address)
    grid.send(Object.keys(errors).length === 0 ? 'save' : 'notMade', {})
  }
  const hear = (type: string, data: unknown) => {
    if (type === 'ask' && isAsk(data)) void relay(call, data, enter).then((reply) => grid.send('answer', reply))
    if (type === 'export') void giveFile(exportOf(data as { id: string | null }))
    if (type === 'file') void giveFile(fileOf(data as Wanted))
    if (type === 'attach') setAttaching(true)
    if (type === 'due') setDue((data as { title: string | null }).title)
    if (type === 'unsaved') setUnsaved((data as { isUnsaved: boolean }).isUnsaved)
    if (type === 'searched') setQuery('')
    if (type === 'shown') setShown(data as Shown)
    if (type === 'saved') void visit('get', '/')
    if (type === 'heldBack') setHeldBack(true)
  }
  const search = (text: string, isEntered: boolean) => {
    setQuery(text)
    if (isEntered) grid.focus()
    grid.send('search', { text, isEntered })
  }
  const press = (id: string) => grid.send('command', { id })
  const command = (id: string) => {
    search('', false)
    grid.focus()
    press(id)
  }
  const commands = COMMANDS.map(({ id, icon }) => ({ id, icon, label: t(`cal.${id}`) }))
  return (
    <Page title={shown.title} tabTitle={due ?? t('cal.title')} fill nav="none" unsaved={isUnsaved} settings="/?settings=1" onSettings={() => command('settings')} search={{ placeholder: t('cal.search'), value: query, commands }} onSearchChange={(text) => search(text, false)} onSearch={(text) => search(text, text !== '')} onCommand={command}>
      <Bar shown={shown} onCommand={press} />
      <Keys onPress={press} onOpen={command} />
      <NavSection title={t('cal.view.label')}>
        {VIEWS.map((view) => (
          <NavItem key={view} label={t(`cal.view.${view}`)} to={`/?view=${view}`} icon={view === 'agenda' ? 'list' : 'calendar'} active={view === shown.view} onPress={() => command(`view:${view}`)} />
        ))}
      </NavSection>
      <NavSection>
        <NavItem label={t('cal.side')} to="/?side=1" icon="checklist" pressed={shown.isSideOpen} onPress={() => command('side')} />
      </NavSection>
      {!shown.isRound ? null : <NavAction label={t('cal.create')} icon="plus" onPress={() => command('create')} />}
      <Surface name="calendar" label={t('cal.title')} surface={grid} data={start} files={exported ? { export: 'export' } : undefined} height="fill" autoFocus onMessage={({ type, data }) => hear(type, data)} />
      <Attach open={isAttaching} onFiles={(files) => grid.send('attached', { files })} onClose={() => setAttaching(false)} />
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
