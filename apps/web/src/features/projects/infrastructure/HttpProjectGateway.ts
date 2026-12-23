import type { ProjectGateway } from "../application/ProjectGateway";
import type { Project, SpaceType } from "../domain/Project";

export class HttpProjectGateway implements ProjectGateway {
  constructor(private readonly baseUrl: string, private readonly fetchImpl: typeof fetch = (input, init) => fetch(input, init)) {}

  private async call<T>(path: string, init?: RequestInit): Promise<T> {
    if (!this.baseUrl) throw new Error("NUXT_PUBLIC_API_URL n'est pas défini.");
    const res = await this.fetchImpl(`${this.baseUrl.replace(/\/$/, "")}${path}`, {
      ...init,
      headers: { "content-type": "application/json" },
    });
    if (!res.ok) throw new Error(`API : HTTP ${res.status}`);
    return (await res.json()) as T;
  }
  list() { return this.call<Project[]>("/projects"); }
  get(id: string) { return this.call<Project>(`/projects/${encodeURIComponent(id)}`); }
  create(name: string, description = "") {
    return this.call<Project>("/projects", { method: "POST", body: JSON.stringify({ name, description }) });
  }
  addSpace(projectId: string, name: string, type: SpaceType) {
    return this.call<Project>(`/projects/${encodeURIComponent(projectId)}/spaces`, { method: "POST", body: JSON.stringify({ name, type }) });
  }
}
