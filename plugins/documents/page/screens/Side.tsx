import { Dialog, NavAction, NavItem, NavSection, Text, useFormat, useState, useT } from '@a-cloud/ui'
import { remove, type Shelf } from '../generated.ts'
import { BLANK, Rule } from './Rule.tsx'
import { nameOf } from './said.ts'
import type { Browsing } from './useShelf.ts'
import { PDFS, type Uploads } from './useUploads.ts'
import { addressOf, isSame, NOTHING } from './wanted.ts'

type Asking = { path: `/folders/${string}` | `/views/${string}` | `/rules/${string}`; title: string; text: string; label: string }

export function Side({ shelf, browsing, uploads, isChecking, onAdd }: { shelf: Shelf; browsing: Browsing; uploads: Uploads; isChecking: boolean; onAdd: () => void }) {
  const t = useT()
  const { fill } = useFormat()
  const { wanted, state, folders, views } = shelf
  const [asking, setAsking] = useState<Asking | null>(null)
  const entry = (next: typeof wanted) => ({ to: addressOf(next), active: isSame({ ...wanted, order: null }, { ...next, order: null }), onPress: () => browsing.show(next) })
  const [isRuling, setRule] = useState(false)
  const ruleName = ({ sender, words, kind, tag }: Shelf['rules'][number]) =>
    `${[nameOf(shelf.senders, sender), words].filter(Boolean).join(' + ')} → ${[nameOf(shelf.tags, tag), nameOf(shelf.kinds, kind)].filter(Boolean).join(', ')}`
  const confirm = () => {
    if (asking) void browsing.act.run('delete', remove(asking.path))
    setAsking(null)
  }
  return (
    <>
      {isChecking ? null : <NavAction
        label={t('add')}
        icon="plus"
        items={[
          { id: 'upload', label: t('upload'), icon: 'upload', file: { accept: PDFS, multiple: true } },
          { id: 'folder', label: t('folder.add'), icon: 'folder' },
          { id: 'desk', label: shelf.desk === null ? t('desk') : fill('desk.now', { name: shelf.desk }), icon: 'settings', separator: true },
        ]}
        onChoose={(id) => (id === 'folder' ? onAdd() : uploads.ask())}
        onFile={({ files }) => uploads.take(files)}
      />}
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
      {shelf.rules.length > 0 ? (
        <NavSection title={t('rules')} action={t('rule.add')} onAction={() => setRule(true)}>
          {shelf.rules.map((rule) => (
            <NavItem
              key={rule.id}
              label={ruleName(rule)}
              icon="tag"
              {...entry({ ...NOTHING, sender: rule.sender, words: rule.words })}
              menu={[{ id: 'delete', label: t('rule.remove'), icon: 'trash', danger: true }]}
              onChoose={() => setAsking({ path: `/rules/${rule.id}`, title: ruleName(rule), text: t('rule.remove.text'), label: t('delete') })}
            />
          ))}
        </NavSection>
      ) : null}
      {folders.length > 0 ? (
        <NavSection title={t('folders')}>
          {folders.filter(({ root }) => root).map((folder) => (
            <NavItem
              key={folder.id}
              label={folder.name}
              icon="folder"
              {...entry({ ...NOTHING, place: folder.id })}
              menu={[{ id: 'remove', label: t('folder.remove'), icon: 'close', danger: true }]}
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
