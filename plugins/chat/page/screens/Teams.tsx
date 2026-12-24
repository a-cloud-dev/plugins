import { Button, Empty, List, ListItem, Row, Section, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { NewChannel } from '../dialogs/NewChannel.tsx'
import { TagDialog } from '../dialogs/TagDialog.tsx'
import { post, remove, type TagView, type TeamLine, type TeammateView, type Teams as Data } from '../generated.ts'
import { newKey, useAct, type Act, type Outcome } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'
import { pathOf, titleOf } from '../shared/rooms.ts'
import { Desk } from './Talk.tsx'

function Mates({ team, mates, me, act }: { team: TeamLine; mates: TeammateView[]; me: string; act: Act }) {
  const t = useT()
  const [people, setPeople] = useState<Chosen[]>([])
  const at = `/teams/${team.id}` as const
  const add = async () => {
    const { ok, value, reason } = await act.ask<Outcome>(post(`${at}/people`), { people })
    if (ok) setPeople([])
    act.say(ok ? t(value?.note ?? 'member.asked') : reason)
  }
  const choose = async (mate: TeammateView, id: string) => {
    if (id === 'owner') return void act.run(post(`${at}/owner`), { person: mate.person, owner: !mate.owner })
    if (id === 'remove') return void act.run(post(`${at}/remove`), { person: mate.person }, t('member.removed'))
    const { value } = await act.ask<Outcome>(post('/talk'), { people: [mate.person], key: newKey() })
    if (value?.go) act.go(value.go)
  }
  const actionsOf = (mate: TeammateView) => [
    ...(mate.person === me ? [] : [{ id: 'talk', icon: 'comment' as const, label: t('member.talk') }]),
    ...(team.owner ? [{ id: 'owner', icon: 'star' as const, label: t(mate.owner ? 'team.lower' : 'team.raise'), pressed: mate.owner }] : []),
    ...(team.owner && mate.person !== me ? [{ id: 'remove', icon: 'close' as const, label: t('team.remove'), danger: true }] : []),
  ]
  return (
    <Section title={`${t('panel.members')} (${mates.length})`}>
      {team.owner ? (
        <Stack gap={2}>
          <PeoplePicker label={t('member.add')} chosen={people} onChange={setPeople} without={mates.map((mate) => mate.person)} act={act} />
          {people.length > 0 ? <Button variant="filled" onPress={() => void add()}>{t('team.add')}</Button> : null}
        </Stack>
      ) : null}
      <List label={t('panel.members')}>
        {mates.map((mate) => (
          <ListItem key={mate.person} title={mate.person === me ? `${mate.name} (${t('you')})` : mate.name} leading={[{ kind: 'avatar', name: mate.name }]} trailing={mate.owner ? [{ kind: 'tag', label: t('team.owner') }] : undefined} actions={actionsOf(mate)} onAction={(id) => void choose(mate, id)} />
        ))}
      </List>
    </Section>
  )
}

function Channels({ data, team, act }: { data: Data; team: TeamLine; act: Act }) {
  const t = useT()
  const [creating, setCreating] = useState(false)
  const own = data.frame.rooms.filter((room) => room.team === team.id)
  return (
    <Section title={t('nav.channels')} actions={team.shut ? undefined : [{ id: 'new', label: t('channel.new') }]} onAction={() => setCreating(true)}>
      <List label={t('nav.channels')}>
        {own.map((room) => <ListItem key={room.id} title={titleOf(room, t('room.nameless'))} description={room.topic || undefined} leading={[{ kind: 'icon', icon: room.listed ? 'comment' : 'lock', label: t(room.listed ? 'channel.standard' : 'channel.private') }]} trailing={room.listed ? undefined : [{ kind: 'tag', label: t('channel.private') }]} to={pathOf(room.id)} />)}
        {data.listed.map((channel) => <ListItem key={channel.room} title={channel.name} description={channel.topic || undefined} leading={[{ kind: 'icon', icon: 'comment', label: t('channel.standard') }]} actions={[{ id: 'join', icon: 'plus', label: t('channels.join') }]} onAction={() => void act.run(post(`/c/${channel.room}/join`)).then((ok) => (ok ? act.go(pathOf(channel.room)) : undefined))} />)}
      </List>
      {creating ? <NewChannel teams={data.frame.teams} team={team.id} act={act} onClose={() => setCreating(false)} /> : null}
    </Section>
  )
}

function Tags({ team, tags, mates, act }: { team: TeamLine; tags: TagView[]; mates: TeammateView[]; act: Act }) {
  const t = useT()
  const [asked, ask] = useState<TagView | 'new' | null>(null)
  if (tags.length === 0 && !team.owner) return null
  const namesOf = (tag: TagView) => mates.filter((mate) => tag.people.includes(mate.person)).map((mate) => mate.name).join(', ')
  const choose = (tag: TagView, id: string) => (id === 'edit' ? ask(tag) : void act.drop(remove(`/teams/${team.id}/tags/${tag.id}`)))
  const actions = [{ id: 'edit', icon: 'edit' as const, label: t('tag.edit') }, { id: 'drop', icon: 'trash' as const, label: t('tag.remove'), danger: true }]
  return (
    <Section title={t('tag.many')} actions={team.owner ? [{ id: 'new', label: t('tag.new') }] : undefined} onAction={() => ask('new')}>
      {tags.length === 0 ? <Text tone="muted">{t('tag.about')}</Text> : null}
      <List label={t('tag.many')}>
        {tags.map((tag) => <ListItem key={tag.id} title={`@${tag.name}`} description={namesOf(tag)} leading={[{ kind: 'icon', icon: 'people', label: t('tag.many') }]} actions={team.owner ? actions : undefined} onAction={(id) => choose(tag, id)} />)}
      </List>
      {asked === null ? null : <TagDialog team={team.id} tag={asked === 'new' ? null : asked} mates={mates} act={act} onClose={() => ask(null)} />}
    </Section>
  )
}

function Settings({ team, act }: { team: TeamLine; act: Act }) {
  const t = useT()
  const [asked, ask] = useState<'leave' | 'dissolve' | null>(null)
  const at = `/teams/${team.id}` as const
  const change = (input: { name?: string; about?: string }) => void act.run(post(at), { name: team.name, about: team.about, ...input }, t('saved'))
  const putAway = (shut: boolean) => void act.run(post(`${at}/archive`), { shut }, t(shut ? 'team.isShut' : 'team.isBack'))
  const go = async () => {
    const isDone = asked === 'leave' ? await act.run(post(`${at}/leave`)) : await act.drop(remove(at))
    if (isDone) act.go('/teams')
  }
  return (
    <Section title={t('panel.about')}>
      <Stack gap={3}>
        {team.owner ? <TextField label={t('team.name')} value={team.name} maxLength={60} onCommit={(name) => change({ name })} /> : null}
        {team.owner ? <TextField label={t('team.words')} value={team.about} maxLength={250} onCommit={(about) => change({ about })} /> : null}
        <Row gap={2} wrap>
          {asked === null ? <Button onPress={() => ask('leave')}>{t('team.leave')}</Button> : null}
          {asked === null && team.owner ? <Button onPress={() => putAway(!team.shut)}>{t(team.shut ? 'team.bringBack' : 'team.putAway')}</Button> : null}
          {asked === null && team.owner ? <Button onPress={() => ask('dissolve')}>{t('team.dissolve')}</Button> : null}
          {asked === null ? null : <Button variant="danger" onPress={() => void go()}>{t(`team.sure.${asked}`)}</Button>}
          {asked === null ? null : <Button onPress={() => ask(null)}>{t('cancel')}</Button>}
        </Row>
        {asked === 'dissolve' ? <Text tone="muted" size="small">{t('team.dissolveAbout')}</Text> : null}
      </Stack>
    </Section>
  )
}

export function Teams(data: Data) {
  const t = useT()
  const act = useAct()
  const { frame, mates } = data
  if (data.team === null) return frame.teams.length > 0 || frame.rooms.some((room) => room.kind === 'channel') ? <Desk frame={frame} area="teams" data={null} /> : <NoTeams data={data} />
  const team = frame.teams.find((one) => one.id === data.team)
  if (!team) return <NoTeams data={data} />
  return (
    <Frame title={team.name} frame={frame} at="teams" act={act} team={team.id} actions={<Button onPress={() => act.go('/teams')}>{t('team.back')}</Button>}>
      {team.shut ? <Text>{t('team.shutAbout')}</Text> : null}
      {team.about === '' || team.owner ? null : <Text tone="muted">{team.about}</Text>}
      <Channels data={data} team={team} act={act} />
      <Mates team={team} mates={mates} me={frame.me} act={act} />
      <Tags team={team} tags={data.tags} mates={mates} act={act} />
      <Settings team={team} act={act} />
    </Frame>
  )
}

function NoTeams({ data }: { data: Data }) {
  const t = useT()
  const act = useAct()
  const [count, press] = useState(0)
  return (
    <Frame title={t('nav.teams')} frame={data.frame} at="teams" act={act} pressed={count > 0 ? { does: 'team', count } : null}>
      <Empty icon="people" title={t('teams.empty')} body={t('teams.about')}>
        <Button variant="filled" onPress={() => press(count + 1)}>{t('team.new')}</Button>
        <Button onPress={() => act.go('/channels')}>{t('nav.browse')}</Button>
      </Empty>
    </Frame>
  )
}
