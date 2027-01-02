// Les dix types de Space : Office, Knowledge, Coding, Design, Image, 3D, Movie, Audio, Communication, Custom.
// « Graphic » est l'ancien nom de Design : un projet déjà créé continue de s'ouvrir.
export const SPACE_TYPES = ["Office", "Knowledge", "Coding", "Design", "Image", "3D", "Movie", "Audio", "Communication", "Custom"] as const;
/** Le nom d'un Space que personne n'a renommé est celui de son type. */
const PLAIN: Record<string, string> = { admin: "Office", write: "Office", legal: "Office", finance: "Office", comms: "Communication", marketing: "Communication", knowledge: "Knowledge", coding: "Coding", graphic: "Design", image: "Image", "3d": "3D", movie: "Movie", audio: "Audio", mail: "Communication", custom: "Custom" };
/** Le Space du projet qui porte ce nom : donné à la main, sinon celui de son type. */
export function spaceNamed(project: string, name: string, names: Record<string, string>, ids: string[]) {
  const given = Object.keys(names).find((k) => k.startsWith(`${project}|`) && names[k] === name);
  return given ? given.slice(project.length + 1) : ids.find((id) => !names[`${project}|${id}`] && PLAIN[id.split("~")[0]!] === name);
}
export const isDesign = (type?: string) => /^(design|graphic)$/i.test(type ?? "");
