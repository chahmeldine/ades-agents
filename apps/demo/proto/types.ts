// Les dix types de Space : Office, Knowledge, Coding, Design, Image, 3D, Movie, Audio, Communication, Custom.
// « Graphic » est l'ancien nom de Design : un projet déjà créé continue de s'ouvrir.
export const SPACE_TYPES = ["Office", "Knowledge", "Coding", "Design", "Image", "3D", "Movie", "Audio", "Communication", "Custom"] as const;
export const isDesign = (type?: string) => /^(design|graphic)$/i.test(type ?? "");
