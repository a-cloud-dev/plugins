import { Dialog, NavAction, NavItem, NavSection, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { remove, type Shelf } from '../generated.ts'
import { Desk, useOthers } from './Desk.tsx'
import { FilingSetup } from './Filing.tsx'
import { BLANK, Rule } from './Rule.tsx'
import { nameOf } from './said.ts'
import type { Browsing } from './useShelf.ts'
import { FILES, type Uploads } from './useUploads.ts'
import { addressOf, isSame, NOTHING } from './wanted.ts'

type Asking = { path: `/folders/${string}` | `/views/${string}` | `/rules/${string}`; title: string; text: string; label: string }

type Entry = (next: Shelf['wanted']) => { to: string; active: boolean; onPress: () => void }

function Adding({ shelf, browsing, uploads, onAdd }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; onAdd: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const [isFiling, setFiling] = useState(false)
  const [isDesk, setDesk] = useState(false)
  return (
    <>
      <NavAction
        label={t('add')}
        icon="plus"
        items={[
          { id: 'upload', label: t('upload'), icon: 'upload', file: { accept: FILES, multiple: true } },
          { id: 'camera', label: t('camera'), icon: 'picture' },
          { id: 'folder', label: t('folder.add'), icon: 'folder' },
          { id: 'desk', label: shelf.desk === null ? t('desk') : fill('desk.now', { name: shelf.desk.name }), icon: 'inbox', separator: true },
          { id: 'filing', label: t('filing'), icon: 'archive' },
        ]}
        onChoose={(id) => (id === 'folder' ? onAdd() : id === 'camera' ? uploads.shoot() : id === 'filing' ? setFiling(true) : setDesk(true))}
        onFile={({ files }) => uploads.take(files)}
      />
      {isDesk ? <Desk shelf={shelf} browsing={browsing} uploads={uploads} onClose={() => setDesk(false)} /> : null}
      {isFiling ? <FilingSetup shelf={shelf} browsing={browsing} onClose={() => setFiling(false)} /> : null}
    </>
  )
}

function Rules({ shelf, entry, onAsk, onAdd }: { shelf: Shelf; entry: Entry; onAsk: (asking: Asking) => void; onAdd: () => void }) {
  const t = useT()
  const ruleName = ({ sender, words, kind, tag }: Shelf['rules'][number]) =>
    `${[nameOf(shelf.senders, sender), words].filter(Boolean).join(' + ')} → ${[nameOf(shelf.tags, tag), nameOf(shelf.kinds, kind)].filter(Boolean).join(', ')}`
  if (shelf.rules.length === 0) return null
  return (
    <NavSection title={t('rules')} action={t('rule.add')} onAction={onAdd}>
      {shelf.rules.map((rule) => (
        <NavItem
          key={rule.id}
          label={ruleName(rule)}
          icon="tag"
          {...entry({ ...NOTHING, sender: rule.sender, words: rule.words })}
          menu={[{ id: 'delete', label: t('rule.remove'), icon: 'trash', danger: true }]}
          onChoose={() => onAsk({ path: `/rules/${rule.id}`, title: ruleName(rule), text: t('rule.remove.text'), label: t('delete') })}
        />
      ))}
    </NavSection>
  )
}

export function Side({ shelf, browsing, uploads, isChecking, onAdd }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; isChecking: boolean; onAdd: () => void }) {
  const t = useT()
  const { wanted, state, folders, views } = shelf
  const others = useOthers(shelf)
  const [isRuling, setRule] = useState(false)
  const [asking, setAsking] = useState<Asking | null>(null)
  const entry: Entry = (next) => ({ to: addressOf(next), active: isSame({ ...wanted, order: null }, { ...next, order: null }), onPress: () => browsing.show(next) })
  const confirm = () => {
    if (asking) void browsing.act.run('delete', remove(asking.path))
    setAsking(null)
  }
  return (
    <>
      {isChecking ? null : <Adding shelf={shelf} browsing={browsing} uploads={uploads} onAdd={onAdd} />}
      <NavSection>
        <NavItem label={t('all')} icon="folder" count={state.all} {...entry(NOTHING)} />
        {state.open > 0 ? <NavItem label={t('open.proposals')} icon="check" count={state.open} {...entry({ ...NOTHING, show: 'open' })} /> : null}
        {state.aside > 0 ? <NavItem label={t('show.aside')} icon="clock" count={state.aside} {...entry({ ...NOTHING, show: 'aside' })} /> : null}
        {state.twice > 0 ? <NavItem label={t('twice')} icon="copy" count={state.twice} {...entry({ ...NOTHING, show: 'twice' })} /> : null}
        {state.unread > 0 ? <NavItem label={t('unread')} icon="warning" count={state.unread} {...entry({ ...NOTHING, show: 'unread' })} /> : null}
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
      <Rules shelf={shelf} entry={entry} onAsk={setAsking} onAdd={() => setRule(true)} />
      {folders.length > 0 ? (
        <NavSection title={t('folders')}>
          {folders.filter(({ id, root }) => root || id === shelf.desk?.place).map((folder) => (
            <NavItem
              key={folder.id}
              label={folder.name}
              icon={folder.id === shelf.desk?.place ? 'inbox' : 'folder'}
              problem={folder.id === shelf.desk?.place && others ? { text: others } : undefined}
              {...entry({ ...NOTHING, place: folder.id })}
              menu={folder.root ? [{ id: 'remove', label: t('folder.remove'), icon: 'close', danger: true }] : undefined}
              onChoose={() => setAsking({ path: `/folders/${folder.source}`, title: folder.name, text: t('folder.remove.text'), label: t('remove') })}
            />
          ))}
        </NavSection>
      ) : null}
      {isRuling ? <Rule start={BLANK} shelf={shelf} browsing={browsing} onClose={() => setRule(false)} /> : null}
      <Dialog title={asking?.title ?? ''} open={asking !== null} onClose={() => setAsking(null)} confirm={{ label: asking?.label ?? '', danger: true }} onConfirm={confirm}>
        <Text>{asking?.text ?? ''}</Text>
      </Dialog>
    </>
  )
}
