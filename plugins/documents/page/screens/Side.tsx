import { Dialog, NavAction, NavItem, NavSection, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { remove, type Shelf } from '../generated.ts'
import { Desk, useOthers } from './Desk.tsx'
import { ArchiveSetup } from './Archive.tsx'
import { FilingSetup } from './Filing.tsx'
import { OwnFields } from './OwnFields.tsx'
import { Rules } from './Rules.tsx'
import { Tags } from './Tags.tsx'
import type { Reaching } from './useReach.ts'
import type { Browsing } from './useShelf.ts'
import { FILES, type Uploads } from './useUploads.ts'
import { addressOf, isSame, NOTHING } from './wanted.ts'

export type Asking = { path: `/folders/${string}` | `/views/${string}` | `/rules/${string}` | `/labels/${string}`; title: string; text: string; label: string }

export type Entry = (next: Shelf['wanted']) => { to: string; active: boolean; onPress: () => void }

function Adding({ shelf, browsing, uploads, reaching, onAdd }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; reaching: Reaching; onAdd: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const [setting, setSetting] = useState<string | null>(null)
  const close = () => setSetting(null)
  return (
    <>
      <NavAction
        label={t('add')}
        icon="plus"
        items={[
          { id: 'upload', label: t('upload'), icon: 'upload', file: { accept: FILES, multiple: true } },
          { id: 'camera', label: t('camera'), icon: 'picture' },
          { id: 'folder', label: t('folder.add'), icon: 'folder' },
          ...(reaching.isOffered ? [{ id: 'reach', label: t('reach'), icon: 'search' as const }] : []),
          { id: 'desk', label: shelf.desk === null ? t('desk') : fill('desk.now', { name: shelf.desk.name }), icon: 'inbox', separator: true },
          { id: 'filing', label: t('filing'), icon: 'archive' },
          { id: 'archive', label: t('archive'), icon: 'bookmark' },
          { id: 'own', label: t('own'), icon: 'edit' },
        ]}
        onChoose={(id) => (id === 'folder' ? onAdd() : id === 'reach' ? reaching.begin() : id === 'camera' ? uploads.shoot() : setSetting(id))}
        onFile={({ files }) => uploads.take(files)}
      />
      {setting === 'desk' ? <Desk shelf={shelf} browsing={browsing} uploads={uploads} onClose={close} /> : null}
      {setting === 'own' ? <OwnFields shelf={shelf} browsing={browsing} onClose={close} /> : null}
      {setting === 'filing' ? <FilingSetup shelf={shelf} browsing={browsing} onClose={close} /> : null}
      {setting === 'archive' ? <ArchiveSetup shelf={shelf} browsing={browsing} onLabels={() => browsing.setPrinting(true)} onClose={close} /> : null}
    </>
  )
}

export function Side({ shelf, browsing, uploads, reaching, isChecking, onAdd }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; reaching: Reaching; isChecking: boolean; onAdd: () => void }) {
  const t = useT()
  const { wanted, state, folders, views } = shelf
  const others = useOthers(shelf)
  const [asking, setAsking] = useState<Asking | null>(null)
  const entry: Entry = (next) => ({ to: addressOf(next), active: isSame({ ...wanted, order: null }, { ...next, order: null }), onPress: () => browsing.show(next) })
  const confirm = () => {
    if (asking) void browsing.act.run('delete', remove(asking.path))
    setAsking(null)
  }
  return (
    <>
      {isChecking ? null : <Adding shelf={shelf} browsing={browsing} uploads={uploads} reaching={reaching} onAdd={onAdd} />}
      <NavSection>
        <NavItem label={t('all')} icon="folder" count={state.all} {...entry(NOTHING)} />
        {state.open > 0 ? <NavItem label={t('open.proposals')} icon="check" count={state.open} {...entry({ ...NOTHING, show: 'open' })} /> : null}
        {state.aside > 0 ? <NavItem label={t('show.aside')} icon="clock" count={state.aside} {...entry({ ...NOTHING, show: 'aside' })} /> : null}
        {state.due > 0 ? <NavItem label={t('show.due')} icon="calendar" count={state.due} {...entry({ ...NOTHING, show: 'due' })} /> : null}
        {state.twice > 0 ? <NavItem label={t('twice')} icon="copy" count={state.twice} {...entry({ ...NOTHING, show: 'twice' })} /> : null}
        {state.unread > 0 ? <NavItem label={t('unread')} icon="warning" count={state.unread} {...entry({ ...NOTHING, show: 'unread' })} /> : null}
        {state.away > 0 ? <NavItem label={t('show.away')} icon="undo" count={state.away} {...entry({ ...NOTHING, show: 'away' })} /> : null}
      </NavSection>
      {views.length > 0 ? (
        <NavSection title={t('views')}>
          {views.map((view) => (
            <NavItem
              key={view.id}
              label={view.name}
              icon="bookmark"
              {...entry(view.wanted)}
              menu={[{ id: 'delete', label: t('view.remove'), icon: 'trash', danger: true }]}
              onChoose={() => setAsking({ path: `/views/${view.id}`, title: view.name, text: t('view.remove'), label: t('delete') })}
            />
          ))}
        </NavSection>
      ) : null}
      <Tags shelf={shelf} browsing={browsing} entry={entry} onAsk={setAsking} />
      <Rules shelf={shelf} browsing={browsing} entry={entry} onAsk={setAsking} />
      {folders.length > 0 ? (
        <NavSection title={t('folders')}>
          {folders.filter(({ id, root }) => root || id === shelf.desk?.place).map((folder) => (
            <NavItem
              key={folder.id}
              label={folder.name}
              icon={folder.id === shelf.desk?.place ? 'inbox' : folder.reach ? 'search' : 'folder'}
              problem={folder.id === shelf.desk?.place && others ? { text: others } : undefined}
              {...entry({ ...NOTHING, place: folder.id })}
              menu={folder.root ? [{ id: 'remove', label: t(folder.reach ? 'reach.remove' : 'folder.remove'), icon: 'close', danger: true }] : undefined}
              onChoose={() => setAsking({ path: `/folders/${folder.source}`, title: folder.name, text: t(folder.reach ? 'reach.remove.text' : 'folder.remove.text'), label: t('remove') })}
            />
          ))}
        </NavSection>
      ) : null}
      <Dialog title={asking?.title ?? ''} open={asking !== null} onClose={() => setAsking(null)} confirm={{ label: asking?.label ?? '', danger: true }} onConfirm={confirm}>
        <Text>{asking?.text ?? ''}</Text>
      </Dialog>
    </>
  )
}
