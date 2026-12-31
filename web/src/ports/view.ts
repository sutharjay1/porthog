/** The two ways to see the ports, in the order of the toggle. */
export const views = ["blocks", "table"] as const

export type View = (typeof views)[number]
