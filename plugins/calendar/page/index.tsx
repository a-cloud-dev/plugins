import { Button, Dialog, FileLink, NavAction, NavItem, NavSection, Page, Row, Surface, definePlugin, useCall, useEffect, useRef, useState, useSurface, useT, useVisit } from '@a-cloud/ui'
import { de, en } from './messages.ts'
import { isAsk, relay, type Json } from './relay.ts'

type Asked = { event?: string | null; at?: number | null; new?: string | null; title?: string | null; find?: string | null }
type CalendarProps = { me: Json; calendars: Json; settings: Json; asked: Asked; exported: boolean; seen: number }

function pathOf(asked: Asked): string {
  const wanted = Object.entries(asked).flatMap(([key, value]) => (value === null || value === undefined ? [] : [`${key}=${encodeURIComponent(String(value))}`]))
  return `/?${wanted.join('&')}`
}

function nextFind(asked: Asked): string {
  return `/?find=${(Number(asked.find) || 0) + 1}`
}

function Calendar({ me, calendars, settings, asked, exported, seen }: CalendarProps) {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const grid = useSurface()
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
  const hear = (type: string, data: unknown) => {
    if (type === 'ask' && isAsk(data)) void relay(call, data).then((reply) => grid.send('answer', reply))
    if (type === 'export') void visit('get', `/calendars/${encodeURIComponent((data as { id: string }).id)}/export`)
  }
  return (
    <Page title={t('cal.title')} width="full">
      <NavAction label={t('cal.create')} icon="plus" onPress={() => grid.send('create', {})} />
      <NavSection title={t('cal.tools')}>
        <NavItem label={t('cal.find')} icon="people" to={nextFind(asked)} />
      </NavSection>
      <Surface name="calendar" label={t('cal.title')} surface={grid} data={start} onMessage={({ type, data }) => hear(type, data)} />
      <Dialog title={t('cal.export.ready')} open={exported} onClose={() => void visit('get', '/')}>
        <FileLink label={t('cal.export.save')} file="export" />
        <Row>
          <Button onPress={() => void visit('get', '/')}>{t('cal.close')}</Button>
        </Row>
      </Dialog>
    </Page>
  )
}

definePlugin({ views: { Calendar }, messages: { en, de } })
