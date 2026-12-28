/** Quick and without bounce, for things that follow the hand. */
export const follow = { type: "spring", stiffness: 700, damping: 50 } as const;
/** For parts that open, close or change places. */
export const settle = { type: "spring", stiffness: 420, damping: 36 } as const;
/** With a small overshoot, for things that pop up. */
export const pop = { type: "spring", stiffness: 460, damping: 26 } as const;
