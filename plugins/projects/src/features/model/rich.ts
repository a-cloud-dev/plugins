import type { RichLabels, Source } from '@/features/richtext'
import type { ProjectsTranslator } from '../messages'
import { projectsApi } from '../data/projectsApi'

export function richLabels(t: ProjectsTranslator, field: string): RichLabels {
  return {
    toolbar: t('prj.rich.toolbar'),
    bold: t('prj.rich.bold'),
    italic: t('prj.rich.italic'),
    underline: t('prj.rich.underline'),
    strike: t('prj.rich.strike'),
    bullets: t('prj.rich.bullets'),
    numbers: t('prj.rich.numbers'),
    checks: t('prj.rich.checks'),
    heading: t('prj.rich.heading'),
    clear: t('prj.rich.clear'),
    undo: t('prj.rich.undo'),
    redo: t('prj.rich.redo'),
    link: t('prj.rich.link'),
    save: t('prj.save'),
    cancel: t('prj.cancel'),
    placeholder: t('prj.rich.placeholder'),
    field,
    linkPrompt: t('prj.rich.linkPrompt'),
  }
}

export function richSource(t: ProjectsTranslator, project: number): Source {
  return {
    list: t('prj.rich.suggestions'),
    commandLabels: {
      h1: t('prj.rich.h1'),
      h2: t('prj.rich.h2'),
      bullets: t('prj.rich.bullets'),
      numbers: t('prj.rich.numbers'),
      checks: t('prj.rich.checks'),
      bold: t('prj.rich.bold'),
      mention: t('prj.rich.mention'),
      issue: t('prj.rich.issue'),
    },
    people: async (query) => (await projectsApi.people(project, query)).map((person) => ({ id: `u${person.id}`, label: `${person.displayName} (@${person.username})`, text: `@${person.username}` })),
    issues: async (query) => (await projectsApi.quick(query)).issues.map((hit) => ({ id: `i${hit.id}`, label: `${hit.key} ${hit.summary}`, text: hit.key })),
  }
}
