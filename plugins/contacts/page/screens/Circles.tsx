import { Button, Empty, List, ListItem, Section, Table, useState, useT } from '@a-cloud/ui'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct, type Act } from '../shared/act.ts'
import { count, fill, when, type Texts } from '../shared/format.ts'
import { face, mailPath } from '../shared/people.ts'
import { canWrite, type Circle, type FrameData, type Mailed } from '../shared/types.ts'

export type CircleData = { frame: FrameData; circle: Circle }

const mails = (t: Texts, amount: number): string => (amount === 1 ? t('mails.one') : fill(t('mails'), { n: count(t, amount) }))

const nameOf = (one: Mailed): string => one.name.slice(0, 200) || one.address.slice(0, 200)

function Nobody({ circle, body }: { circle: Circle; body: string }) {
  const t = useT()
  return circle.known ? <Empty icon="people" title={t('circle.none')} body={body} /> : <Empty icon="people" title={t('circle.closed')} body={t('circle.closed.body')} />
}

export function Often({ frame, circle }: CircleData) {
  const t = useT()
  const act = useAct()
  return (
    <Frame title={t('nav.often')} frame={frame} at="often" act={act} here="/often" readable>
      {circle.people.length === 0 ? (
        <Nobody circle={circle} body={t('often.none.body')} />
      ) : (
        <List label={t('nav.often')}>
          {circle.people.map((one) => (
            <ListItem
              key={one.address}
              title={nameOf(one)}
              description={one.address.slice(0, 200)}
              meta={`${mails(t, one.count)} · ${when(t, one.last)}`}
              leading={[face(one.contact, one.photo, nameOf(one))]}
              to={`/c/${one.contact}`}
              copy={one.address.slice(0, 200)}
            />
          ))}
        </List>
      )}
    </Frame>
  )
}

function Suggested({ people, act }: { people: Mailed[]; act: Act }) {
  const t = useT()
  const answer = ({ suits, address }: Mailed, action: string) => {
    if (suits) void act.run('post', action === 'add' ? '/details' : '/details/dismiss', { id: suits.id, address })
  }
  return (
    <Section title={t('details')} hint={t('details.hint')}>
      <List label={t('details')}>
        {people.map((one) => (
          <ListItem
            key={one.address}
            title={(one.suits?.name || nameOf(one)).slice(0, 200)}
            description={one.address.slice(0, 200)}
            leading={[{ kind: 'avatar', name: nameOf(one).slice(0, 100) }]}
            to={`/c/${one.suits?.id}`}
            actions={[
              { id: 'add', icon: 'plus', label: t('details.add') },
              { id: 'not', icon: 'close', label: t('merge.not') },
            ]}
            onAction={(action) => answer(one, action)}
          />
        ))}
      </List>
    </Section>
  )
}

export function Others({ frame, circle }: CircleData) {
  const t = useT()
  const act = useAct()
  const [chosen, choose] = useState<string[]>([])
  const mayWrite = frame.books.some(canWrite)
  const save = async (addresses: string[]) => {
    const lines = circle.people.filter((one) => addresses.includes(one.address)).map((one) => `${one.name.replace(/[<>,;\t\n]/g, ' ')} <${one.address}>`)
    if (await act.run('post', '/many', { text: lines.join('\n') })) choose([])
  }
  const suited = circle.people.filter((one) => one.suits !== null)
  const rows = circle.people.filter((one) => one.suits === null).map((one) => ({
    id: one.address,
    cells: [[{ kind: 'avatar' as const, name: nameOf(one).slice(0, 100) }, { kind: 'text' as const, text: nameOf(one) }], [{ kind: 'text' as const, text: one.address.slice(0, 200), to: mailPath(one.address.slice(0, 200)) }], `${mails(t, one.count)} · ${when(t, one.last)}`],
    actions: mayWrite ? [{ id: 'save', icon: 'plus' as const, label: t('others.save') }] : undefined,
  }))
  const columns = [
    { key: 'name', title: t('column.name') },
    { key: 'email', title: t('column.email'), grow: true, hideOnNarrow: true },
    { key: 'last', title: t('others.last'), grow: true, hideOnNarrow: true },
  ]
  return (
    <Frame title={t('nav.others')} frame={frame} at="others" act={act} here="/others">
      {suited.length > 0 ? <Suggested people={suited} act={act} /> : null}
      {circle.people.length === 0 ? <Nobody circle={circle} body={t('others.none.body')} /> : null}
      {rows.length === 0 ? null : (
        <>
          <Bar hint={t('others.hint')}>
            {chosen.length > 0 ? (
              <Button variant="filled" disabled={act.busy} onPress={() => void save(chosen)}>
                {fill(t('others.save.n'), { n: count(t, chosen.length) })}
              </Button>
            ) : null}
          </Bar>
          <Table label={t('nav.others')} columns={columns} rows={rows} selectable={mayWrite} selected={chosen} onSelect={choose} onAction={({ row }) => void save([row])} />
        </>
      )}
    </Frame>
  )
}
