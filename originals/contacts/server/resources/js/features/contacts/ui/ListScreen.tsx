import { useReducer } from 'react'
import type { ContactList, ContactSummary } from '@/types/api'
import { Button } from '@/ui/Button'
import { Empty as EmptyBlock } from '@/ui/Empty'
import { RowCheck } from '@/ui/RowCheck'
import { moveFocus, useKeyMap } from '@/ui/hooks/useHotkeys'
import type { ContactsTranslator } from '../messages'
import { contactsApi } from '../data/contactsApi'
import { STARRED, listName } from '../model/display'
import { mergeLabels, usePendingLabels } from '../model/pendingLabels'
import { PAGE_SIZE, listView, type ContactsView } from '../model/route'
import { NONE, addMany, toggle, type Selection } from '../model/selection'
import { useContactActions } from '../state/actions'
import { useContacts } from '../state/context'
import { ContactRow, COLUMN } from './ContactRow'
import { LabelDialog } from './LabelDialog'
import { Pager } from './Pager'
import { ContactsSearch } from './ContactsSearch'
import { ScreenHeader } from './ScreenHeader'
import { SelectionBar } from './SelectionBar'
import { rowMenu, selectionLabelEntries } from './listMenus'
import { useListMerge } from './useListMerge'
import { FileUpIcon, PlusIcon, SearchIcon, UsersIcon } from 'lucide-react'

type ListView = Extract<ContactsView, { kind: 'list' }>

type State = { selection: Selection; newLabel: boolean }
type Action = { type: 'set'; selection: Selection } | { type: 'newLabel'; open: boolean }

function reduce(state: State, action: Action): State {
  return action.type === 'set' ? { ...state, selection: action.selection } : { ...state, newLabel: action.open }
}

function Columns({ selecting, all, onToggleAll }: { selecting: boolean; all: boolean | 'indeterminate'; onToggleAll: () => void }) {
  const { t } = useContacts()
  const cell = 'truncate'
  return (
    <div className="sticky top-toolbar z-10 hidden h-row shrink-0 items-center gap-3 border-b border-border bg-sidebar px-6 text-xs font-medium text-muted-foreground md:flex">
      <span className="w-4 shrink-0">
        <RowCheck checked={selecting ? all : false} onChange={onToggleAll} label={t('con.selection.toggleAll')} />
      </span>
      <span className="size-5 shrink-0" />
      <span className="min-w-0 flex-2">{t('con.col.name')}</span>
      <span className={`${COLUMN.email} ${cell}`}>{t('con.col.email')}</span>
      <span className={COLUMN.phone}>{t('con.col.phone')}</span>
      <span className={COLUMN.company}>{t('con.col.company')}</span>
      <span className={COLUMN.labels}>{t('con.col.labels')}</span>
      <span className={COLUMN.actions} />
    </div>
  )
}

function titleOf(t: ContactsTranslator, list: ContactList, view: ListView): string {
  if (view.q) return t.plural('con.title.results', list.total)
  if (view.label) return `${view.label === STARRED ? t('con.starred') : view.label} (${list.total})`
  return t('con.title.all', { n: list.total })
}

function ListEmpty({ view }: { view: ListView }) {
  const { t, go, defaultBook } = useContacts()
  if (!view.q && !view.label && !view.book) {
    return (
      <EmptyBlock
        icon={UsersIcon}
        title={t('con.empty.title')}
        body={t('con.empty.body')}
        action={
          <>
            <Button variant="filled" icon={PlusIcon} onClick={() => go({ kind: 'new', book: defaultBook })}>{t('con.create')}</Button>
            <Button variant="outlined" icon={FileUpIcon} onClick={() => go({ kind: 'import', book: null })}>{t('con.import')}</Button>
          </>
        }
      />
    )
  }
  return <EmptyBlock icon={SearchIcon} title={t('con.noResults')} body={view.q ? t('con.noResults.body', { q: view.q }) : undefined} role="status" />
}

