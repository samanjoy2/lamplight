/** Quick and without bounce, for things that follow the hand. */
export const follow = { type: "spring", stiffness: 700, damping: 50 } as const;
/** For parts that open, close or change places. */
export const settle = { type: "spring", stiffness: 420, damping: 40 } as const;
/** For the panel as it opens: fast at first, then coming to rest. */
export const arrive = { duration: 0.2, ease: [0.16, 1, 0.3, 1] } as const;
