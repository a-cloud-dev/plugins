import { Callout, Dialog, List, SearchField, Stack, Text, useEffect, useState } from '@a-cloud/ui'
import { useOneCall, useRefusal } from './act.ts'
import { ListItem } from './fitting.tsx'
import { get, post, remove } from './generated.ts'
import { useText } from './model.ts'
import type { Candidates, Person, Share } from './types.ts'

const NOBODY: Candidates = { people: [], groups: [] }

type ShareWithProps = { kind: 'filter' | 'dashboard' | 'plan'; id: number; title: string; hint?: string; onClose: () => void }

export function ShareWith({ kind, id, title, hint, onClose }: ShareWithProps) {
  const t = useText()
  const call = useOneCall()
  const refusal = useRefusal()
  const [shares, setShares] = useState<Share[]>([])
  const [words, setWords] = useState('')
  const [found, setFound] = useState(NOBODY)
  const [error, setError] = useState('')
  const path = `/shares/${kind}/${id}` as const
  useEffect(() => {
    void call('get', get(path)).then(({ data }) => setShares((data as Share[] | undefined) ?? []))
  }, [kind, id])
  const search = async (text: string) => {
    setWords(text)
    if (text.trim() === '') return setFound(NOBODY)
    const { data } = await call('get', get(`${path}/candidates?q=${encodeURIComponent(text)}` as `/shares/${string}/${string}/candidates`))
    setFound((data as Candidates | undefined) ?? NOBODY)
  }
  const add = async (grantee: { userId: string } | { groupId: string }) => {
    const { data, errors } = await call('post', post(path), grantee)
    setError(refusal(errors) ?? '')
    if (data === undefined) return
    setShares(data as Share[])
    setWords('')
    setFound(NOBODY)
  }
  const drop = async (share: Share) => {
    const { data } = await call('delete', remove(`${path}/${share.id}`))
    setShares((data as Share[] | undefined) ?? [])
  }
  const nameOf = (share: Share) => (share.everyone ? t('prj.member.everyone') : share.name || t('prj.deletedUser'))
  const isNew = (person: Person) => shares.every((share) => share.userId !== person.id && share.groupId !== person.id)
  return (
    <Dialog title={title} open onClose={onClose}>
      <Stack gap={3}>
        {hint === undefined ? null : <Text tone="muted">{hint}</Text>}
        <SearchField label={t('prj.filter.shareWith')} placeholder={t('prj.filter.shareWith')} value={words} onChange={(text) => void search(text)} />
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <List label={t('prj.query.suggestions')}>
          {found.people.filter(isNew).map((person) => <ListItem key={person.id} title={person.name} leading={[{ kind: 'avatar', name: person.name }]} onPress={() => void add({ userId: person.id })} />)}
          {found.groups.filter(isNew).map((group) => <ListItem key={group.id} title={group.name} leading={[{ kind: 'icon', icon: 'people', label: t('prj.member.group') }]} onPress={() => void add({ groupId: group.id })} />)}
        </List>
        <Text tone="muted">{t('prj.filter.sharedWith')}</Text>
        <List label={t('prj.filter.sharedWith')} empty={t('prj.filter.notShared')}>
          {shares.map((share) => (
            <ListItem key={share.id} title={nameOf(share)} leading={[share.userId !== null ? { kind: 'avatar', name: nameOf(share) } : { kind: 'icon', icon: 'people', label: t('prj.member.group') }]} actions={[{ id: 'drop', icon: 'close', label: `${t('prj.filter.unshare')}: ${nameOf(share)}` }]} onAction={() => void drop(share)} />
          ))}
        </List>
      </Stack>
    </Dialog>
  )
}
