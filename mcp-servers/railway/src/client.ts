/**
 * client.ts — MCP railway
 * Couche d'accès à l'API GraphQL Railway.
 */

import { loadRailwayCredentials } from "./secrets.js";

const RAILWAY_GQL = "https://backboard.railway.app/graphql/v2";

export async function railwayQuery<T>(
  query: string,
  variables: Record<string, unknown> = {}
): Promise<T> {
  const { apiToken } = loadRailwayCredentials();

  const res = await fetch(RAILWAY_GQL, {
    method: "POST",
    headers: {
      Authorization: `Bearer ${apiToken}`,
      "Content-Type": "application/json",
    },
    body: JSON.stringify({ query, variables }),
  });

  if (!res.ok) {
    const body = await res.text();
    throw new Error(`Railway API ${res.status}: ${body}`);
  }

  const json = (await res.json()) as { data?: T; errors?: Array<{ message: string }> };
  if (json.errors?.length) {
    throw new Error(`Railway GraphQL : ${json.errors.map((e) => e.message).join(", ")}`);
  }
  return json.data as T;
}
