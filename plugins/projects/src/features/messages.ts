import { deProjects } from '@/i18n/de/projects'
import { deProjectsTools } from '@/i18n/de/projectsTools'
import { enProjects } from '@/i18n/en/projects'
import { enProjectsTools } from '@/i18n/en/projectsTools'
import { createFeatureTranslator, type FeatureTranslator } from '@/i18n/feature'

const enAll = { ...enProjects, ...enProjectsTools }
const deAll = { ...deProjects, ...deProjectsTools }

export type ProjectsKey = keyof typeof enAll
export type ProjectsTranslator = FeatureTranslator<ProjectsKey>

const { forLocale, useFeatureT } = createFeatureTranslator({ en: enAll, de: deAll })
export const projectsTranslator = forLocale
export const useProjectsT = useFeatureT
