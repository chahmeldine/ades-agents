// La visite guidée : un scénario écrit, sans modèle. Elle dit ce que l'application fait réellement.
export interface Step {
  title: string;
  text: string;
  /** Dessin montré avec le texte (la présentation en immeuble). */
  scene?: "bonjour" | "immeuble" | "bureau" | "roles";
  /** Ce que le curseur vise : un sélecteur, et au besoin le texte exact du bouton. */
  sel?: string;
  label?: string;
  /** Le curseur clique, comme tu le ferais. */
  click?: boolean;
}

export interface Tour {
  id: string;
  who: string;
  steps: Step[];
}

const rail = (label: string) => `nav[aria-label="Sections"] button[aria-label="${label}"]`;
const inProject = 'nav[aria-label="Dans ce projet"] button';

export const appTour = (): Tour => ({
  id: "app",
  who: "ONE",
  steps: [
    { scene: "bonjour", title: "Salut, je suis ONE", text: "Je suis ton assistant. C'est moi qui t'aide à créer tes projets. Je te montre comment ADÈS fonctionne, puis où sont les choses. Tu peux passer à tout moment." },
    { scene: "immeuble", title: "Imagine une entreprise", text: "Ton compte, c'est l'immeuble. Chaque projet occupe un étage. Sur cet étage, chaque Space est un bureau : les développeurs, les designers, la comptabilité." },
    { scene: "bureau", title: "Dans chaque bureau", text: "Un responsable, THREE, et son équipe, FOURTH. Tu parles au responsable : il répartit le travail, le vérifie, puis te le soumet. Tu peux aussi travailler toi-même dans le bureau, avec eux." },
    { scene: "roles", title: "Qui fait quoi", text: "Toi, tu diriges et tu valides. Moi, ONE, je crée les projets. Chaque projet a son directeur, TWO, qui reçoit tes demandes et les confie aux bureaux." },
    { sel: rail("Vue d’ensemble"), click: true, title: "Vue d'ensemble", text: "Le résumé de tous tes projets. Elle est vide tant que rien n'a été créé." },
    { sel: rail("Projets"), click: true, title: "Projets", text: "Tes étages. Tu en ouvres un pour voir ses bureaux." },
    { sel: rail("Explorateur de fichiers"), click: true, title: "Fichiers", text: "Les fichiers de tes projets, et ceux que tu importes : documents, images, sons, vidéos." },
    { sel: rail("Vault"), click: true, title: "Vault", text: "Le coffre. Tes clés API et tes mots de passe y sont rangés, et tu peux importer ceux de ton navigateur. Les agents s'en servent sans jamais les voir." },
    { sel: rail("Automatisations"), click: true, title: "Automatisations", text: "Le travail qui se répète : tu dis quand et quoi, un agent le fait." },
    { sel: rail("Store"), click: true, title: "Store", text: "De quoi équiper tes bureaux. Je te montre ses quatre rayons." },
    { sel: "main button", label: "Agents", click: true, title: "Agents", text: "Des métiers prêts à installer dans un Space. Un agent, c'est un modèle, des consignes, des Skills et des outils." },
    { sel: "main button", label: "Skills", click: true, title: "Skills", text: "Des savoir-faire qu'un agent applique quand la mission s'y prête." },
    { sel: "main button", label: "Modèles", click: true, title: "Modèles", text: "Les intelligences qui font tourner les agents : tes abonnements, tes clés ou des modèles installés sur ta machine." },
    { sel: "main button", label: "Outils", click: true, title: "Outils", text: "Ce que certains agents utilisent pour agir : navigateur, envoi, services connectés." },
    { sel: rail("Historique"), click: true, title: "Historique", text: "Tout ce que les agents ont fait, avec l'état de chaque mission." },
    { sel: rail("Conversations avec ONE"), click: true, title: "À toi", text: "Décris-moi ton projet ici : je remplis sa fiche avec toi et je ne le crée que quand tu la valides. Pour la remplir seul, passe par « Créer à la main » sur la page Projets." },
  ],
});

export const projectTour = (id: string, name: string): Tour => ({
  id: `projet:${id}`,
  who: `TWO-${name}`,
  steps: [
    { scene: "roles", title: `Je suis TWO, le directeur de ${name}`, text: "Le projet est créé. À partir d'ici, c'est à moi que tu parles : je lis la fiche que tu as validée et je confie le travail aux bureaux." },
    { sel: inProject, label: "Vue d'ensemble", click: true, title: "Vue d'ensemble", text: "Où en est le projet." },
    { sel: inProject, label: "Spaces", click: true, title: "Les bureaux", text: "Les Spaces du projet, calculés depuis ce que tu veux faire. Ouvre-en un pour rencontrer son responsable." },
    { sel: inProject, label: "En direct", click: true, title: "En direct", text: "Qui travaille, sur quoi, en ce moment." },
    { sel: inProject, label: "Vault", click: true, title: "Le coffre du projet", text: "Les clés réservées à ce projet." },
    { sel: inProject, label: "Réglages", click: true, title: "La fiche", text: "Ce que tu m'as dit du projet. Corrige-la quand tu veux : les agents la relisent à chaque mission." },
  ],
});

/** Ce que chaque type de bureau permet, tel qu'il est aujourd'hui. */
const OFFICES: Record<string, string> = {
  Coding: "Ici on écrit du code : un éditeur, un terminal et un navigateur pour voir le résultat.",
  Office: "Ici on produit des documents : texte, tableur, présentation et PDF.",
  Knowledge: "Ici vit la mémoire du projet : des notes reliées entre elles, et leur graphe.",
  Design: "Ici on dessine : un canevas avec ses calques, pour les maquettes et l'identité.",
  Image: "Ici on crée et on retouche des images.",
  "3D": "Ici on prépare des modèles et des scènes en 3D.",
  Movie: "Ici on monte des vidéos.",
  Audio: "Ici on monte du son.",
  Communication: "Ici on prépare les messages. Rien ne part sans ton accord.",
  Custom: "Ici l'outil est fait sur mesure pour ton besoin.",
};

export const spaceTour = (key: string, space: string, type: string): Tour => ({
  id: `space:${key}`,
  who: `THREE-${space}`,
  steps: [
    { scene: "bureau", title: `Je suis THREE, responsable de ${space}`, text: `${OFFICES[type] ?? OFFICES.Custom} Demande-moi ce que tu veux : je le confie à mon équipe, je vérifie, puis tu valides.` },
    { sel: "aside[aria-label^='Chat']", title: "Me parler", text: "Écris ta demande ici. Tu peux aussi modifier les fichiers toi-même : je vois tes changements." },
  ],
});
