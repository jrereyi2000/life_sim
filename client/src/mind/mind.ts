// Who leads a person from outside the sim. The contract is small on purpose: an observation goes in (docs/API.md, `observe`), a plan and at most
// one act come out. The stand-in of standin.ts is a script; a language model would be another `Mind` with the same `think` (docs/MINDS.md).
export interface Observation {
  id: number; name: string; pronoun: string; stage: string; traits: { name: string; desc: string }[]; time: { day: string; clock: string; season: string };
  needs: Record<string, number>; mood: { is: string; strength: number; because: { name: string; why: string }[] }; job: { title: string; career: string; hours: [number, number] } | null; money: number | null; away: boolean;
  wishes: string[]; diary: { day: number; text: string }[]; people: { id: number; name: string; is: string; friend: number; romance: number; feelings: string[]; dead: boolean }[];
  here: { id: number; name: string; doing: string; mood: string; same_room: boolean }[]; doing: string; queue: string[]; talking: boolean;
  options: { id: string; what: string; on: string; score: number }[]; say: { to: number; name: string; socials: string[] }[];
}
/** One of the verbs the sim knows. */
export type Act = { do: 'option'; id: string } | { do: 'say'; to: number; social: string; line: string } | { do: 'cancel' };
/** An intention, in words for the player and as activities (data/activities.json) for the sim. */
export interface Step { text: string; why: string; what: string[]; to?: number; state: 'open' | 'now' | 'done' | 'dropped' }
export interface Answer { plan: Step[]; act?: Act; /** a thought to show */ because?: string }
export interface Mind { readonly name: string; think(o: Observation, plan: Step[]): Answer | Promise<Answer> }
