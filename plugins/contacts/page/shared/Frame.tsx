import { AppHeader, Hotkey, NavAction, NavItem, NavSection, Page, Toast, useNarrow, useState, useFormat, useT, useVisit, type IconName } from '@a-cloud/ui'
import { didText } from '../parts/EventList.tsx'
import type { Act } from './act.ts'
import { asHex } from './colours.ts'
import { NameDialog } from './NameDialog.tsx'
import { useLeave } from './leave.tsx'
import { listPath, withQuery } from './paths.ts'
import { useSearch } from './search.ts'
import { useUndoShown } from './undo.ts'
import { bookTitle, canWrite, type FrameData, type Query } from './types.ts'

export type Place = 'all' | 'starred' | 'hidden' | 'directory' | 'often' | 'others' | 'label' | 'book' | 'person' | 'merge' | 'exchange' | 'history' | 'bin' | 'books'
type Children = Parameters<typeof Page>[0]['children']
type Props = { title: string; heading?: string; frame: FrameData; at: Place; act: Act; here: string; chosen?: string; readable?: boolean; quiet?: boolean; unsaved?: boolean; above?: { label: string; to: string }; query?: Query; directory?: string; actions?: Children; children?: Children }

const TOOLS: { at: Place; icon: IconName; to: string; key: string }[] = [
  { at: 'merge', icon: 'copy', to: '/merge', key: 'nav.merge' },
  { at: 'exchange', icon: 'upload', to: '/exchange', key: 'import' },
  { at: 'bin', icon: 'trash', to: '/bin', key: 'nav.bin' },
]
const LISTS: Place[] = ['all', 'starred', 'hidden', 'label', 'book']
const SETTINGS: (typeof TOOLS)[number] = { at: 'books', icon: 'settings', to: '/books', key: 'nav.books' }

function NewLabel({ frame, act, onClose }: Pick<Props, 'frame' | 'act'> & { onClose: () => void }) {
  const t = useT()
  const save = async (name: string) => {
    if (await act.run('post', '/labels', { name })) onClose()
  }
  return <NameDialog title={t('label.new')} label={t('label.name')} busy={act.busy} taken={frame.labels.map((label) => label.name)} onSave={(name) => void save(name)} onClose={onClose} />
}

function LabelNav({ frame, at, chosen, onNew }: Pick<Props, 'frame' | 'at' | 'chosen'> & { onNew: () => void }) {
  const t = useT()
  return (
    <NavSection title={t('nav.labels')} action={t('label.new')} onAction={onNew}>
      {frame.labels.map((label) => (
        <NavItem key={label.name} label={label.name} icon="tag" to={listPath({ label: label.name })} active={at === 'label' && chosen === label.name} count={label.count} />
      ))}
    </NavSection>
  )
}

function Keys({ frame, leave }: { frame: FrameData; leave: (path: string) => void }) {
  const t = useT()
  const go = (path: string) => () => leave(path)
  return (
    <>
      {frame.books.some(canWrite) ? <Hotkey keys="c" label={t('person.new')} onPress={go('/new')} /> : null}
      <Hotkey keys="g c" label={t('nav.all')} onPress={go('/')} />
      <Hotkey keys="g s" label={t('nav.starred')} onPress={go('/?view=starred')} />
      <Hotkey keys="g m" label={t('nav.merge')} onPress={go('/merge')} />
      <Hotkey keys="g b" label={t('nav.bin')} onPress={go('/bin')} />
    </>
  )
}

const QUIET: Place[] = ['exchange', 'books', 'history']

function Told({ frame, act, here, quiet }: { frame: FrameData; act: Act; here: string; quiet: boolean }) {
  const t = useT()
  const format = useFormat()
  const visit = useVisit()
  const { undo } = frame
  const shown = useUndoShown(undo?.step ?? '', here)
  const said = act.message === '' ? null : <Toast message={act.message} action={act.again && t('again')} onAction={act.again} />
  if (!undo || quiet) return said
  const back = async () => {
    const done = await act.tell<{ restored: number; skipped: number }>('/undo', { step: undo.step }, ({ skipped }) => (skipped > 0 ? format.fill('undo.some', { n: skipped }) : t('undo.done')))
    if (done) await visit('get', undo.action === 'created' && here.startsWith('/c/') ? '/' : here)
  }
  return (
    <>
      {said ?? (shown ? <Toast key={undo.step} message={didText(t, format, undo)} action={t('undo')} onAction={() => void back()} /> : null)}
      <Hotkey keys="z" label={t('undo')} onPress={() => void back()} />
    </>
  )
}

export function Frame({ title, heading = title, frame, at, act, here, chosen = '', readable = false, quiet = false, unsaved, above, query, directory, actions, children }: Props) {
  const t = useT()
  const { leave, question } = useLeave(unsaved)
  const isPhone = useNarrow()
  const tools = isPhone ? [...TOOLS, SETTINGS] : TOOLS
  const canStart = frame.books.some(canWrite) && (!isPhone || LISTS.includes(at))
  const [naming, setNaming] = useState(false)
  act.place.current = here
  const search = useSearch({ query, directory }, frame.books.some(canWrite), leave)
  const start = withQuery('/new', at === 'label' ? { label: chosen } : at === 'book' ? { book: chosen } : {})
  return (
    <Page title={title} width={readable ? 'readable' : 'full'} heading="page" settings="/books" unsaved={unsaved} {...search}>
      <AppHeader title={heading} actions={actions} back={above?.label} onBack={above ? () => leave(above.to) : undefined} />
      {canStart ? <NavAction label={t('person.new')} icon="plus" onPress={() => leave(start)} /> : null}
      <NavSection>
        <NavItem label={t('nav.all')} icon="people" to="/" active={at === 'all'} count={frame.total} />
        <NavItem label={t('nav.starred')} icon="star" to="/?view=starred" active={at === 'starred'} />
        <NavItem label={t('nav.directory')} icon="contents" to="/directory" active={at === 'directory'} />
        {frame.has_written || at === 'often' ? <NavItem label={t('nav.often')} icon="comment" to="/often" active={at === 'often'} /> : null}
        {frame.has_written || at === 'others' ? <NavItem label={t('nav.others')} icon="user" to="/others" active={at === 'others'} /> : null}
      </NavSection>
      <LabelNav frame={frame} at={at} chosen={chosen} onNew={() => setNaming(true)} />
      {frame.books.length > 1 ? (
        <NavSection title={t('nav.books')}>
          {frame.books.map((book) => (
            <NavItem key={book.id} label={bookTitle(book)} colour={asHex(book.colour)} to={listPath({ book: book.id })} active={at === 'book' && chosen === book.id} count={book.count} />
          ))}
        </NavSection>
      ) : null}
      <NavSection title={t('nav.tools')}>
        {tools.map((tool) => (
          <NavItem key={tool.at} label={t(tool.key)} icon={tool.icon} to={tool.to} active={at === tool.at} />
        ))}
      </NavSection>
      {naming ? <NewLabel frame={frame} act={act} onClose={() => setNaming(false)} /> : null}
      <Told frame={frame} act={act} here={here} quiet={quiet || QUIET.includes(at) || (at === 'person' && frame.undo?.count !== 1)} />
      {children}
      <Keys frame={frame} leave={leave} />
      {question}
    </Page>
  )
}
