import { Button, Dialog, List, Row, Text } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { localDay, useText } from './model.ts'
import type { Shift } from './plan-lines.ts'
import { MOST_SHIFTS, proposed, USUAL_PACE } from './schedule.ts'
import type { PlanData, ProjectView } from './types.ts'

type SuggestProps = { plan: PlanData; projects: ProjectView[]; onSuggest: (shifts: Shift[], note: string) => void; onClose: () => void }

export function SuggestDates({ plan, projects, onSuggest, onClose }: SuggestProps) {
  const t = useText()
  const suggest = (everything: boolean) => {
    const { shifts, more } = proposed({ roadmap: plan.roadmap, paces: plan.paces, sprints: plan.sprints, teams: plan.teams, today: localDay(), everything })
    onSuggest(shifts, shifts.length === 0 ? t('prj.suggest.nothing') : more > 0 ? t('prj.suggest.more', { shown: MOST_SHIFTS, more }) : '')
    onClose()
  }
  const paceOf = (project: number) => {
    const points = plan.paces.find((pace) => pace.projectId === project)?.pointsADay ?? null
    return points === null ? t('prj.suggest.noPace', { points: USUAL_PACE }) : t('prj.suggest.pace', { points: Math.round(points * 10) / 10 })
  }
  return (
    <Dialog title={t('prj.suggest.title')} description={t('prj.suggest.hint')} open onClose={onClose}>
      <List label={t('prj.suggest.paces')}>
        {projects.map((project) => <ListItem key={project.id} title={project.name} description={paceOf(project.id)} />)}
        {plan.teams.filter((team) => team.pace !== null && plan.roadmap.epics.concat(plan.roadmap.children).some((bar) => bar.teamId === team.id)).map((team) => <ListItem key={`t${team.id}`} title={team.name} leading={[{ kind: 'icon', icon: 'people', label: t('prj.field.team') }]} description={t('prj.team.aWeek', { points: team.pace ?? 0 })} />)}
      </List>
      <Text tone="muted">{t('prj.suggest.gapsHint')}</Text>
      <Row gap={2} align="end" wrap>
        <Button variant="outlined" onPress={() => suggest(true)}>{t('prj.suggest.everything')}</Button>
        <Button variant="filled" onPress={() => suggest(false)}>{t('prj.suggest.gaps')}</Button>
      </Row>
    </Dialog>
  )
}
