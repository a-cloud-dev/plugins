import { AppHeader, Button, Hotkey, NameField, NavAction, NavItem, NavSection, Page, ProgressBar, Row, Stack, Text, Toast, useEffect, useState, useT, useVisit, type IconName } from '@a-cloud/ui'
import { didText } from '../parts/EventList.tsx'
import type { Act } from './act.ts'
import { asHex } from './colours.ts'
import { count, fill } from './format.ts'
import { listPath, withQuery } from './paths.ts'
import { Unsaved } from './unsaved.tsx'
import { canWrite, type FrameData } from './types.ts'

export type Place = 'all' | 'starred' | 'hidden' | 'often' | 'others' | 'label' | 'book' | 'person' | 'merge' | 'exchange' | 'history' | 'bin' | 'books'
type Children = Parameters<typeof Page>[0]['children']
type Props = { title: string; heading?: string; frame: FrameData; at: Place; act: Act; here: string; chosen?: string; readable?: boolean; children?: Children }

const TOOLS: { at: Place; icon: IconName; to: string; key: string }[] = [
  { at: 'merge', icon: 'copy', to: '/merge', key: 'nav.merge' },
  { at: 'exchange', icon: 'upload', to: '/exchange', key: 'nav.exchange' },
  { at: 'history', icon: 'clock', to: '/history', key: 'nav.history' },
  { at: 'bin', icon: 'trash', to: '/bin', key: 'nav.bin' },
  { at: 'books', icon: 'settings', to: '/books', key: 'nav.books' },
]

const MOST_COUNTED = 9999

const shownCount = (amount: number): number | undefined => (amount <= MOST_COUNTED ? amount : undefined)

function NewLabel({ frame, act, onClose }: Pick<Props, 'frame' | 'act'> & { onClose: () => void }) {
  const t = useT()
  const [problem, setProblem] = useState('')
  const save = async (name: string) => {
    if (name.trim() === '') return onClose()
    if (frame.labels.some((label) => label.name.toLowerCase() === name.trim().toLowerCase())) return setProblem(t('label.exists'))
    if (await act.run('post', '/labels', { name })) onClose()
  }
  return <NameField label={t('label.new')} placeholder={t('label.name')} problem={problem || undefined} onSave={(name) => void save(name)} onCancel={onClose} />
}

function LabelNav({ frame, at, chosen, onNew }: Pick<Props, 'frame' | 'at' | 'chosen'> & { onNew: () => void }) {
  const t = useT()
  return (
    <NavSection title={t('nav.labels')} action={t('label.new')} onAction={onNew}>
      {frame.labels.map((label) => (
        <NavItem key={label.name} label={label.name} icon="tag" to={listPath({ label: label.name })} active={at === 'label' && chosen === label.name} count={shownCount(label.count)} />
      ))}
    </NavSection>
  )
}

function Keys({ frame }: { frame: FrameData }) {
  const t = useT()
  const visit = useVisit()
  const go = (path: string) => () => void visit('get', path)
  return (
    <>
      {frame.books.some(canWrite) ? <Hotkey keys="c" label={t('person.new')} onPress={go('/new')} /> : null}
      <Hotkey keys="g l" label={t('nav.all')} onPress={go('/')} />
      <Hotkey keys="g t" label={t('nav.starred')} onPress={go('/?view=starred')} />
      <Hotkey keys="g m" label={t('nav.merge')} onPress={go('/merge')} />
      <Hotkey keys="g b" label={t('nav.bin')} onPress={go('/bin')} />
    </>
  )
}

const QUIET: Place[] = ['exchange', 'books', 'history']
const LONG_WAIT = 200
const UNDO_SHOWN = 20_000

function Loading({ frame, here }: { frame: FrameData; here: string }) {
  const t = useT()
  const visit = useVisit()
  useEffect(() => {
    if (!frame.loading) return
    const timer = setTimeout(() => void visit('get', here, undefined, { background: true }), LONG_WAIT)
    return () => clearTimeout(timer)
  }, [frame])
  if (!frame.loading) return null
  return (
    <Stack gap={1}>
      <Text tone="muted">{fill(t('loading.first'), { n: count(t, frame.total) })}</Text>
      <ProgressBar value={1 - 1 / (1 + frame.total / 1000)} label={t('loading')} />
    </Stack>
  )
}

