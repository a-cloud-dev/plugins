import { definePlugin } from '@a-cloud/ui'
import { ProjectBacklog } from './backlog.tsx'
import { ProjectBoard } from './board.tsx'
import { Directory } from './directory.tsx'
import { ProjectIssue } from './issue-view.tsx'
import { main as de } from './messages/de.ts'
import { tools as deTools } from './messages/deTools.ts'
import { main as en } from './messages/en.ts'
import { tools as enTools } from './messages/enTools.ts'

definePlugin({
  views: { Directory, ProjectBacklog, ProjectBoard, ProjectIssue },
  messages: { en: { ...en, ...enTools }, de: { ...de, ...deTools } },
})
