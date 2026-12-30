import { Button, Callout, List, ListItem, Menu, Row, Stack, useAct, useEffect, useFormat, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { HOLE } from '../ask/flow.ts'
import type { Offer } from '../shared/Frame.tsx'
import { copyOf, make, SIGNS } from '../shared/kinds.ts'
import { hasOptions, isAsked, KINDS, type Item, type Kind } from '../shared/types.ts'
import { Card } from './Card.tsx'
import type { Desk } from './usePaper.ts'

type Props = { form: number; desk: Desk; work: Desktop; quiz: boolean; canEdit: boolean; onOffer: (offer: Offer) => void }

export const named = (text: string, items: Item[], untitled: string): string => text.replace(HOLE, (_, id: string) => `{${items.find((item) => item.id === id)?.title || untitled}}`)

export function placedAt(items: Item[], moved: string[], before: string | null): Item[] {
  const rest = items.filter(({ id }) => !moved.includes(id))
  const at = before === null ? rest.length : rest.findIndex(({ id }) => id === before)
  const taken = moved.flatMap((id) => items.filter((item) => item.id === id))
  return at < 0 ? items : [...rest.slice(0, at), ...taken, ...rest.slice(at)]
}

export type Desktop = { chosen: string | null; fresh: string | null; choose: (id: string | null) => void; add: (item: Item, after?: string | null) => void }

export function useQuestions(desk: Desk): Desktop {
  const [chosen, setChosen] = useState<string | null>(null)
  const [fresh, setFresh] = useState<string | null>(null)
  const { doc } = desk
  useEffect(() => {
    if (chosen !== null && !doc.items.some(({ id }) => id === chosen)) setChosen(null)
  }, [doc.items])
  const add: Desktop['add'] = (item, after = chosen) => {
    const at = doc.items.findIndex(({ id }) => id === after)
    const place = at < 0 ? doc.items.length : at + 1
    desk.edit({ ...doc, items: [...doc.items.slice(0, place), item, ...doc.items.slice(place)] })
    setChosen(item.id)
    setFresh(item.id)
  }
  return { chosen, fresh, choose: setChosen, add }
}

export const useKinds = () => {
  const t = useT()
  return KINDS.map((kind, at) => ({ id: kind, label: t(`kind.${kind}`), icon: SIGNS[kind], separator: at > 0 && isAsked(kind) !== isAsked(KINDS[at - 1] ?? kind) }))
}

export const kindOf = (chosen: string): Kind | undefined => KINDS.find((kind) => kind === chosen)

function AddMenu({ onAdd }: { onAdd: (kind: Kind) => void }) {
  const t = useT()
  const kinds = useKinds()
  const choose = (chosen: string) => {
    const kind = kindOf(chosen)
    if (kind) onAdd(kind)
  }
  return (
    <Row gap={2} wrap>
      <Button variant="filled" onPress={() => onAdd('one')}>{t('question.add')}</Button>
      <Menu label={t('question.add.kind')} items={kinds} onChoose={choose} />
    </Row>
  )
}

const useAbout = () => {
  const t = useT()
  const { many } = useFormat()
  return ({ kind, options, hint, rows }: Item): string => {
    const chosen = options.map(({ text }) => text).filter((text) => text !== '')
    const words = hasOptions(kind) ? chosen.slice(0, 4).join(', ') || t('options.none') : kind === 'grid' ? many('grid.about', rows.length) : hint
    return [t(`kind.${kind}`), words].filter((part) => part !== '').join(' · ').slice(0, 200)
  }
}

export function Questions({ form, desk, work, quiz, canEdit, onOffer }: Props) {
  const t = useT()
  const about = useAbout()
  const act = useAct()
  const { chosen, fresh, choose, add } = work
  const { items } = desk.doc
  const put = (next: Item[], field?: string) => desk.edit({ ...desk.doc, items: next }, field)
  const change = (id: string) => (part: Partial<Item>, field = '') => put(items.map((item) => (item.id === id ? { ...item, ...part } : item)), field === '' ? '' : `${id}.${field}`)
  const addPicture = (id: string) => async (file: string) => {
    const added = await act.ask<{ picture: number }>('post', post(`/forms/${form}/pictures`), {}, { files: [file] })
    if (added) change(id)({ picture: added.picture })
  }
  const press = (item: Item) => (action: string) => {
    if (action === 'copy') return add(copyOf(item), item.id)
    const after = { ...desk.doc, items: items.filter(({ id }) => id !== item.id) }
    const takeBack = () => {
      desk.takeBack(desk.doc, after)
      onOffer(null)
    }
    desk.edit(after)
    onOffer({ words: t('question.gone'), take: takeBack })
  }
  const actions = canEdit ? [{ id: 'copy', icon: 'copy' as const, label: t('copy') }, { id: 'delete', icon: 'trash' as const, label: t('delete'), danger: true }] : []
  return (
    <Stack gap={4}>
      {act.message === '' ? null : <Callout tone="danger">{act.message}</Callout>}
      <List label={t('questions')} id="questions" empty={t('questions.empty')} {...(canEdit ? { onMove: ({ items: moved, before }: { items: string[]; before: string | null }) => put(placedAt(items, moved, before)) } : {})}>
        {items.map((item) => {
          const isOpen = item.id === chosen
          return (
            <ListItem
              key={item.id}
              id={item.id}
              title={named(item.title, items, t('ask.untitled')) || t(isAsked(item.kind) ? 'ask.untitled' : `kind.${item.kind}`)}
              description={about(item)}
              strong={item.kind === 'section'}
              wrap
              leading={[{ kind: 'icon', icon: SIGNS[item.kind], label: t(`kind.${item.kind}`) }]}
              trailing={item.needed ? [{ kind: 'text', text: t('question.needed'), tone: 'muted' }] : []}
              actions={actions}
              onAction={press(item)}
              {...(canEdit ? { expanded: isOpen, onPress: () => choose(isOpen ? null : item.id) } : {})}
              below={isOpen && canEdit ? <Card item={item} items={items} quiz={quiz} isNew={fresh === item.id} onChange={change(item.id)} onPicture={(file) => void addPicture(item.id)(file)} /> : undefined}
            />
          )
        })}
      </List>
      {canEdit ? <AddMenu onAdd={(kind) => add(make(kind))} /> : null}
    </Stack>
  )
}