export function ListScreen({ list, view }: { list: ContactList; view: ListView }) {
  const { t, go, canWrite, counts } = useContacts()
  const actions = useContactActions()
  const merge = useListMerge()
  const pending = usePendingLabels()
  const [state, dispatch] = useReducer(reduce, { selection: NONE, newLabel: false })
  const { selection } = state
  const selecting = selection.size > 0
  const known = mergeLabels(counts.labels.map((entry) => entry.name).filter((name) => name !== STARRED), pending)
  const targets = [...selection.values()]
  const writable = targets.every((target) => canWrite(target.addressBookId))
  const open = (contact: ContactSummary) => go({ kind: 'detail', book: contact.addressBookId, uid: contact.uid })
  const edit = (contact: ContactSummary) => go({ kind: 'edit', book: contact.addressBookId, uid: contact.uid })
  const clear = () => dispatch({ type: 'set', selection: NONE })
  const selectAll = async () => dispatch({ type: 'set', selection: addMany(selection, await contactsApi.everyone(view)) })
  useKeyMap({
    j: () => moveFocus('[data-row-link]', 1),
    k: () => moveFocus('[data-row-link]', -1),
    ...(selecting ? { Escape: clear } : {}),
  })
  const title = titleOf(t, list, view)
  const pager = <Pager offset={view.offset} shown={list.contacts.length} total={list.total} size={PAGE_SIZE} onPage={(offset) => go(listView({ ...view, offset }))} />

  return (
    <div className="flex min-h-full flex-col max-md:pb-20">
      {selecting ? (
        <SelectionBar
          count={selection.size}
          total={list.total}
          labelEntries={selectionLabelEntries({ t, selection, known, onToggle: (name, on) => void actions.relabel(targets, on ? [name] : [], on ? [] : [name], t('con.labelApplied')).then(clear), onNew: () => dispatch({ type: 'newLabel', open: true }) })}
          canMerge={selection.size > 1 && writable}
          canWrite={writable}
          onClear={clear}
          onSelectAll={() => void selectAll()}
          onExport={() => actions.exportSelection(targets)}
          onMerge={() => void merge(targets).then(clear)}
          onDelete={() => void actions.remove(targets).then(clear)}
        />
      ) : (
        <ScreenHeader title={title} actions={pager}><ContactsSearch /></ScreenHeader>
      )}
      {list.isTruncated ? <p role="note" className="border-b border-border px-6 py-2 text-sm text-muted-foreground">{t('con.truncated', { n: list.total })}</p> : null}
      {list.total === 0 ? (
        <ListEmpty view={view} />
      ) : (
        <>
          <Columns selecting={selecting} all={selection.size >= list.total ? true : 'indeterminate'} onToggleAll={() => (selecting ? clear() : void selectAll())} />
          <div key={`${view.book}|${view.q}|${view.label}|${view.offset}`} role="list" aria-label={t('con.list.label')}>
            {list.contacts.map((contact) => (
              <ContactRow
                key={contact.id}
                contact={contact}
                selected={selection.has(contact.id)}
                selecting={selecting}
                onOpen={open}
                onEdit={edit}
                onStar={(entry) => void actions.setFavorite(entry, !entry.isFavorite)}
                canWrite={canWrite(contact.addressBookId)}
                onToggle={(entry) => dispatch({ type: 'set', selection: toggle(selection, entry) })}
                menu={(entry) => rowMenu({ t, entry, canWrite: canWrite(entry.addressBookId), onEdit: edit, onExport: (target) => actions.exportSelection([target]), onDelete: (target) => void actions.remove([target]), name: listName(entry) })}
              />
            ))}
          </div>
        </>
      )}
      <LabelDialog
        open={state.newLabel}
        title={t('con.label.new')}
        initial=""
        confirm={t('con.label.apply')}
        taken={known}
        onClose={() => dispatch({ type: 'newLabel', open: false })}
        onSubmit={(name) => {
          dispatch({ type: 'newLabel', open: false })
          void actions.relabel(targets, [name], [], t('con.labelApplied')).then(clear)
        }}
      />
    </div>
  )
}
