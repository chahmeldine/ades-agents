export type SpaceType = "write" | "graphic";
export interface Space { id: string; name: string; type: SpaceType }
export interface Project { id: string; name: string; description: string; spaces: Space[]; updatedAt: string }
export const SPACE_LABEL: Record<SpaceType, string> = { write: "Écrit", graphic: "Graphique" };
