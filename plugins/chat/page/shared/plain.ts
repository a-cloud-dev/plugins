const MARKED = /(^|[^\p{L}\p{N}])([*_~`])(?=\S)([^\n]*?\S)\2(?![\p{L}\p{N}])/gu

export const plainOf = (text: string): string => text.replace(/```/g, ' ').replace(MARKED, '$1$3').replace(MARKED, '$1$3').replace(/\s+/g, ' ').trim()
