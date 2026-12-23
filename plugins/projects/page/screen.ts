export const isPhone = (): boolean => typeof navigator !== 'undefined' && /\bMobi/.test(navigator.userAgent)
