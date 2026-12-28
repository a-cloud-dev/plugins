export const COLOURS = ['blue', 'teal', 'green', 'amber', 'orange', 'red', 'pink', 'violet', 'indigo', 'gray'] as const
export type Colour = (typeof COLOURS)[number]

export const colourOf = (name: string | undefined): Colour => COLOURS.find((one) => one === name) ?? 'gray'
