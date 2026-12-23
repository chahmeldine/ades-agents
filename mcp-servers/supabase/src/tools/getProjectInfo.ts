import { z } from "zod";
import { supabaseRequest } from "../client.js";
import { loadSupabaseCredentials } from "../secrets.js";

export const getProjectInfoSchema = z.object({});

interface ProjectInfo {
  id: string;
  name: string;
  region: string;
  status: string;
  created_at: string;
}

export async function runGetProjectInfo(): Promise<ProjectInfo> {
  const { projectRef } = loadSupabaseCredentials();
  return supabaseRequest<ProjectInfo>(`/projects/${projectRef}`);
}
