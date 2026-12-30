import { Avatar, Button, Empty, List, ListItem, Properties, Property, Row, Section, Text, useFormat, useT, useVisit } from '@a-cloud/ui'
import { Colleagues } from '../parts/Colleagues.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { timeIn } from '../shared/clock.ts'
import { short } from '../shared/format.ts'
import { listPath, withQuery } from '../shared/paths.ts'
import type { Colleague, ColleagueCard, FrameData } from '../shared/types.ts'

type DirectoryData = { frame: FrameData; q: string; people: Colleague[] }
type CardData = { frame: FrameData; card: ColleagueCard | null }

const MOST_LISTED = 50

export function Directory({ frame, q, people }: DirectoryData) {
  const t = useT()
  const { fill } = useFormat()
  const act = useAct()
  const heading = q === '' ? t('nav.directory') : fill('search.in', { place: t('nav.directory'), q: short(q, 200) })
  return (
    <Frame title={t('nav.directory')} heading={heading} frame={frame} at="directory" act={act} here={withQuery('/directory', { q })} directory={q} readable>
      {people.length === 0 ? (
        <Empty icon="people" title={q === '' ? t('directory.none') : fill('empty.search', { q: short(q, 200) })} />
      ) : (
        <>
          <Text tone="muted">{t(people.length < MOST_LISTED ? 'directory.hint' : 'directory.more')}</Text>
          <Colleagues people={people} />
        </>
      )}
    </Frame>
  )
}

function Actions({ card }: { card: ColleagueCard }) {
  const t = useT()
  const [first] = card.saved
  if (card.is_me) return null
  return (
    <Row gap={2} wrap>
      <Button variant="filled" to={first ? `/c/${first.id}` : withQuery('/new', { name: card.colleague.name.slice(0, 200) })}>
        {t(first ? 'directory.open' : 'directory.add')}
      </Button>
    </Row>
  )
}

function Found({ card }: { card: ColleagueCard }) {
  const t = useT()
  const { fill } = useFormat()
  const { colleague, saved, books, time_zone } = card
  const time = timeIn(time_zone, t('locale'))
  return (
    <>
      <Row gap={3}>
        <Avatar name={short(colleague.name, 100)} size="large" />
        <Text tone="muted">{t('directory.colleague')}</Text>
      </Row>
      <Actions card={card} />
      <Section title={t('section.more')}>
        <Properties>
          {colleague.account === '' ? null : (
            <Property label={t('directory.account')} copy={colleague.account}>
              {colleague.account}
            </Property>
          )}
          {time === '' ? null : <Property label={t('directory.time')}>{`${time} · ${time_zone.replaceAll('_', ' ')}`}</Property>}
        </Properties>
      </Section>
      {books.length === 0 ? null : (
        <Section title={t('directory.books')}>
          <List label={t('directory.books')}>
            {books.map(({ id, name, is_theirs }) => (
              <ListItem key={id} title={short(name, 200)} description={fill(is_theirs ? 'directory.theirs' : 'directory.yours', { name: short(colleague.name, 100) })} to={listPath({ book: id })} />
            ))}
          </List>
        </Section>
      )}
      {saved.length < 2 ? null : (
        <Section title={t('directory.saved')}>
          <List label={t('directory.saved')}>
            {saved.map(({ id, name }) => (
              <ListItem key={id} title={short(name, 200)} leading={[{ kind: 'avatar', name: short(name, 100) }]} to={`/c/${id}`} />
            ))}
          </List>
        </Section>
      )}
    </>
  )
}

export function DirectoryCard({ frame, card }: CardData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const title = card ? short(card.colleague.name) : t('directory.gone')
  return (
    <Frame title={title} above={{ label: t('nav.directory'), to: '/directory' }} frame={frame} at="directory" act={act} here={`/directory/${card?.colleague.id ?? ''}`} readable>
      {card ? (
        <Found card={card} />
      ) : (
        <Empty icon="people" title={title} body={t('directory.gone.body')}>
          <Button onPress={() => void visit('get', '/directory')}>{t('nav.directory')}</Button>
        </Empty>
      )}
    </Frame>
  )
}