const first = { step: '', here: '' }

function useUndoShown(step: string, here: string): boolean {
  const [over, end] = useState('')
  if (step !== first.step) Object.assign(first, { step, here })
  useEffect(() => {
    if (step === '') return
    const timer = setTimeout(() => {
      first.here = ''
      end(step)
    }, UNDO_SHOWN)
    return () => clearTimeout(timer)
  }, [step])
  return step !== '' && step !== over && first.here === here
}

function UndoLine({ frame, act, here }: { frame: FrameData; act: Act; here: string }) {
  const t = useT()
  const visit = useVisit()
  const { undo } = frame
  const shown = useUndoShown(undo?.step ?? '', here)
  if (!undo) return null
  const back = async () => {
    const done = await act.tell<{ restored: number; skipped: number }>('/undo', { step: undo.step }, ({ skipped }) => (skipped > 0 ? fill(t('undo.some'), { n: skipped }) : t('undo.done')))
    if (done) await visit('get', undo.action === 'created' && here.startsWith('/c/') ? '/' : here)
  }
  return (
    <>
      {shown ? (
        <Row gap={2}>
          <Text tone="muted">{didText(t, undo)}</Text>
          <Button variant="text" disabled={act.busy} onPress={() => void back()}>
            {t('undo')}
          </Button>
        </Row>
      ) : null}
      <Hotkey keys="z" label={t('undo')} onPress={() => void back()} />
    </>
  )
}

export function Frame({ title, heading = title, frame, at, act, here, chosen = '', readable = false, children }: Props) {
  const t = useT()
  const visit = useVisit()
  const [naming, setNaming] = useState(false)
  act.place.current = here
  const start = withQuery('/new', at === 'label' ? { label: chosen } : at === 'book' ? { book: chosen } : {})
  return (
    <Page title={title} width={readable ? 'readable' : 'full'}>
      <AppHeader title={heading} />
      {frame.books.some(canWrite) ? <NavAction label={t('person.new')} icon="plus" onPress={() => void visit('get', start)} /> : null}
      <NavSection>
        <NavItem label={t('nav.all')} icon="people" to="/" active={at === 'all'} count={shownCount(frame.total)} />
        <NavItem label={t('nav.starred')} icon="star" to="/?view=starred" active={at === 'starred'} />
        <NavItem label={t('nav.often')} icon="comment" to="/often" active={at === 'often'} />
        <NavItem label={t('nav.others')} icon="user" to="/others" active={at === 'others'} />
      </NavSection>
      <LabelNav frame={frame} at={at} chosen={chosen} onNew={() => setNaming(true)} />
      {frame.books.length > 1 ? (
        <NavSection title={t('nav.books')}>
          {frame.books.map((book) => (
            <NavItem key={book.id} label={book.role === 'owner' ? book.name : `${book.name} (${book.owner})`} colour={asHex(book.colour)} to={listPath({ book: book.id })} active={at === 'book' && chosen === book.id} count={shownCount(book.count)} />
          ))}
        </NavSection>
      ) : null}
      <NavSection title={t('nav.tools')}>
        {TOOLS.map((tool) => (
          <NavItem key={tool.at} label={t(tool.key)} icon={tool.icon} to={tool.to} active={at === tool.at} />
        ))}
      </NavSection>
      {naming ? <NewLabel frame={frame} act={act} onClose={() => setNaming(false)} /> : null}
      <Unsaved here={here} />
      <Loading frame={frame} here={here} />
      {QUIET.includes(at) || (at === 'person' && frame.undo?.count !== 1) ? null : <UndoLine frame={frame} act={act} here={here} />}
      {children}
      {act.message === '' ? null : <Toast message={act.message} />}
      <Keys frame={frame} />
    </Page>
  )
}
