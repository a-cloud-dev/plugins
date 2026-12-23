import { Row, SearchField, Select, Spacer, ToggleChip, useEffect, useRemember } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { backlogAddress } from './address.ts'
import { quickly } from './board-model.ts'
import { useText } from './model.ts'
import type { BacklogData, Config, ProjectView } from './types.ts'

const NO_EPIC = 'none'
const TYPING_PAUSE = 300

type FilterProps = { epics: BacklogData['epics']; layout: string; onLayout: (layout: string) => void; text: string; onText: (text: string) => void; mine: boolean; onMine: (mine: boolean) => void; epic: string; onEpic: (epic: string) => void; version: number; onVersion: (version: number) => void; versions: Config['versions'] }

export function Filters({ epics, layout, onLayout, text, onText, mine, onMine, epic, onEpic, version, onVersion, versions }: FilterProps) {
  const t = useText()
  return (
    <Row gap={2} wrap>
      <SearchField label={t('prj.filter.text')} placeholder={t('prj.filter.text')} value={text} onChange={onText} />
      <ToggleChip label={t('prj.filter.mine')} pressed={mine} onChange={onMine} />
      <Spacer />
      <Select compact label={t('prj.field.epic')} value={epic} options={[{ value: '', label: t('prj.backlog.allEpics') }, { value: NO_EPIC, label: t('prj.group.noEpic') }, ...epics.slice(0, 490).map((entry) => ({ value: String(entry.id), label: entry.summary }))]} onChange={onEpic} />
      {versions.length > 0 ? <Select compact label={t('prj.field.versions')} value={String(version)} options={[{ value: '0', label: t('prj.backlog.allVersions') }, ...versions.map((entry) => ({ value: String(entry.id), label: entry.name }))]} onChange={(id) => onVersion(Number(id))} /> : null}
      <Select compact label={t('prj.roadmap.layout')} value={layout} options={['list', 'plan'].map((id) => ({ value: id, label: t(`prj.backlog.${id}`) }))} onChange={onLayout} />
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
  const kept = quickly(loaded, { text, mine, recent: false }, me)
  const issues = epic === '' ? kept : kept.filter((issue) => (epic === NO_EPIC ? issue.parentId === null : String(issue.parentId) === epic))
  return { issues, filters: { text, onText, mine, onMine, epic, onEpic, version, onVersion } }
}
