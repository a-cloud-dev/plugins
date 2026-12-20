import { useState } from 'react'
import { router } from '@inertiajs/react'
import type { ProjectReportView } from '@/types/api'
import { Empty } from '@/ui/Empty'
import { Select } from '@/ui/kit'
import { Tabs, TabsList, TabsTrigger } from '@/ui/PanelTabs'
import { useLocale } from '@/i18n'
import { withParam } from '../model/nav'
import { useScope } from '../state/context'
import { BarChart, LineChart } from './Charts'
import { ClockIcon } from 'lucide-react'

type Report = 'burndown' | 'flow' | 'velocity' | 'throughput'

export function Reports({ report, url }: { report: ProjectReportView; url: string }) {
  const { t, config, project } = useScope()
  const locale = useLocale()
  const [tab, setTab] = useState<Report>(project.kind === 'scrum' ? 'burndown' : 'flow')
  const date = (at: number) => new Intl.DateTimeFormat(locale, { day: 'numeric', month: 'short' }).format(new Date(at * 1000))
  const sprints = config.sprints.filter((sprint) => sprint.state !== 'planned')
  const sprintValue = new URL(url, 'http://local').searchParams.get('sprint') ?? ''
  const tabs: Report[] = [...(project.kind === 'scrum' ? (['burndown', 'velocity'] as const) : []), 'flow', 'throughput']
  const body = {
    burndown: report.burndown.length === 0 ? null : <LineChart labels={report.burndown.map((p) => date(p.at))} series={[{ name: t('prj.report.remaining'), signal: 'indigo', values: report.burndown.map((p) => p.remaining) }, { name: t('prj.report.ideal'), signal: 'gray', dashed: true, values: report.burndown.map((p) => p.ideal) }]} />,
    flow: report.flow.length === 0 ? null : <LineChart area labels={report.flow.map((p) => date(p.at))} series={[{ name: t('prj.cat.done'), signal: 'green', values: report.flow.map((p) => p.done) }, { name: t('prj.cat.progress'), signal: 'blue', values: report.flow.map((p) => p.done + p.progress) }, { name: t('prj.cat.todo'), signal: 'gray', values: report.flow.map((p) => p.done + p.progress + p.todo) }]} />,
    velocity: report.velocity.length === 0 ? null : <BarChart labels={report.velocity.map((p) => p.sprint)} series={[{ name: t('prj.report.committed'), signal: 'gray', values: report.velocity.map((p) => p.committed) }, { name: t('prj.report.completed'), signal: 'green', values: report.velocity.map((p) => p.completed) }]} />,
    throughput: report.throughput.length === 0 ? null : <BarChart labels={report.throughput.map((p) => date(p.at))} series={[{ name: t('prj.report.created'), signal: 'red', values: report.throughput.map((p) => p.created) }, { name: t('prj.report.resolved'), signal: 'green', values: report.throughput.map((p) => p.resolved) }]} />,
  }[tab]
  return (
    <div className="grid gap-4 px-4 md:px-6 py-4">
      <div className="flex items-center gap-4">
        <Tabs value={tab} onValueChange={(next) => setTab(tabs.find((id) => id === next) ?? tab)} className="flex-1 gap-0 border-b border-border">
          <TabsList className="h-row">
            {tabs.map((id) => <TabsTrigger key={id} value={id}>{t(`prj.report.${id}`)}</TabsTrigger>)}
          </TabsList>
        </Tabs>
        {tab === 'burndown' ? <Select label={t('prj.field.sprint')} value={sprintValue} width={200} pill options={[{ value: '', label: t('prj.report.latest'), text: t('prj.report.latest') }, ...sprints.map((sprint) => ({ value: String(sprint.id), label: sprint.name, text: sprint.name }))]} onChange={(value) => router.visit(withParam(url, 'sprint', value || null), { preserveState: true })} /> : null}
      </div>
      {tab === 'burndown' && report.sprint ? <p className="text-sm text-muted-foreground">{t('prj.report.sprintSummary', { name: report.sprint.name, done: report.sprintDone, open: report.sprintOpen, completed: report.sprint.completedPoints ?? 0, committed: report.sprint.committedPoints ?? 0 })}</p> : null}
      {body ?? <Empty icon={ClockIcon} title={t('prj.report.empty')} body={t('prj.report.emptyBody')} />}
      <p className="text-xs text-muted-foreground">{t(`prj.report.${tab}.hint`)}</p>
    </div>
  )
}
