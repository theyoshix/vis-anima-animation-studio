/** Whose frames are open, such as `Lunaris/Star`. In a file of its own, because the pretend engine and the real one both need what depends on it. */
let who = 'Lunaris/Sitting'
export const whose = () => who
export const open_ = (at: string) => { who = at }
