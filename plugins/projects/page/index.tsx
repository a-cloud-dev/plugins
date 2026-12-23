import { definePlugin } from '@a-cloud/ui'
import { PlanCalendar } from './plan-calendar.tsx'
import { PlanProgram } from './plan-program.tsx'
import { PlanReleases } from './plan-releases.tsx'
import { Plans } from './plan.tsx'
import { ProjectBacklog } from './backlog.tsx'
import { ProjectBoard } from './board.tsx'
import { ProjectCalendar } from './calendar.tsx'
import { ProjectSummary } from './summary.tsx'
import { ProjectBoardSetup } from './board-setup.tsx'
import { Dashboard } from './dashboard.tsx'
import { FillForm } from './fill-form.tsx'
import { Goals } from './goals.tsx'
import { Timesheet } from './timesheet.tsx'
import { Directory } from './directory.tsx'
import { ProjectIssue } from './issue-view.tsx'
import { ProjectIssues } from './issues.tsx'
import { ProjectReleases } from './releases.tsx'
import { ProjectReports } from './reports.tsx'
import { ProjectRoadmap } from './roadmap.tsx'
import { Search } from './search.tsx'
import { ProjectSettings } from './settings.tsx'
import { YourWork } from './work.tsx'
import { de, en } from './messages/index.ts'

definePlugin({
  views: { Dashboard, Directory, FillForm, Goals, PlanCalendar, PlanProgram, PlanReleases, Plans, ProjectBacklog, ProjectBoard, ProjectBoardSetup, ProjectCalendar, ProjectIssue, ProjectIssues, ProjectReleases, ProjectReports, ProjectRoadmap, ProjectSettings, ProjectSummary, Search, Timesheet, YourWork },
  messages: { en, de },
})
