import { Button, Callout, NavAction, NavItem, NavSection, Page, Row, Text, Toast, useEffect, useRemember, useState, useT, type IconName } from '@a-cloud/ui'
import { FolderDialog } from '../parts/FolderDialog.tsx'
import { LabelDialog } from '../parts/LabelDialog.tsx'
import { post, remove } from '../generated.ts'
import { TOAST_SECONDS, type Teller } from './act.ts'
import { addressTitle, boxTitle, count, fill, headline, many } from './format.ts'
import { boxOf, boxPath, isFar, placePath, setupPath } from './paths.ts'
import type { Search } from '../state/useSearch.ts'
import { isInbox } from '../state/deeds.ts'
import { placeName, SPOTS } from './places.ts'
import type { Frame as FrameData, LabelRow } from './types.ts'
import { Troubles } from './Troubles.tsx'
import { useGoing, useLost } from './visit.ts'

export type Children = Parameters<typeof Page>[0]['children']
type Props = { title: string; isOwn?: boolean; frame: FrameData; place: string; here: string; teller: Teller; onCompose?: () => void; search?: Search; children?: Children }

const SIGNS: Record<string, string> = { gray: '#6b7280', blue: '#427bfa', teal: '#0f9f93', green: '#2f9e44', amber: '#c98a04', orange: '#e8710a', red: '#d9363e', pink: '#d6408f', violet: '#7c5cdb', indigo: '#4f5bd5' }

function Spots({ frame, place }: Pick<Props, 'frame' | 'place'>) {
  const t = useT()
  const [all, setAll] = useRemember(false, 'nav.all')
  const main = SPOTS.slice(0, 6)
  const late = SPOTS.slice(6)
  const item = (spot: (typeof SPOTS)[number]) => {
    const amount = spot.count?.(frame) ?? 0
    return <NavItem key={spot.place} label={t(`place.${spot.place}`)} count={amount || undefined} strong={spot.place === 'inbox' && amount > 0} icon={spot.icon} to={placePath(spot.place)} active={place === spot.place || (spot.place === 'inbox' && isInbox(place))} />
  }
  return (
    <NavSection title={t('nav.mail')} action={all ? t('nav.less') : t('nav.more')} onAction={() => setAll(!all)}>
      {main.map(item)}
      {late.filter((spot) => all || spot.place === place).map(item)}
    </NavSection>
  )
}

const depth = (label: LabelRow, all: LabelRow[]): string => {
  const parents = all.filter((one) => label.name.startsWith(`${one.name}/`))
  const nearest = Math.max(0, ...parents.map((one) => one.name.length + 1))
  return `${'\u2003'.repeat(parents.length)}${label.name.slice(nearest)}`
}

function Labels({ frame, place, onNew }: Pick<Props, 'frame' | 'place'> & { onNew: () => void }) {
  const t = useT()
  const shown = frame.labels.filter((label) => !label.hidden || place === `label:${label.keyword}`)
  return (
    <NavSection title={t('nav.labels')} action={t('label.new')} onAction={onNew}>
      {shown.map((label) => (
        <NavItem key={label.keyword} label={depth(label, shown)} colour={SIGNS[label.colour] ?? '#6b7280'} to={placePath(`label:${label.keyword}`)} active={place === `label:${label.keyword}`} />
      ))}
    </NavSection>
  )
}

function Mailboxes({ frame }: Pick<Props, 'frame'>) {
  const t = useT()
  if (frame.mailboxes.length === 0) return null
  return (
    <NavSection title={t('nav.mailboxes')}>
      {frame.mailboxes.map(({ id, address, name, unread }) => (
        <NavItem key={id ?? ''} label={id === null ? t('box.own') : boxTitle({ name, address })} count={unread || undefined} strong={unread > 0} icon={id === null ? 'user' : 'inbox'} to={boxPath(id)} active={(id ?? '') === boxOf(frame.person)} />
      ))}
    </NavSection>
  )
}

