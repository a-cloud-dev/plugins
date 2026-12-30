import { Checkbox, ColourField, Dialog, NavItem, NavSection, Select, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, put, type Named, type Shelf } from '../generated.ts'
import type { Asking, Entry } from './Side.tsx'
import { COLOURS, colourOf, HEXES, indented, innerOf, treeOf } from './tags.ts'
import type { Browsing } from './useShelf.ts'
import { NOTHING } from './wanted.ts'

const MANY = 30
const LONGEST = 100

type Given = { shelf: Shelf; browsing: Browsing; entry: Entry; onAsk: (asking: Asking) => void }

function TagDialog({ tag, shelf, browsing, onClose }: { tag: Named | null; shelf: Shelf; browsing: Browsing; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(tag?.name ?? '')
  const [parent, setParent] = useState(tag?.parent ?? null)
  const [colour, setColour] = useState(colourOf(tag ?? undefined))
  const [isInbox, setInbox] = useState(tag?.is_inbox ?? false)
  const own = tag ? innerOf(shelf.tags, tag.id) : []
  const parents = treeOf(shelf.tags).filter((branch) => !own.includes(branch.tag.id))
  const save = async () => {
    const shape = { name, parent, colour, is_inbox: isInbox }
    const { act } = browsing
    if (await (tag ? act.run('put', put(`/tags/${tag.id}`), shape) : act.run('post', post('/labels'), shape))) onClose()
  }
  return (
    <Dialog title={t(tag ? 'label.change' : 'label.add')} open onClose={onClose} confirm={{ label: t('save'), disabled: !name.trim() }} onConfirm={() => void save()}>
      <Stack gap={3}>
        <TextField label={t('own.name')} value={name} maxLength={LONGEST} onChange={setName} autoFocus />
        <ColourField label={t('colour')} value={colour} options={COLOURS.map((value) => ({ value, label: t(`colour.${value}`) }))} onChange={(next) => setColour(COLOURS.find((one) => one === next) ?? 'gray')} />
        {parents.length > 0 ? <Select label={t('label.parent')} search={parents.length > MANY} value={parent === null ? '' : String(parent)} options={[{ value: '', label: t('label.top') }, ...parents.map((branch) => ({ value: String(branch.tag.id), label: indented(branch) }))]} onChange={(next) => setParent(next === '' ? null : Number(next))} /> : null}
        <Checkbox label={t('label.inbox')} checked={isInbox} onChange={setInbox} />
        <Text tone="muted" size="small">{t('label.inbox.text')}</Text>
      </Stack>
    </Dialog>
  )
}

export function Tags({ shelf, browsing, entry, onAsk }: Given) {
  const t = useT()
  const [editing, setEditing] = useState<{ tag: Named | null } | null>(null)
  const { tags, wanted, folders } = shelf
  const tree = treeOf(tags)
  const open = tree.find(({ tag }) => tag.id === wanted.tag)?.root
  const shown = tags.length > MANY ? tree.filter(({ depth, root }) => depth === 0 || root === open) : tree
  const choose = (tag: Named, what: string) => {
    if (what === 'change') setEditing({ tag })
    else onAsk({ path: `/labels/${tag.id}`, title: tag.name, text: t('label.remove.text'), label: t('delete') })
  }
  if (folders.length === 0) return null
  return (
    <>
      <NavSection title={t('tags')} action={t('label.add')} onAction={() => setEditing({ tag: null })}>
        {shown.map((branch) => (
          <NavItem
            key={branch.tag.id}
            label={indented(branch)}
            colour={HEXES[colourOf(branch.tag)]}
            {...entry({ ...NOTHING, tag: branch.tag.id })}
            menu={[
              { id: 'change', label: t('label.change'), icon: 'edit' },
              { id: 'delete', label: t('label.remove'), icon: 'trash', danger: true },
            ]}
            onChoose={(what) => choose(branch.tag, what)}
          />
        ))}
      </NavSection>
      {editing ? <TagDialog tag={editing.tag} shelf={shelf} browsing={browsing} onClose={() => setEditing(null)} /> : null}
    </>
  )
}
