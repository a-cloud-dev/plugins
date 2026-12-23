import { definePlugin } from '@a-cloud/ui'
import { ProjectBacklog } from './backlog.tsx'
import { ProjectBoard } from './board.tsx'
import { ProjectBoardSetup } from './board-setup.tsx'
import { Dashboard } from './dashboard.tsx'
import { Directory } from './directory.tsx'
import { ProjectIssue } from './issue-view.tsx'
import { ProjectIssues } from './issues.tsx'
import { ProjectReleases } from './releases.tsx'
import { ProjectReports } from './reports.tsx'
import { ProjectRoadmap } from './roadmap.tsx'
import { Search } from './search.tsx'
import { ProjectSettings } from './settings.tsx'
import { YourWork } from './work.tsx'
import { main as de } from './messages/de.ts'
import { setup as deSetup } from './messages/deSetup.ts'
import { tools as deTools } from './messages/deTools.ts'
import { main as en } from './messages/en.ts'
import { setup as enSetup } from './messages/enSetup.ts'
import { tools as enTools } from './messages/enTools.ts'

definePlugin({
  views: { Dashboard, Directory, ProjectBacklog, ProjectBoard, ProjectBoardSetup, ProjectIssue, ProjectIssues, ProjectReleases, ProjectReports, ProjectRoadmap, ProjectSettings, Search, YourWork },
  messages: { en: { ...en, ...enSetup, ...enTools }, de: { ...de, ...deSetup, ...deTools } },
})
