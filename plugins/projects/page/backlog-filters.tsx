import { Popover, Row, SearchField, Select, Spacer, ToggleChip, useEffect, useRemember } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { backlogAddress } from './address.ts'
import { choiceOf, quickly } from './board-choice.ts'
import { useText } from './model.ts'
import { isPhone } from './screen.ts'
import type { BacklogData, Config, ProjectView } from './types.ts'

export const NO_EPIC = 'none'
const TYPING_PAUSE = 300

type FilterProps = { epics: BacklogData['epics']; epicsShown: boolean; onEpics: (shown: boolean) => void; text: string; onText: (text: string) => void; mine: boolean; onMine: (mine: boolean) => void; epic: string; onEpic: (epic: string) => void; version: number; onVersion: (version: number) => void; versions: Config['versions'] }

export function Filters({ epics, epicsShown, onEpics, text, onText, mine, onMine, epic, onEpic, version, onVersion, versions }: FilterProps) {
  const t = useText()
  const phone = isPhone()
  const search = <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={onText} />
  const chosen = epic === '' || epicsShown ? null : <ToggleChip label={(epic === NO_EPIC ? t('prj.group.noEpic') : (epics.find((entry) => String(entry.id) === epic)?.summary ?? t('prj.backlog.epics'))).slice(0, 60)} pressed onChange={() => onEpic('')} />
  const chips = (
    <>
      <ToggleChip label={t('prj.filter.mine')} pressed={mine} onChange={onMine} />
      {epics.length > 0 ? <ToggleChip label={t('prj.backlog.epics')} pressed={epicsShown} onChange={onEpics} /> : null}
      {chosen}
    </>
  )
  const release = versions.length > 0 ? <Select compact={!phone} label={t('prj.field.versions')} value={String(version)} options={[{ value: '0', label: t('prj.backlog.allVersions') }, ...versions.map((entry) => ({ value: String(entry.id), label: entry.name }))]} onChange={(id) => onVersion(Number(id))} /> : null
  const count = [mine, epic !== '', version !== 0].filter(Boolean).length
  if (phone) {
    return (
      <Row gap={2}>
        {search}
        <Popover label={count === 0 ? t('prj.board.narrow') : t('prj.board.narrowed', { n: count })}>
          <Row gap={2} wrap>{chips}</Row>
          {release}
        </Popover>
      </Row>
    )
  }
  return (
    <Row gap={2} wrap>
      {search}
      {chips}
      <Spacer />
      {release}
    </Row>
  )
}

export function useFiltered(backlog: BacklogData, project: ProjectView, me: string) {
  const visit = useTurn()
  const [text, onText] = useRemember('', `text:${project.key}`)
  const [mine, onMine] = useRemember(false, `mine:${project.key}`)
  const [epic, onEpic] = useRemember('', `epic:${project.key}`)
  const [version, onVersion] = useRemember(0, `version:${project.key}`)
  const { asked, issues: loaded, total } = backlog
  const isPart = total > loaded.filter((issue) => issue.sprintId === null).length || asked.text !== '' || asked.mine || asked.epic !== '' || asked.version !== 0 || version !== 0
  const isAsked = asked.text === text.trim() && asked.mine === mine && asked.epic === epic && asked.version === version
  useEffect(() => {
    if (!isPart || isAsked) return
    const timer = setTimeout(() => void visit('get', backlogAddress(project.key, { text, mine, epic, version, shown: 0 })), TYPING_PAUSE)
    return () => clearTimeout(timer)
  }, [text, mine, epic, version, isPart, isAsked])
  const kept = quickly(loaded, [], text, { ...choiceOf(''), people: mine ? [me] : [] })
  const issues = epic === '' ? kept : kept.filter((issue) => (epic === NO_EPIC ? issue.parentId === null : String(issue.parentId) === epic))
  return { issues, filters: { text, onText, mine, onMine, epic, onEpic, version, onVersion } }
}