function Folders({ frame, place, onNew }: Pick<Props, 'frame' | 'place'> & { onNew: () => void }) {
  const t = useT()
  const icon: IconName = 'folder'
  return (
    <NavSection title={t('nav.folders')} {...(!isFar(frame.person) && { action: t('folder.new'), onAction: onNew })}>
      {frame.folders
        .filter((folder) => folder.kind === 'folder')
        .map((folder) => (
          <NavItem key={folder.id} label={folder.name} count={folder.unread || undefined} icon={icon} to={placePath(`folder:${folder.id}`)} active={place === `folder:${folder.id}`} />
        ))}
    </NavSection>
  )
}

function Notices({ frame, here, teller }: Pick<Props, 'frame' | 'here' | 'teller'>) {
  const t = useT()
  const visit = useGoing()
  const far = frame.mailboxes.find(({ id }) => id !== null && isFar(frame.person) && id === boxOf(frame.person))
  return (
    <>
      {far?.trouble === 'refused' ? (
        <Callout tone="warning" title={fill(t('box.refused'), { address: addressTitle(far.address) })}>
          <Row gap={2}>
            <Button onPress={() => void visit('get', setupPath('accounts'))}>{t('box.enter')}</Button>
          </Row>
        </Callout>
      ) : null}
      {far && !far.copied && far.trouble === '' ? <Text tone="muted" size="small">{t('box.coming')}</Text> : null}
      {far && frame.stuck > 0 ? (
        <Callout tone="warning" title={fill(many(t, 'stuck', frame.stuck), { address: addressTitle(far.address) })}>
          <Text>{t('stuck.why')}</Text>
          <Row gap={2} wrap>
            <Button onPress={() => void teller.run('post', post('/stuck'), {}, here)}>{t('stuck.again')}</Button>
            <Button onPress={() => void teller.run('delete', remove('/stuck'), {}, here)}>{t('stuck.back')}</Button>
          </Row>
        </Callout>
      ) : null}
      {frame.away ? (
        <Callout tone="info" title={t('away.on')}>
          <Row gap={2}>
            <Button onPress={() => void visit('get', setupPath('writing'))}>{t('away.change')}</Button>
          </Row>
        </Callout>
      ) : null}
      <Troubles troubles={frame.troubles} here={here} teller={teller} />
    </>
  )
}

const BRIEF = 4

export function UndoLine({ teller }: { teller: Teller }) {
  const t = useT()
  const { undo } = teller
  const [over, setOver] = useState(0)
  const isLong = undo !== null && undo.seconds > TOAST_SECONDS + BRIEF
  useEffect(() => {
    if (!undo || !isLong) return
    const timer = setTimeout(() => setOver(undo.at), Math.max(0, undo.since + TOAST_SECONDS * 1000 - Date.now()))
    return () => clearTimeout(timer)
  }, [undo?.at])
  if (!undo || !isLong || over !== undo.at) return null
  return (
    <Row gap={1}>
      <Text size="small">{undo.words}</Text>
      <Button variant="text" onPress={() => void teller.takeBack(undo)}>{t('undo')}</Button>
    </Row>
  )
}

export function Frame({ title, isOwn, frame, place, here, teller, onCompose, search, children }: Props) {
  const t = useT()
  const [asked, setAsked] = useState<'label' | 'folder' | ''>('')
  const [lost] = useLost()
  const said = teller.message || lost
  const unread = frame.folders.find((folder) => folder.kind === 'inbox')?.unread ?? 0
  return (
    <Page title={title} heading={isOwn ? 'content' : undefined} tabTitle={place === 'inbox' && unread > 0 ? `${title} (${count(t, unread)})` : title} settings={setupPath('general')} {...search}>
      {onCompose ? <NavAction label={t('compose')} icon="edit" onPress={onCompose} /> : null}
      <Mailboxes frame={frame} />
      <Spots frame={frame} place={place} />
      <Labels frame={frame} place={place} onNew={() => setAsked('label')} />
      <Folders frame={frame} place={place} onNew={() => setAsked('folder')} />
      <Notices frame={frame} here={here} teller={teller} />
      {children}
      {asked === 'label' ? <LabelDialog labels={frame.labels} here={here} teller={teller} onClose={() => setAsked('')} /> : null}
      {asked === 'folder' ? <FolderDialog here={here} teller={teller} onClose={() => setAsked('')} /> : null}
      {said === '' ? null : <Toast message={said} />}
    </Page>
  )
}
