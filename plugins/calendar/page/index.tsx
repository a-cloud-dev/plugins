import { Button, Dialog, FileLink, NavAction, Page, Row, Surface, definePlugin, useCall, useEffect, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { de, en } from './messages.ts'
import { isAsk, relay, type Json } from './relay.ts'

type Asked = { event?: string | null; at?: number | null; new?: string | null; title?: string | null; find?: string | null }
type CalendarProps = { me: Json; calendars: Json; settings: Json; asked: Asked; exported: boolean; seen: number }

function pathOf(asked: Asked): string {
  const wanted = Object.entries(asked).flatMap(([key, value]) => (value === null || value === undefined ? [] : [`${key}=${encodeURIComponent(String(value))}`]))
  return `/?${wanted.join('&')}`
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
  const exportFile = async (wanted: { id: string | null }) => {
    setHeldBack(false)
    await visit('get', exportOf(wanted))
    grid.send('save', {})
  }
  const hear = (type: string, data: unknown) => {
    if (type === 'ask' && isAsk(data)) void relay(call, data).then((reply) => grid.send('answer', reply))
    if (type === 'export') void exportFile(data as { id: string | null })
    if (type === 'due') setDue((data as { title: string | null }).title)
    if (type === 'saved') void visit('get', '/')
    if (type === 'heldBack') setHeldBack(true)
  }
  const create = () => {
    grid.focus()
    grid.send('create', {})
  }
  return (
    <Page title={due ?? t('cal.title')} fill nav="none">
      <NavAction label={t('cal.create')} icon="plus" onPress={create} />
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
