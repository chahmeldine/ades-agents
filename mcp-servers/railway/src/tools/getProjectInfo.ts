import { z } from "zod";
import { railwayQuery } from "../client.js";
import { loadRailwayCredentials } from "../secrets.js";

export const getProjectInfoSchema = z.object({});

interface ProjectData {
  project: {
    id: string;
    name: string;
    description: string;
    services: { edges: Array<{ node: { id: string; name: string } }> };
  };
}

export async function runGetProjectInfo() {
  const { projectId } = loadRailwayCredentials();
  const data = await railwayQuery<ProjectData>(
    `query GetProject($id: String!) {
      project(id: $id) {
        id name description
        services { edges { node { id name } } }
      }
    }`,
    { id: projectId }
  );
  return data.project;
}
