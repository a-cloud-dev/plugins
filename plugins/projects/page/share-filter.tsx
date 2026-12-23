import { Callout, Dialog, List, ListItem, SearchField, Stack, Text, useCall, useEffect, useState } from '@a-cloud/ui'
import { useRefusal } from './act.ts'
import { get, post, remove } from './generated.ts'
import { useText } from './model.ts'
import type { Candidates, FilterView, Person, Share } from './types.ts'

const NOBODY: Candidates = { people: [], groups: [] }

export function ShareFilter({ filter, onClose }: { filter: FilterView; onClose: () => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const [shares, setShares] = useState<Share[]>([])
  const [words, setWords] = useState('')
  const [found, setFound] = useState(NOBODY)
  const [error, setError] = useState('')
  const path = `/filters/${filter.id}/shares` as const
  useEffect(() => {
    void call('get', get(path)).then(({ data }) => setShares((data as Share[] | undefined) ?? []))
  }, [filter.id])
  const search = async (text: string) => {
    setWords(text)
    if (text.trim() === '') return setFound(NOBODY)
    const { data } = await call('get', get(`/filters/${filter.id}/candidates?q=${encodeURIComponent(text)}` as `/filters/${number}/candidates`))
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
  const isNew = (person: Person) => shares.every((share) => share.userId !== person.id && share.groupId !== person.id)
  return (
    <Dialog title={t('prj.filter.shareTitle', { name: filter.name })} open onClose={onClose}>
      <Stack gap={3}>
        <SearchField label={t('prj.filter.shareWith')} placeholder={t('prj.filter.shareWith')} autoFocus value={words} onChange={(text) => void search(text)} />
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        <List label={t('prj.query.suggestions')}>
          {found.people.filter(isNew).map((person) => <ListItem key={person.id} title={person.name} leading={[{ kind: 'avatar', name: person.name }]} onPress={() => void add({ userId: person.id })} />)}
          {found.groups.filter(isNew).map((group) => <ListItem key={group.id} title={group.name} leading={[{ kind: 'icon', icon: 'people', label: t('prj.member.group') }]} onPress={() => void add({ groupId: group.id })} />)}
        </List>
        <Text tone="muted">{t('prj.filter.sharedWith')}</Text>
        <List label={t('prj.filter.sharedWith')} empty={t('prj.filter.notShared')}>
          {shares.map((share) => (
            <ListItem key={share.id} title={share.name} leading={[share.groupId === null ? { kind: 'avatar', name: share.name } : { kind: 'icon', icon: 'people', label: t('prj.member.group') }]} actions={[{ id: 'drop', icon: 'close', label: `${t('prj.filter.unshare')}: ${share.name}` }]} onAction={() => void drop(share)} />
          ))}
        </List>
      </Stack>
    </Dialog>
  )
}
