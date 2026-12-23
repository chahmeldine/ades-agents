import { z } from "zod";
import { getOctokit, getRepo } from "../client.js";

export const triggerWorkflowSchema = z.object({
  /** Nom du fichier workflow (ex: deploy.yml). */
  workflowId: z.string(),
  /** Branche sur laquelle déclencher le workflow. */
  ref: z.string().optional().default("main"),
  /** Inputs passés au workflow (workflow_dispatch inputs). */
  inputs: z.record(z.string()).optional().default({}),
});

export type TriggerWorkflowArgs = z.infer<typeof triggerWorkflowSchema>;

export async function runTriggerWorkflow(args: TriggerWorkflowArgs): Promise<{ status: number }> {
  const octokit = getOctokit();
  const { owner, repo } = getRepo();

  const response = await octokit.actions.createWorkflowDispatch({
    owner,
    repo,
    workflow_id: args.workflowId,
    ref: args.ref,
    inputs: args.inputs,
  });

  return { status: response.status };
}
