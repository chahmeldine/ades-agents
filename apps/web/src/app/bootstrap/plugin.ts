/**
 * Plugin Nuxt : construit le conteneur une fois et l'expose à la présentation
 * (`useNuxtApp().$container`). C'est la seule frontière entre Nuxt et le câblage.
 */

import { createContainer, type Container } from "./container";

export default defineNuxtPlugin(() => {
  const { public: config } = useRuntimeConfig();
  const container = createContainer({ apiUrl: config.apiUrl });

  return { provide: { container } };
});

declare module "#app" {
  interface NuxtApp {
    $container: Container;
  }
}
