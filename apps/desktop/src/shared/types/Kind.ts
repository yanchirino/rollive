/** The variant of the tagged union `U` whose `type` is `T`. */
export type Kind<U extends { type: string }, T extends U['type']> = Extract<U, { type: T }>;
