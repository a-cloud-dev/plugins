const BROWSERS: [RegExp, string][] = [[/Edg\//, 'Edge'], [/OPR\//, 'Opera'], [/Firefox\//, 'Firefox'], [/Chrome\//, 'Chrome'], [/Safari\//, 'Safari']]
const SYSTEMS: [RegExp, string][] = [[/iPhone/, 'iPhone'], [/iPad/, 'iPad'], [/Android/, 'Android'], [/Mac OS X/, 'Mac'], [/Windows/, 'Windows'], [/Linux/, 'Linux']]

const first = (all: [RegExp, string][], agent: string): string[] => all.filter(([sign]) => sign.test(agent)).slice(0, 1).map(([, name]) => name)

export const browserName = (agent: string): string => [...first(BROWSERS, agent), ...first(SYSTEMS, agent)].join(', ')
