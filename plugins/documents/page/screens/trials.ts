export type Trial = { field: number | null; holds: string; least: string; most: string; empty: boolean }

export const NO_TRIAL: Trial = { field: null, holds: '', least: '', most: '', empty: false }

export const trialsOf = (text: string | null): Trial[] =>
  (text ?? '').split(';').flatMap((one) => {
    const [field = '', holds = '', least = '', most = '', empty = ''] = one.split(',').map(decodeURIComponent)
    return field === '' ? [] : [{ field: Number(field), holds, least, most, empty: empty === 'empty' }]
  })

export const trialText = (trials: Trial[]): string | null =>
  trials
    .filter(({ field }) => field !== null)
    .map(({ field, holds, least, most, empty }) => [String(field), holds, least, most, empty ? 'empty' : ''].map(encodeURIComponent).join(','))
    .join(';') || null
